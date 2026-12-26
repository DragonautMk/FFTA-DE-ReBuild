//! GPU presenter: attaches a wgpu surface to an existing window (anything
//! implementing raw-window-handle 0.6) and draws the post-LUT frame through
//! the band-limited grid/scaling pass.
//!
//! Pacing: emulation speed is owned by the audio clock, never the display.
//! A 60/120/144 Hz panel, ProMotion/G-Sync/FreeSync, or a throttling
//! compositor must not change game speed; the presenter just shows the
//! latest frame whenever it's asked to. Vsync is therefore a pure
//! PRESENTATION choice (tear-free vs lowest latency): off =
//! PresentMode::AutoNoVsync, on = PresentMode::AutoVsync, switchable live
//! via [`Presenter::set_vsync`] — neither setting ever paces the emulator.
//!
//! Color: the surface preferentially is 8-bit UNORM and receives
//! display-encoded bytes (the LUT already encoded for the chosen target).
//! Some GL/Vulkan/compositor combinations only expose *Srgb surface
//! formats; on those the surface view re-encodes whatever we write, so the
//! shader pre-applies the inverse (the exact piecewise sRGB EOTF) to its
//! final color — the hardware re-encode then reproduces the intended
//! bytes (flag in the params buffer, slot 13). On macOS we tag the
//! underlying layer with the matching colorspace so the compositor
//! color-matches our output to the actual panel — that is what makes the
//! simulation hold on wide-gamut (P3) laptop screens without us measuring
//! anything. On platforms without compositor color management the sRGB
//! assumption applies (with a manual wide-gamut override in the config).

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::profile::DisplayTarget;

#[path = "gpu_timing.rs"]
mod gpu_timing;
pub use gpu_timing::{GpuTimingCounts, GpuTimings};

/// WGSL has no includes; both presentation passes use the same grid model.
pub(crate) fn grid_shader(source: &str) -> String {
    format!("{}\n{source}", include_str!("grid_filter.wgsl"))
}

/// Per-frame grid/scaling parameters; resolved from config + screen kind.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GridParams {
    /// 0 = plain sharp scaling, 1 = full physical grid.
    pub strength: f32,
    /// Published parameterization of the band-limited grid for this panel
    /// class: gain/gamma/tint and aperture half-widths.
    pub gain: f32,
    pub gamma: f32,
    pub tint: f32,
    pub stripe_halfwidth: f32,
    pub row_halfwidth: f32,
    pub bgr: bool,
    /// Base scaler under the grid: 0 = off (exact area average, the
    /// original behaviour), 1 = nearest, 2 = sharp bilinear.
    pub scale_mode: u32,
}

impl GridParams {
    /// The published grid parameter set for this panel family (gain 1.5,
    /// linearization 2.2, stripe self-transmission 0.75, BGR stripe order,
    /// stripe aperture half-width 1.5 subpixels, row half-width 0.63).
    pub fn with_strength(strength: f32) -> GridParams {
        GridParams {
            strength: strength.clamp(0.0, 1.0),
            gain: 1.5,
            gamma: 2.2,
            tint: 0.75,
            stripe_halfwidth: 1.5,
            row_halfwidth: 0.63,
            bgr: true,
            scale_mode: 0,
        }
    }
}

/// Aspect-correct letterbox of a `view_w` x `src_h` image into a window of
/// `window` physical pixels. Returns `(scale, origin_x, origin_y)`. Shared
/// with the play loop so mouse coordinates map with the exact same math.
pub fn letterbox(window: (u32, u32), view_w: u32, src_h: u32) -> (f32, f32, f32) {
    letterbox_f(window, view_w.max(1) as f32, src_h.max(1) as f32)
}

/// Same as [`letterbox`] for a fractional view size (the zoom crop keeps the
/// aspect ratio exactly, so its size is not always a whole number of pixels).
pub fn letterbox_f(window: (u32, u32), vw: f32, vh: f32) -> (f32, f32, f32) {
    let (w, h) = (window.0.max(1) as f32, window.1.max(1) as f32);
    let (vw, vh) = (vw.max(1.0), vh.max(1.0));
    let scale = (w / vw).min(h / vh);
    (scale, (w - vw * scale) * 0.5, (h - vh * scale) * 0.5)
}

/// Optional CPU wall times for one presentation, not GPU execution durations.
/// None means that stage was not reached (for example after acquire failure).
#[derive(Clone, Copy, Default)]
pub struct CpuTimings {
    pub setup_upload: Option<Duration>,
    pub acquire: Option<Duration>,
    pub encode: Option<Duration>,
    pub submit: Option<Duration>,
    pub present: Option<Duration>,
    pub timestamp_readback: Option<Duration>,
}

/// A skipped surface frame is not a successful host presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentOutcome {
    Presented,
    Skipped,
}

// Queue writes allocate staging immediately but only start at submit. Track
// them across layer updates (including clearing the layers) so skipped frames
// cannot retain an unbounded sequence of unsubmitted copies.
#[derive(Default)]
struct PendingUploads(bool);

impl PendingUploads {
    fn mark(&mut self) { self.0 = true; }
    fn submitted(&mut self) { self.0 = false; }
    fn flush(&mut self, submit: impl FnOnce()) -> bool {
        if !self.0 { return false; }
        submit();
        self.submitted();
        true
    }
}

#[derive(Default)]
struct SurfaceRecovery {
    failed_recoveries: u8,
}

#[derive(Debug)]
enum SurfaceAcquireError {
    Lost,
    Outdated,
    Unavailable,
    Fatal(String),
}

struct WindowDisplay<W>(Arc<W>);

impl<W> std::fmt::Debug for WindowDisplay<W> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("WindowDisplay").finish_non_exhaustive()
    }
}

impl<W: HasDisplayHandle> HasDisplayHandle for WindowDisplay<W> {
    fn display_handle(&self) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        self.0.display_handle()
    }
}

impl SurfaceRecovery {
    // At most one reconfigure/retry per call and three failed calls before
    // software fallback. Timeouts do not reconfigure or spin: the normal
    // event-loop pacing schedules the next attempt.
    fn acquire<T>(
        &mut self,
        mut acquire: impl FnMut(bool) -> Result<T, SurfaceAcquireError>,
    ) -> Result<Option<T>, String> {
        use SurfaceAcquireError::{Fatal, Lost, Outdated, Unavailable};
        let result = match acquire(false) {
            Err(Lost | Outdated) => acquire(true),
            result => result,
        };
        match result {
            Ok(frame) => {
                self.failed_recoveries = 0;
                Ok(Some(frame))
            }
            Err(Unavailable) => Ok(None),
            Err(error @ (Lost | Outdated)) => {
                self.failed_recoveries = self.failed_recoveries.saturating_add(1);
                if self.failed_recoveries >= 3 {
                    Err(format!("surface recovery exhausted: {error:?}"))
                } else {
                    Ok(None)
                }
            }
            Err(Fatal(error)) => Err(error),
        }
    }
}

/// Configuration is infrequent and may fail even after capability discovery.
/// Capture backend errors without replacing the device's uncaptured-error
/// handler. Always pop every scope, including when a nested scope caught one.
/// On the pinned native wgpu backend, popping a scope returns a ready future;
/// no GPU polling/readback wait is introduced here.
fn configuration_result(device: &wgpu::Device, configure: impl FnOnce()) -> Result<(), String> {
    let scopes = [wgpu::ErrorFilter::Validation, wgpu::ErrorFilter::OutOfMemory, wgpu::ErrorFilter::Internal]
        .map(|filter| device.push_error_scope(filter));
    configure();
    let mut error = None;
    for scope in scopes.into_iter().rev() {
        if let Some(next) = pollster::block_on(scope.pop()) {
            error.get_or_insert(next);
        }
    }
    match error {
        Some(error) => Err(format!("surface configuration failed: {error}")),
        None => Ok(()),
    }
}

fn configure_surface(surface: &wgpu::Surface<'_>, device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> Result<(), String> {
    configuration_result(device, || surface.configure(device, config))
}

pub struct Presenter {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    failure: Arc<OnceLock<String>>,
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    texture: wgpu::Texture,
    uniforms: wgpu::Buffer,
    /// HD pictures: for each pixel of the frame, the cell of the atlas and texel (`gba_core::hd`).
    hd_values: wgpu::Texture,
    /// In a blend where both layers have a picture, the value of the lower one; uploaded only
    /// on frames that have any (`hd_below_frame`).
    hd_below: wgpu::Texture,
    hd_below_frame: bool,
    /// HD pictures: the cells, RGBA.
    hd_atlas: wgpu::Texture,
    /// Wide pictures of mods (`set_wide`): the picture in each slot, by the key it came with,
    /// and their places for the next frame.
    wide: [(Option<u64>, wgpu::Texture); 2],
    wide_params: [f32; 12],
    /// Scale and cells per row of the atlas; zero scale: no atlas.
    hd_layout: (u32, u32, u32),
    /// Values were uploaded for the frame being presented.
    hd_frame: bool,
    /// Values and effects of the next frame, interleaved for the two channels of `hd_values`.
    hd_pairs: Vec<u32>,
    config: wgpu::SurfaceConfiguration,
    /// True when the surface format is an sRGB view (only *Srgb formats
    /// were available): the shader must pre-decode its display-encoded
    /// output so the hardware re-encode is an identity overall.
    srgb_surface: bool,
    src_size: (u32, u32),
    ui_layer: Vec<Option<crate::ui_layer::Gpu>>,
    cpu_timings: Option<CpuTimings>,
    ui_uploaded_bytes: usize,
    pending_uploads: PendingUploads,
    recovery: SurfaceRecovery,
    gpu_profile: Option<gpu_timing::GpuProfiler>,
    gpu_sampling: bool,
}

impl Presenter {
    /// Create a presenter on `window`'s surface.
    ///
    /// `vsync` selects the present mode only (false = AutoNoVsync, true =
    /// AutoVsync): presentation pacing, never emulation pacing — game
    /// speed is owned by the audio clock (see module docs).
    ///
    /// The surface takes an owning `Arc` clone of `window`, so the window is
    /// guaranteed to outlive the surface — no `unsafe`, no scope contract.
    pub fn new<W>(
        window: Arc<W>,
        src_w: u32,
        src_h: u32,
        target: DisplayTarget,
        vsync: bool,
    ) -> Result<Presenter, String>
    where
        W: HasWindowHandle + HasDisplayHandle + Send + Sync + 'static,
    {
        Self::new_profiled(window, src_w, src_h, target, vsync, false)
    }

    /// As `new`, optionally requesting render-pass timestamps when supported.
    /// Unsupported timestamps never prevent normal presenter creation.
    pub fn new_profiled<W>(
        window: Arc<W>, src_w: u32, src_h: u32, target: DisplayTarget,
        vsync: bool, gpu_timestamps: bool,
    ) -> Result<Presenter, String>
    where W: HasWindowHandle + HasDisplayHandle + Send + Sync + 'static,
    {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
            Box::new(WindowDisplay(window.clone())),
        ));
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| format!("surface: {e}"))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: if cfg!(target_os = "linux") {
                wgpu::PowerPreference::HighPerformance
            } else {
                wgpu::PowerPreference::LowPower
            },
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| format!("no graphics adapter: {e}"))?;
        let adapter_info = adapter.get_info();
        eprintln!(
            "video: adapter={} backend={:?} type={:?} driver={} ({})",
            adapter_info.name,
            adapter_info.backend,
            adapter_info.device_type,
            adapter_info.driver,
            adapter_info.driver_info,
        );
        let mut timestamp_features = gpu_timing::requested_features(gpu_timestamps, adapter.features());
        let requested_device = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("screen-presenter"), required_features: timestamp_features,
            ..Default::default()
        }));
        let (device, queue) = match requested_device {
            Err(error) if !timestamp_features.is_empty() => {
                eprintln!("video: timestamp device unavailable ({error}); retrying without optional features");
                timestamp_features = wgpu::Features::empty();
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                    label: Some("screen-presenter"), ..Default::default()
                }))
            }
            result => result,
        }.map_err(|error| format!("graphics device: {error}"))?;
        // This Presenter owns the Device; retain its first fatal error instead
        // of letting uncaptured validation errors panic during resource creation
        // after device loss. Error scopes still handle local configuration errors.
        let failure = Arc::new(OnceLock::new());
        let errors = failure.clone();
        device.on_uncaptured_error(Arc::new(move |error: wgpu::Error| {
            errors.get_or_init(|| format!("graphics error: {error}"));
        }));
        let lost = failure.clone();
        device.set_device_lost_callback(move |reason, message| {
            lost.get_or_init(|| format!("graphics device lost ({reason:?}): {message}"));
        });
        if gpu_timestamps {
            eprintln!("video: GPU render-pass timestamps {}", if timestamp_features.is_empty() { "unavailable; CPU profiling remains available" } else { "enabled (deferred readback, 3 slots, 18000 samples)" });
        }

        let caps = surface.get_capabilities(&adapter);
        // Display-encoded bytes in, display-encoded bytes out: prefer a
        // UNORM (non-sRGB-view) format so nothing re-encodes behind our
        // back. Some GL/Vulkan/compositor combos only expose *Srgb
        // formats — accept those and have the shader pre-decode its final
        // color (piecewise sRGB EOTF) so the hardware re-encode reproduces
        // the intended bytes.
        let format = [
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::TextureFormat::Bgra8UnormSrgb,
            wgpu::TextureFormat::Rgba8UnormSrgb,
        ]
        .into_iter()
        .find(|f| caps.formats.contains(f))
        .ok_or_else(|| format!("no 8-bit surface format in {:?}", caps.formats))?;
        let srgb_surface = format.is_srgb();
        // Opaque when supported (we always write alpha 1 and want no
        // compositor blending); otherwise whatever the platform prefers.
        let alpha_mode = if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) {
            wgpu::CompositeAlphaMode::Opaque
        } else {
            caps.alpha_modes[0]
        };
        // Keep macOS compositor tagging through resize and vsync reconfiguration.
        let color_space = if cfg!(target_os = "macos")
            && target == DisplayTarget::DisplayP3
            && caps.format_capabilities.iter().any(|caps| {
                caps.format == format && caps.color_spaces.contains(wgpu::SurfaceColorSpaces::DISPLAY_P3)
            })
        {
            wgpu::SurfaceColorSpace::DisplayP3
        } else {
            wgpu::SurfaceColorSpace::Auto
        };
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space,
            // Guard against a zero-sized (e.g. minimized) start; present()
            // resizes to the real window size on the first frame.
            width: (src_w * 3).max(1),
            height: (src_h * 3).max(1),
            present_mode: if vsync {
                wgpu::PresentMode::AutoVsync
            } else {
                wgpu::PresentMode::AutoNoVsync
            },
            desired_maximum_frame_latency: 1,
            alpha_mode,
            view_formats: vec![],
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("screen-src"),
            size: wgpu::Extent3d {
                width: src_w,
                height: src_h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let hd_values = hd_values_texture(&device, src_w, src_h);
        let hd_below = hd_below_texture(&device, src_w, src_h);
        let hd_atlas = hd_atlas_texture(&device, 1, 1, 1);
        let wide = [(None, wide_texture(&device, 1, 1)), (None, wide_texture(&device, 1, 1))];
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("screen-params"),
            size: PARAMS_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("screen-bind"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Uint,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Uint,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wide_layout_entry(5),
                wide_layout_entry(6),
            ],
        });
        let bind_group = screen_bind_group(&device, &layout, &texture, &uniforms, &hd_values, &hd_atlas, &hd_below, [&wide[0].1, &wide[1].1]);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("screen-grid"),
            source: wgpu::ShaderSource::Wgsl(grid_shader(include_str!("grid.wgsl")).into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("screen-pipeline"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("screen-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let gpu_profile = (!timestamp_features.is_empty()).then(|| gpu_timing::GpuProfiler::new(&device, &queue));
        let p = Presenter {
            surface,
            device,
            queue,
            failure,
            pipeline,
            bind_group,
            texture,
            uniforms,
            hd_values,
            hd_below,
            hd_below_frame: false,
            hd_atlas,
            wide,
            wide_params: [0.0; 12],
            hd_layout: (0, 0, 0),
            hd_frame: false,
            hd_pairs: Vec::new(),
            config,
            srgb_surface,
            src_size: (src_w, src_h),
            ui_layer: Vec::new(),
            cpu_timings: None,
            pending_uploads: PendingUploads::default(),
            recovery: SurfaceRecovery::default(),
            ui_uploaded_bytes: 0,
            gpu_profile,
            gpu_sampling: false,
        };
        configure_surface(&p.surface, &p.device, &p.config)?;
        p.device_result()?;
        Ok(p)
    }

    fn rebind(&mut self) {
        self.bind_group = screen_bind_group(
            &self.device, &self.pipeline.get_bind_group_layout(0), &self.texture, &self.uniforms, &self.hd_values, &self.hd_atlas,
            &self.hd_below, [&self.wide[0].1, &self.wide[1].1],
        );
    }

    /// The wide pictures of mods to draw on the next frame where it shows only its backdrop,
    /// at most two, bottom first. A picture is sent again only when its key changes.
    pub fn set_wide(&mut self, draws: &[WideDraw<'_>]) {
        let mut rebind = false;
        let most = self.device.limits().max_texture_dimension_2d;
        self.wide_params = [0.0; 12];
        let mut count = 0;
        for draw in draws.iter().filter(|draw| draw.size.0 <= most && draw.size.1 <= most).take(2) {
            let slot = &mut self.wide[count];
            if slot.0 != Some(draw.key) {
                let texture = wide_texture(&self.device, draw.size.0, draw.size.1);
                self.queue.write_texture(
                    wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                    bytemuck_cast(draw.pixels),
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(draw.size.0 * 4), rows_per_image: Some(draw.size.1) },
                    wgpu::Extent3d { width: draw.size.0, height: draw.size.1, depth_or_array_layers: 1 },
                );
                *slot = (Some(draw.key), texture);
                rebind = true;
            }
            let scale = draw.scale.max(1) as f32;
            self.wide_params[count * 4..count * 4 + 4]
                .copy_from_slice(&[draw.corner.0, draw.corner.1, draw.size.0 as f32 / scale, draw.size.1 as f32 / scale]);
            self.wide_params[9 + count] = scale;
            count += 1;
        }
        self.wide_params[8] = count as f32;
        if rebind {
            self.rebind();
        }
    }

    /// Give the cells of HD pictures, `scale` times the size of a tile, `per_row` in each row
    /// of the atlas; None to stop drawing them.
    pub fn set_hd_atlas(&mut self, atlas: Option<(&[[u8; 4]], (u32, u32), u32, u32)>) -> Result<(), String> {
        match atlas {
            Some((pixels, (width, height), scale, per_row)) => {
                // Layers of whole rows of cells, so that a large atlas fits the texture limits.
                let limits = self.device.limits();
                let (rows, layer_height, layers) = hd_atlas_dimensions(width, height, scale, limits.max_texture_dimension_2d);
                if width > limits.max_texture_dimension_2d || layers > limits.max_texture_array_layers {
                    return Err(format!(
                        "the HD pictures need {layers} layers of {width}x{layer_height}; this graphics device allows {} of {}",
                        limits.max_texture_array_layers, limits.max_texture_dimension_2d
                    ));
                }
                let whole = (width * layer_height * layers) as usize;
                let padded: Vec<[u8; 4]>;
                let pixels = if pixels.len() < whole {
                    padded = pixels.iter().copied().chain(std::iter::repeat([0; 4])).take(whole).collect();
                    &padded[..]
                } else {
                    pixels
                };
                self.hd_atlas = hd_atlas_texture(&self.device, width, layer_height, layers);
                self.queue.write_texture(
                    wgpu::TexelCopyTextureInfo { texture: &self.hd_atlas, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                    bytemuck_cast(pixels),
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: Some(layer_height) },
                    wgpu::Extent3d { width, height: layer_height, depth_or_array_layers: layers },
                );
                self.hd_layout = (scale, per_row, rows);
            }
            None => {
                self.hd_atlas = hd_atlas_texture(&self.device, 1, 1, 1);
                self.hd_layout = (0, 0, 0);
            }
        }
        self.rebind();
        self.device_result()
    }

    /// The HD values of the next frame to present, one per pixel of its `dims`, how a blend
    /// or a fade changed each pixel (`gba_core::hd::effect`) and, in a blend where both layers
    /// have a picture, the value of the lower one; `effects` and `below` may be empty.
    pub fn set_hd_values(&mut self, values: &[u32], effects: &[u32], below: &[u32], dims: (u32, u32)) {
        let (tw, th) = self.src_size;
        let (w, h) = (dims.0.min(tw), dims.1.min(th));
        if self.hd_layout.0 == 0 || values.len() < (dims.0 * dims.1) as usize || w == 0 || h == 0 {
            return;
        }
        if dims.0 > tw || dims.1 > th {
            // The frame texture grows in `present`; skip this frame rather than misplace the values.
            return;
        }
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &self.hd_values, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            {
                let count = (w * h) as usize;
                self.hd_pairs.clear();
                self.hd_pairs.extend(values[..count].iter().enumerate().flat_map(|(i, v)| [*v, effects.get(i).copied().unwrap_or(0)]));
                bytemuck_cast_u32(&self.hd_pairs)
            },
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 8), rows_per_image: Some(h) },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.hd_frame = true;
        // Most frames have no blend of two pictures: then nothing more to send.
        self.hd_below_frame = below.len() >= (dims.0 * dims.1) as usize;
        if self.hd_below_frame {
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &self.hd_below, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                bytemuck_cast_u32(&below[..(w * h) as usize]),
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
        }
    }

    fn device_result(&self) -> Result<(), String> {
        match self.failure.get() {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }

    /// Collect CPU wall times and sample this frame if GPU timestamps were
    /// requested at creation. Disabling sampling still drains earlier readbacks.
    pub fn enable_cpu_profiling(&mut self, enabled: bool) {
        self.cpu_timings = enabled.then(CpuTimings::default);
        self.gpu_sampling = enabled;
    }

    pub fn cpu_timings(&self) -> Option<CpuTimings> { self.cpu_timings }

    /// Drain once after each present, including skipped/error presentations.
    /// Results refer to earlier sampled passes and may arrive while paused.
    pub fn take_gpu_timings(&mut self) -> Option<GpuTimings> {
        self.gpu_profile.as_mut().map(|profile| profile.take())
    }

    pub fn ui_uploaded_bytes(&self) -> usize { self.ui_uploaded_bytes }

    /// Independent UI passes in stable layer order; absent slots clear immediately.
    pub fn set_ui_layers(&mut self,frames:&[Option<crate::ui_layer::Frame<'_>>]) {
        self.set_ui_layers_hd(frames, &[], &[]);
    }

    /// Like `set_ui_layers`, with the HD values of each layer's pixels (see `set_hd_atlas`).
    /// `world_layers` says for each layer whether its world colors are the screen of this frame,
    /// whose HD values (`set_hd_values`, called before) it then mixes see-through pixels with.
    pub fn set_ui_layers_hd(&mut self,frames:&[Option<crate::ui_layer::Frame<'_>>],hd_values:&[Option<&[u32]>],world_layers:&[crate::ui_layer::World<'_>]) {
        if self.failure.get().is_some() { self.ui_uploaded_bytes = 0; return; }
        let hd = crate::ui_layer::Hd {
            atlas: (self.hd_layout.0 > 0).then_some(&self.hd_atlas),
            layout: [self.hd_layout.0 as f32, self.hd_layout.1 as f32, self.hd_layout.2 as f32],
            values: hd_values,
            world: (self.hd_frame && self.hd_layout.0 > 0).then_some((&self.hd_values, self.hd_below_frame.then_some(&self.hd_below))),
            world_layers,
        };
        self.ui_uploaded_bytes = crate::ui_layer::update_layers(
            &mut self.ui_layer, &self.device, &self.queue,
            self.config.format, self.srgb_surface, frames, &hd,
        );
        if self.failure.get().is_some() { self.ui_uploaded_bytes = 0; }
        if self.ui_uploaded_bytes != 0 { self.pending_uploads.mark(); }
    }

    pub fn set_ui_layer(&mut self,frame:Option<&crate::ui_layer::Frame<'_>>) {
        self.set_ui_layers(&[frame.copied()]);
    }

    fn flush_uploads(&mut self) {
        // Submit transfers only: no draw, surface present, timestamp reservation,
        // or GPU wait. Revision caches remain valid on the next visible frame.
        let start = self.cpu_timings.as_ref().map(|_| Instant::now());
        if self.pending_uploads.flush(|| { self.queue.submit([]); }) {
            if let (Some(times), Some(start)) = (self.cpu_timings.as_mut(), start) {
                times.submit = Some(start.elapsed());
            }
        }
    }

    /// Switch presentation mode live (false = AutoNoVsync, true =
    /// AutoVsync). Pacing principle: emulation speed is owned by the audio
    /// clock; vsync only affects presentation (tearing vs latency), never
    /// game speed — see the module header.
    pub fn set_vsync(&mut self, on: bool) -> Result<(), String> {
        self.device_result()?;
        let mode = if on {
            wgpu::PresentMode::AutoVsync
        } else {
            wgpu::PresentMode::AutoNoVsync
        };
        if self.config.present_mode != mode {
            self.config.present_mode = mode;
            self.config.width = self.config.width.max(1);
            self.config.height = self.config.height.max(1);
            configure_surface(&self.surface, &self.device, &self.config)?;
        }
        Ok(())
    }

    /// Upload the frame and draw it at the window's current size.
    /// Transient acquisition failures return `Skipped`; retain the presenter
    /// and try again on the next normally paced frame. Errors request fallback.
    /// `window_physical` is the surface size in physical pixels (winit's
    /// `inner_size()` reports this directly and cross-platform).
    ///
    /// `frame_dims` = (width, height) of `rgba`, which changes with the zoom
    /// (the core only renders what the zoom shows). The texture is allocated
    /// for the largest frame and only this rectangle is uploaded.
    ///
    /// `view` = [x0, y0, w, h] in frame pixels: the zoom crop, fractional so
    /// it can keep the window's aspect ratio exactly.
    pub fn present(
        &mut self,
        rgba: &[[u8; 4]],
        frame_dims: (u32, u32),
        window_physical: (u32, u32),
        grid: &GridParams,
        view: [f32; 4],
    ) -> Result<PresentOutcome, String> {
        if let Some(times) = self.cpu_timings.as_mut() { *times = CpuTimings::default(); }
        self.device_result()?;
        if let Some(profile) = self.gpu_profile.as_mut() {
            let start = self.cpu_timings.as_ref().map(|_| Instant::now());
            profile.poll(&self.device);
            if let (Some(times), Some(start)) = (self.cpu_timings.as_mut(), start) {
                times.timestamp_readback = Some(start.elapsed());
            }
        }
        if window_physical.0 == 0 || window_physical.1 == 0 {
            self.flush_uploads();
            return Ok(PresentOutcome::Skipped);
        }
        let upload_start = self.cpu_timings.as_ref().map(|_| Instant::now());
        let (w, h) = (window_physical.0.max(1), window_physical.1.max(1));
        if (w, h) != (self.config.width, self.config.height) {
            self.config.width = w;
            self.config.height = h;
            configure_surface(&self.surface, &self.device, &self.config)?;
        }

        // Menus have their own high-resolution canvas; grow once when needed.
        // Gameplay frame dimensions and filtering remain unchanged.
        if frame_dims.0 > self.src_size.0 || frame_dims.1 > self.src_size.1 {
            let width = frame_dims.0.max(self.src_size.0);
            let height = frame_dims.1.max(self.src_size.1);
            if width > self.device.limits().max_texture_dimension_2d
                || height > self.device.limits().max_texture_dimension_2d
            {
                return Err("UI texture exceeds device limits".into());
            }
            self.texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("screen-src"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            self.hd_values = hd_values_texture(&self.device, width, height);
            self.hd_below = hd_below_texture(&self.device, width, height);
            self.rebind();
            self.src_size = (width, height);
            self.device_result()?;
        }
        let (tw, th) = self.src_size;
        let (sw, sh) = (frame_dims.0.clamp(1, tw), frame_dims.1.clamp(1, th));
        debug_assert_eq!(rgba.len(), (sw * sh) as usize);
        self.pending_uploads.mark();
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck_cast(rgba),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(sw * 4),
                rows_per_image: Some(sh),
            },
            wgpu::Extent3d {
                width: sw,
                height: sh,
                depth_or_array_layers: 1,
            },
        );

        // Zoom crop: a rectangle of the rendered frame.
        let vw = view[2].clamp(1.0, sw as f32);
        let vh = view[3].clamp(1.0, sh as f32);
        let vx0 = view[0].clamp(0.0, sw as f32 - vw);
        let vy0 = view[1].clamp(0.0, sh as f32 - vh);
        // Aspect-correct letterbox of the visible view, centered.
        let (scale, ox, oy) = letterbox_f((w, h), vw, vh);
        let dst = (vw * scale, vh * scale);
        let origin = (ox, oy);
        let params: [f32; PARAMS_FLOATS] = [
            vw,
            vh,
            origin.0,
            origin.1,
            dst.0,
            dst.1,
            grid.strength,
            grid.gain,
            grid.gamma,
            grid.tint,
            grid.stripe_halfwidth,
            grid.row_halfwidth,
            if grid.bgr { 1.0 } else { 0.0 },
            if self.srgb_surface { 1.0 } else { 0.0 },
            vx0,
            vy0,
            sw as f32,
            sh as f32,
            grid.scale_mode as f32,
            if self.hd_frame && self.hd_layout.0 > 0 { 1.0 } else { 0.0 },
            self.hd_layout.0 as f32,
            self.hd_layout.1 as f32,
            self.hd_layout.2 as f32,
            if self.hd_frame && self.hd_below_frame { 1.0 } else { 0.0 },
            // Wide pictures, only with this frame's HD values, which tell where the backdrop is.
            self.wide_params[0], self.wide_params[1], self.wide_params[2], self.wide_params[3],
            self.wide_params[4], self.wide_params[5], self.wide_params[6], self.wide_params[7],
            if self.hd_frame { self.wide_params[8] } else { 0.0 }, self.wide_params[9], self.wide_params[10], 0.0,
        ];
        self.hd_frame = false;
        self.hd_below_frame = false;
        self.wide_params[8] = 0.0;
        self.queue
            .write_buffer(&self.uniforms, 0, as_bytes(&params));
        if let (Some(times), Some(start)) = (self.cpu_timings.as_mut(), upload_start) {
            times.setup_upload = Some(start.elapsed());
        }

        let acquire_start = self.cpu_timings.as_ref().map(|_| Instant::now());
        let frame = self.recovery.acquire(|reconfigure| {
            if reconfigure {
                configure_surface(&self.surface, &self.device, &self.config)
                    .map_err(SurfaceAcquireError::Fatal)?;
            }
            use wgpu::CurrentSurfaceTexture::*;
            match self.surface.get_current_texture() {
                Success(frame) | Suboptimal(frame) => Ok(frame),
                Timeout | Occluded => Err(SurfaceAcquireError::Unavailable),
                Lost => Err(SurfaceAcquireError::Lost),
                Outdated => Err(SurfaceAcquireError::Outdated),
                Validation => Err(SurfaceAcquireError::Fatal(
                    "surface acquisition failed validation".into(),
                )),
            }
        });
        if let (Some(times), Some(start)) = (self.cpu_timings.as_mut(), acquire_start) {
            times.acquire = Some(start.elapsed());
        }
        self.device_result()?;
        let Some(frame) = frame? else {
            self.flush_uploads();
            return Ok(PresentOutcome::Skipped);
        };
        let encode_start = self.cpu_timings.as_ref().map(|_| Instant::now());
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let sample = if self.gpu_sampling {
            self.gpu_profile.as_mut().and_then(|profile| profile.reserve())
        } else { None };
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("screen-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: sample.map(|index| self.gpu_profile.as_ref().unwrap().writes(index)),
                occlusion_query_set: None,                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..3, 0..1);
            for ui in self.ui_layer.iter().flatten() {ui.draw(&mut pass, (self.config.width, self.config.height));}
        }
        if let Some(index) = sample { self.gpu_profile.as_ref().unwrap().resolve(&mut encoder, index); }
        let command = encoder.finish();
        self.device_result()?;
        if let (Some(times), Some(start)) = (self.cpu_timings.as_mut(), encode_start) {
            times.encode = Some(start.elapsed());
        }
        let submit_start = self.cpu_timings.as_ref().map(|_| Instant::now());
        self.queue.submit([command]);
        self.pending_uploads.submitted();
        self.device_result()?;
        if let Some(index) = sample { self.gpu_profile.as_ref().unwrap().map(index); }
        if let (Some(times), Some(start)) = (self.cpu_timings.as_mut(), submit_start) {
            times.submit = Some(start.elapsed());
        }
        let present_start = self.cpu_timings.as_ref().map(|_| Instant::now());
        self.queue.present(frame);
        if let (Some(times), Some(start)) = (self.cpu_timings.as_mut(), present_start) {
            times.present = Some(start.elapsed());
        }
        Ok(PresentOutcome::Presented)
    }
}

fn bytemuck_cast(rgba: &[[u8; 4]]) -> &[u8] {
    // [[u8;4]] is layout-identical to a flat byte slice.
    unsafe { std::slice::from_raw_parts(rgba.as_ptr().cast(), rgba.len() * 4) }
}

/// Floats of the shader's `Params`, and their bytes.
const PARAMS_FLOATS: usize = 36;
const PARAMS_BYTES: u64 = PARAMS_FLOATS as u64 * 4;

fn as_bytes(v: &[f32; PARAMS_FLOATS]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), PARAMS_BYTES as usize) }
}

/// A wide picture of a mod for `Presenter::set_wide`: RGBA `pixels` of `size`, `scale` of its
/// pixels for one of the game, and `corner`, where the frame shows its top left pixel, in
/// pixels of the frame. `key` names the picture, so that it is sent only once.
pub struct WideDraw<'a> {
    pub key: u64,
    pub pixels: &'a [[u8; 4]],
    pub size: (u32, u32),
    pub scale: u32,
    pub corner: (f32, f32),
}

fn wide_texture(device: &wgpu::Device, width: u32, height: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("screen-wide-picture"),
        size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn wide_layout_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "windows")))]
#[path = "device_loss_tests.rs"]
mod device_loss_tests;

#[cfg(test)]
mod tests {
    #[test]
    fn hd_atlas_uses_compact_array_layers_and_avoids_gl_cube_targets() {
        assert_eq!(super::hd_atlas_dimensions(4096, 16, 2, 8192), (1, 16, 2));
        assert_eq!(super::hd_atlas_dimensions(4096, 4112, 2, 8192), (256, 4096, 2));
        assert_eq!(super::hd_atlas_dimensions(4096, 4096 * 6, 2, 8192), (256, 4096, 7));
    }
    use super::letterbox;

    #[test]
    #[ignore = "requires a working graphics adapter; run explicitly"]
    fn configuration_validation_is_returned_and_error_scopes_remain_balanced() {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
        let (device, _queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
        let invalid = || {
            let _texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("invalid-configuration-test"),
                size: wgpu::Extent3d { width: 0, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[],
            });
        };
        assert!(super::configuration_result(&device, invalid).is_err());
        // Retain an outer caller-owned scope across successful configuration.
        let outer_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        assert!(super::configuration_result(&device, || {
            let _buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: None, size: 4, usage: wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
            });
        }).is_ok());
        invalid();
        assert!(pollster::block_on(outer_scope.pop()).is_some());
        assert!(super::configuration_result(&device, || {}).is_ok());
    }

    #[test]
    fn skipped_upload_batches_are_flushed_once_and_normal_submit_consumes_them() {
        let mut pending = super::PendingUploads::default();
        let mut submits = 0;
        // Empty/zero-size frames need no submission. Multiple layer updates or
        // hiding layers must not lose an earlier queued write.
        pending.flush(|| submits += 1);
        assert_eq!(submits, 0);
        for _ in 0..120 {
            pending.mark(); // UI
            pending.mark(); // framebuffer/uniforms, same batch
            pending.flush(|| submits += 1); // timeout: transfers, no draw
            pending.flush(|| panic!("same batch submitted twice"));
        }
        assert_eq!(submits, 120);
        pending.mark(); // last UI update before a zero-size skip
        // An absent-layer update queues no write and leaves this batch intact.
        pending.flush(|| submits += 1);
        assert_eq!(submits, 121);
        pending.mark(); // restored window: regular draw submission
        pending.submitted();
        pending.flush(|| panic!("normal presentation left pending uploads"));
        pending.mark(); // next skipped frame starts a fresh batch
        pending.flush(|| submits += 1);
        assert_eq!(submits, 122);
    }

    #[test]
    fn surface_timeout_skips_without_reconfiguration_then_recovers() {
        let mut recovery = super::SurfaceRecovery::default();
        for _ in 0..120 {
            assert_eq!(recovery.acquire::<()>(|retry| {
                assert!(!retry);
                Err(super::SurfaceAcquireError::Unavailable)
            }), Ok(None));
        }
        assert_eq!(recovery.acquire(|retry| {
            assert!(!retry);
            Ok(42)
        }), Ok(Some(42)));
    }

    #[test]
    fn lost_surface_reconfigures_once_and_success_resets_failure_budget() {
        let mut recovery = super::SurfaceRecovery::default();
        for _ in 0..2 {
            let mut calls = Vec::new();
            assert_eq!(recovery.acquire::<()>(|retry| {
                calls.push(retry);
                Err(super::SurfaceAcquireError::Lost)
            }), Ok(None));
            assert_eq!(calls, [false, true]);
        }
        assert_eq!(recovery.acquire(|retry| {
            if retry { Ok(7) } else { Err(super::SurfaceAcquireError::Outdated) }
        }), Ok(Some(7)));
        assert_eq!(recovery.failed_recoveries, 0);
        assert_eq!(recovery.acquire::<()>(|_| Err(super::SurfaceAcquireError::Lost)), Ok(None));
    }

    #[test]
    fn persistent_surface_loss_has_bounded_retries() {
        let mut recovery = super::SurfaceRecovery::default();
        let mut calls = 0;
        for attempt in 0..3 {
            let result = recovery.acquire::<()>(|_| {
                calls += 1;
                Err(super::SurfaceAcquireError::Outdated)
            });
            assert_eq!(result.is_err(), attempt == 2);
        }
        assert_eq!(calls, 6);
    }

    #[test]
    fn fatal_surface_errors_do_not_reconfigure() {
        for error in ["surface configuration failed", "surface acquisition failed validation"] {
            let mut recovery = super::SurfaceRecovery::default();
            let mut calls = 0;
            assert!(recovery.acquire::<()>(|retry| {
                calls += 1;
                assert!(!retry);
                Err(super::SurfaceAcquireError::Fatal(error.into()))
            }).is_err());
            assert_eq!(calls, 1);
        }
    }

    #[test]
    fn grid_shader_parses_and_validates() {
        let module = naga::front::wgsl::parse_str(&super::grid_shader(include_str!("grid.wgsl")))
            .unwrap_or_else(|e| panic!("WGSL parse: {e}"));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::default(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("WGSL validate: {e:?}"));
    }

    #[test]
    fn uniform_struct_matches_written_buffer() {
        // present() writes a [f32; PARAMS_FLOATS] buffer; the WGSL Params
        // struct is 3 vec2f + 30 scalars,
        // and field ORDER is what the Rust array encodes — this guards the
        // count so a drifted struct fails loudly instead of misreading
        // params. Slot 13 is srgb_surface, 18 scale_mode, 22 hd_rows.
        let wgsl = include_str!("grid.wgsl");
        let fields = wgsl
            .split("struct Params {")
            .nth(1)
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        let vec2s = fields.matches("vec2f").count();
        let scalars = fields.matches("f32").count();
        assert_eq!(vec2s, 3, "Params vec2 count drifted");
        assert_eq!(vec2s * 2 + scalars, super::PARAMS_FLOATS, "Params float count drifted");
        let names: Vec<&str> = fields
            .lines()
            .filter_map(|l| {
                let l = l.trim();
                l.split_once(':')
                    .filter(|(name, _)| !name.contains("//"))
                    .map(|(name, _)| name.trim())
            })
            .collect();
        assert_eq!(names[10], "srgb_surface", "slot 13");
        assert_eq!(names[names.len() - 18], "scale_mode", "slot 18");
        assert_eq!(names[names.len() - 14], "hd_rows", "slot 22");
        assert_eq!(names[names.len() - 13], "hd_below_on", "slot 23");
        assert_eq!(names[names.len() - 12], "wide0_x", "slot 24");
        assert_eq!(names[names.len() - 4], "wide_count", "slot 32");
    }

    #[test]
    fn letterbox_centers_and_scales() {
        // 240x160 into 720x480: exact 3x, no bars.
        let (s, ox, oy) = letterbox((720, 480), 240, 160);
        assert_eq!((s, ox, oy), (3.0, 0.0, 0.0));
        // Wider window: pillarboxed, centered.
        let (s, ox, oy) = letterbox((1000, 480), 240, 160);
        assert_eq!(s, 3.0);
        assert_eq!(oy, 0.0);
        assert!((ox - 140.0).abs() < 1e-3);
        // Zoomed-out view (372 cols) in the same window letterboxes top/bottom.
        let (s, _, oy) = letterbox((1116, 720), 372, 160);
        assert_eq!(s, 3.0);
        assert!((oy - 120.0).abs() < 1e-3);
    }
}

fn hd_values_texture(device: &wgpu::Device, width: u32, height: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("screen-hd-values"),
        size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        // The value of the pixel, then its effect.
        format: wgpu::TextureFormat::Rg32Uint,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn hd_below_texture(device: &wgpu::Device, width: u32, height: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("screen-hd-below"),
        size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R32Uint,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn hd_atlas_texture(device: &wgpu::Device, width: u32, height: u32, layers: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("screen-hd-atlas"),
        // The GL backend chooses a non-array target for one layer, even when
        // the texture is later viewed as D2Array by the shader.
        size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: layers.max(2) },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

/// Keep atlas layers compact and ensure GL can bind them as a 2D array.
fn hd_atlas_dimensions(width: u32, height: u32, scale: u32, max_dimension: u32) -> (u32, u32, u32) {
    let side = 8 * scale.max(1);
    let max_rows = (max_dimension.min(4096) / side).max(1);
    let rows = height.div_ceil(side).clamp(1, max_rows);
    let layer_height = rows * side;
    let mut layers = height.div_ceil(layer_height).max(2);
    // GL also treats square, six-layer multiples as cube textures.
    if width == layer_height && layers % 6 == 0 { layers += 1; }
    (rows, layer_height, layers)
}

fn screen_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    texture: &wgpu::Texture,
    uniforms: &wgpu::Buffer,
    hd_values: &wgpu::Texture,
    hd_atlas: &wgpu::Texture,
    hd_below: &wgpu::Texture,
    wide: [&wgpu::Texture; 2],
) -> wgpu::BindGroup {
    let view = |texture: &wgpu::Texture| texture.create_view(&wgpu::TextureViewDescriptor::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("screen-bind"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view(texture)) },
            wgpu::BindGroupEntry { binding: 1, resource: uniforms.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&view(hd_values)) },
            wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&view(hd_below)) },
            wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&view(wide[0])) },
            wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&view(wide[1])) },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(&hd_atlas.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2Array),
                    ..Default::default()
                })),
            },
        ],
    })
}

fn bytemuck_cast_u32(values: &[u32]) -> &[u8] {
    // SAFETY: u32 has no padding and any byte view of it is valid.
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast(), std::mem::size_of_val(values)) }
}
