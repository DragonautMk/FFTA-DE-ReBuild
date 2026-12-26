// Band-limited screen-grid + scaling pass.
//
// The grid algorithm: every subpixel stripe (3 vertical BGR stripes per
// source pixel) and every scanline row has a smooth polynomial aperture
// profile; for each output pixel we integrate that profile analytically
// over the output pixel's source-space footprint (the antiderivative is
// closed-form). All frequency content above the output Nyquist is removed
// exactly, so the grid cannot moire at any window size, integer scale or
// not, and energy is conserved as the window scales. This is a clean-room
// implementation of the published band-limited-grid integration math
// (aperture profiles (1-x^2-x^4+x^6)^2 horizontally, (1-2x^4+x^6)^2
// vertically).
//
// With grid_strength = 0 the pass degrades to exact area-averaged ("sharp
// pixel") scaling in display-encoded space: pixel-perfect at integer
// scales, alias-free at fractional ones.

struct Params {
    src_size: vec2f,     // visible view size in source pixels (cols, rows), may be fractional
    dst_origin: vec2f,   // letterbox offset, physical px
    dst_size: vec2f,     // scaled image size, physical px
    grid_strength: f32,  // 0 = flat scaling, 1 = full grid
    gain: f32,           // pre-linearization gain inside the grid model
    gamma: f32,          // grid model linearization exponent (pure pow)
    tint: f32,           // stripe self-transmission (diagonal subpixel tint)
    stripe_d: f32,       // stripe aperture half-width, subpixel units
    row_d: f32,          // row aperture half-width, pixel units
    bgr: f32,            // 1.0 = blue stripe leftmost (panel order)
    srgb_surface: f32,   // 1.0 = surface view re-encodes sRGB; pre-decode output
    view_x0: f32,        // first visible source column (zoom crop, may be fractional)
    view_y0: f32,        // first visible source row (zoom crop)
    tex_w: f32,          // uploaded frame size in texels
    tex_h: f32,
    scale_mode: f32,     // 0 = off (exact area average), 1 = nearest, 2 = sharp bilinear, 3 = EPX
    hd_on: f32,          // 1.0 = this frame has HD values
    hd_scale: f32,       // pixels of an HD cell per pixel of the game
    hd_per_row: f32,     // cells in a row of the atlas
    hd_rows: f32,        // rows of cells in a layer of the atlas
    hd_below_on: f32,    // 1.0 = this frame has values of lower layers of blends
    // Wide pictures of mods (docs/asset_pack.md#wide-pictures): for each, the frame
    // position of its top left pixel and its size, in pixels of the game.
    wide0_x: f32,
    wide0_y: f32,
    wide0_w: f32,
    wide0_h: f32,
    wide1_x: f32,
    wide1_y: f32,
    wide1_w: f32,
    wide1_h: f32,
    wide_count: f32,     // wide pictures this frame, 0 to 2, bottom first
    wide0_scale: f32,    // pixels of the picture per pixel of the game
    wide1_scale: f32,
    wide_pad: f32,
}

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var<uniform> P: Params;
// HD pictures (gba_core::hd): per frame pixel 0 or valid bit 31, mirroring
// 28-29, atlas cell from bit 6, texel row 3-5 and column 0-2, then the blend or
// fade that changed the pixel (gba_core::hd::effect); and the atlas of cells.
@group(0) @binding(2) var hd_values: texture_2d<u32>;
@group(0) @binding(3) var hd_atlas: texture_2d_array<f32>;
// In a blend where both layers have a picture, the value of the lower one.
@group(0) @binding(4) var hd_below: texture_2d<u32>;
@group(0) @binding(5) var wide0: texture_2d<f32>;
@group(0) @binding(6) var wide1: texture_2d<f32>;

// Wide pictures over the pixels that show only the game's backdrop (gba_core::hd::BACKDROP),
// with the game's fade on them.
fn wide_sample(p: vec2f, base: vec3f) -> vec3f {
    let ip = vec2i(floor(p));
    if (ip.x < 0 || ip.y < 0 || ip.x >= i32(P.tex_w) || ip.y >= i32(P.tex_h)) { return base; }
    let values = textureLoad(hd_values, ip, 0);
    if ((values.r >> 31u) != 0u || (values.g & 0x8000000u) == 0u) { return base; }
    var rgb = base;
    if (P.wide_count > 0.5) {
        rgb = wide_over(wide0, p - vec2f(P.wide0_x, P.wide0_y), vec2f(P.wide0_w, P.wide0_h), P.wide0_scale, values.g, rgb);
    }
    if (P.wide_count > 1.5) {
        rgb = wide_over(wide1, p - vec2f(P.wide1_x, P.wide1_y), vec2f(P.wide1_w, P.wide1_h), P.wide1_scale, values.g, rgb);
    }
    return rgb;
}

fn wide_over(picture: texture_2d<f32>, at: vec2f, size: vec2f, scale: f32, effect: u32, base: vec3f) -> vec3f {
    if (at.x < 0.0 || at.y < 0.0 || at.x >= size.x || at.y >= size.y) { return base; }
    let texel = textureLoad(picture, vec2i(floor(at * scale)), 0);
    return mix(base, hd_effect(effect, texel.rgb, vec3f(0.0)), texel.a);
}

// The HD picture over the game pixel under p, mixed by its alpha.
fn hd_sample(p: vec2f, base: vec3f) -> vec3f {
    let ip = vec2i(floor(p));
    if (ip.x < 0 || ip.y < 0 || ip.x >= i32(P.tex_w) || ip.y >= i32(P.tex_h)) { return base; }
    let values = textureLoad(hd_values, ip, 0);
    let value = values.r;
    if ((value >> 31u) == 0u) { return base; }
    let hd = hd_texel(value, fract(p));
    // The other layer of a blend: its own picture, where it has one, over its game color.
    var other = vec3f(f32(values.g & 31u), f32((values.g >> 5u) & 31u), f32((values.g >> 10u) & 31u)) / 31.0;
    var lower_value = 0u;
    if (P.hd_below_on > 0.5) { lower_value = textureLoad(hd_below, ip, 0).r; }
    if ((lower_value >> 31u) != 0u) {
        let lower = hd_texel(lower_value, fract(p));
        other = mix(other, lower.rgb, lower.a);
    }
    return mix(base, hd_effect(values.g, hd.rgb, other), hd.a);
}

// The texel of the picture for presenter value `value`, at `inside_in` within its game pixel.
fn hd_texel(value: u32, inside_in: vec2f) -> vec4f {
    let cell = (value >> 6u) & 0x3fffffu;
    // A mirrored cell mirrors the detail inside each game pixel too.
    var inside = inside_in;
    if (((value >> 28u) & 1u) != 0u) { inside.x = 1.0 - inside.x; }
    if (((value >> 29u) & 1u) != 0u) { inside.y = 1.0 - inside.y; }
    let per_row = u32(P.hd_per_row);
    let per_layer = per_row * u32(P.hd_rows);
    let layer = cell / per_layer;
    let at_layer = cell % per_layer;
    let side = 8.0 * P.hd_scale;
    let origin = vec2f(f32(at_layer % per_row), f32(at_layer / per_row)) * side;
    let texel = vec2f(f32(value & 7u), f32((value >> 3u) & 7u)) + inside;
    let at = vec2i(origin + min(texel * P.hd_scale, vec2f(side - 0.5)));
    return textureLoad(hd_atlas, at, i32(layer), 0);
}

// The blend or fade of the game, on a color of the picture, with `other` for the other layer
// of a blend; see gba_core::hd::apply_effect_over.
fn hd_effect(effect: u32, rgb: vec3f, other: vec3f) -> vec3f {
    let weight = f32((effect >> 15u) & 31u) / 16.0;
    let other_weight = f32((effect >> 20u) & 31u) / 16.0;
    switch ((effect >> 25u) & 3u) {
        case 1u: { return min(rgb * weight + other * other_weight, vec3f(1.0)); }
        case 2u: { return rgb + (vec3f(1.0) - rgb) * weight; }
        case 3u: { return rgb - rgb * weight; }
        default: { return rgb; }
    }
}

struct VsOut {
    @builtin(position) pos: vec4f,
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    // Fullscreen triangle.
    var out: VsOut;
    let x = f32(i32(vi & 1u) * 4 - 1);
    let y = f32(i32(vi >> 1u) * 4 - 1);
    out.pos = vec4f(x, y, 0.0, 1.0);
    return out;
}

fn fetch(x: i32, y: i32) -> vec3f {
    // Absolute texel coordinates inside the uploaded frame. The zoom crop is
    // applied to the sampling position in fs_main, so pixels just outside the
    // crop are real neighbours rather than clamped copies of the edge.
    let c = vec2i(clamp(x, 0, i32(P.tex_w) - 1), clamp(y, 0, i32(P.tex_h) - 1));
    return textureLoad(src, c, 0).rgb;
}

// The grid must sample HD art too; sampling only src erases it at full strength.
fn fetch_grid(x: i32, y: i32, p: vec2f) -> vec3f {
    let base = fetch(x, y);
    if (P.hd_on < 0.5) { return base; }
    let at = vec2f(f32(x), f32(y)) + fract(p);
    return wide_sample(at, hd_sample(at, base));
}

// 1-D overlap of the box footprint [p-du/2, p+du/2] with source cell
// [j, j+1], normalized by du: exact area-average ("sharp pixel") weight.
fn box_overlap(j: f32, p: f32, du: f32) -> f32 {
    let lo = max(j, p - du * 0.5);
    let hi = min(j + 1.0, p + du * 0.5);
    return max(hi - lo, 0.0) / du;
}

// Exact area-averaged scaling in encoded space.
fn flat_sample(p: vec2f, du: vec2f) -> vec3f {
    let ix = i32(floor(p.x));
    let iy = i32(floor(p.y));
    var acc = vec3f(0.0);
    for (var dy = -1; dy <= 1; dy++) {
        let wy = box_overlap(f32(iy + dy), p.y, du.y);
        if (wy <= 0.0) { continue; }
        for (var dx = -1; dx <= 1; dx++) {
            let wx = box_overlap(f32(ix + dx), p.x, du.x);
            if (wx <= 0.0) { continue; }
            acc += fetch(ix + dx, iy + dy) * wx * wy;
        }
    }
    return acc;
}

// Nearest neighbour: the texel under the output pixel center.
fn nearest_sample(p: vec2f) -> vec3f {
    return fetch(i32(floor(p.x)), i32(floor(p.y)));
}

// Sharp bilinear: texels stay flat (pixel-perfect) and only the seam between
// two texels is blended, over exactly one output pixel. Equal-width pixels at
// integer scales, clean edges without blur at fractional ones.
fn sharp_sample(p: vec2f, scale: vec2f) -> vec3f {
    let e = round(p);                              // nearest texel edge
    let w = clamp((p - e) * scale + vec2f(0.5), vec2f(0.0), vec2f(1.0));
    let ex = i32(e.x);
    let ey = i32(e.y);
    let top = mix(fetch(ex - 1, ey - 1), fetch(ex, ey - 1), w.x);
    let bot = mix(fetch(ex - 1, ey), fetch(ex, ey), w.x);
    return mix(top, bot, w.y);
}

// EPX / Scale2x: each source texel becomes 2x2 sub-pixels; a sub-pixel takes
// the value of its adjacent neighbour when two orthogonal neighbours agree
// and the opposite pair does not (rounds diagonals, keeps flat areas flat).
// (x, y) are coordinates on the 2x grid.
fn epx_px(x: i32, y: i32) -> vec3f {
    let ix = x >> 1u;
    let iy = y >> 1u;
    let qx = x & 1;
    let qy = y & 1;
    let m = fetch(ix, iy);
    let a = fetch(ix, iy - 1);     // up
    let b = fetch(ix + 1, iy);     // right
    let c = fetch(ix - 1, iy);     // left
    let d = fetch(ix, iy + 1);     // down
    var r = m;
    if (qx == 0 && qy == 0) {
        if (all(c == a) && any(c != d) && any(a != b)) { r = a; }
    } else if (qx == 1 && qy == 0) {
        if (all(a == b) && any(a != c) && any(b != d)) { r = b; }
    } else if (qx == 0 && qy == 1) {
        if (all(d == c) && any(d != b) && any(c != a)) { r = c; }
    } else {
        if (all(b == d) && any(b != a) && any(d != c)) { r = d; }
    }
    return r;
}

// EPX image sampled like sharp_sample, on the 2x grid: flat sub-pixels with
// only the seam between two of them blended over one output pixel.
fn epx_sample(p: vec2f, scale: vec2f) -> vec3f {
    let p2 = p * 2.0;
    let s2 = scale * 0.5;
    let e = round(p2);
    let w = clamp((p2 - e) * s2 + vec2f(0.5), vec2f(0.0), vec2f(1.0));
    let ex = i32(e.x);
    let ey = i32(e.y);
    let top = mix(epx_px(ex - 1, ey - 1), epx_px(ex, ey - 1), w.x);
    let bot = mix(epx_px(ex - 1, ey), epx_px(ex, ey), w.x);
    return mix(top, bot, w.y);
}

// Piecewise sRGB EOTF (decode): inverse of the encode an sRGB surface view
// applies on write. Our pipeline's output is already display-encoded bytes;
// when the only available surface format is *Srgb the hardware would encode
// them AGAIN, so we pre-decode the final color and the re-encode lands the
// intended bytes. Exact piecewise curve, not pow(2.2).
fn srgb_eotf(c: vec3f) -> vec3f {
    let lo = c / 12.92;
    let hi = pow((c + vec3f(0.055)) / 1.055, vec3f(2.4));
    return select(hi, lo, c <= vec3f(0.04045));
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4f {
    let q = in.pos.xy - P.dst_origin;
    var rgb = vec3f(0.0); // letterbox black (fixed point of the EOTF)
    if (q.x >= 0.0 && q.y >= 0.0 && q.x < P.dst_size.x && q.y < P.dst_size.y) {
        let scale = P.dst_size / P.src_size;
        let p = q / scale + vec2f(P.view_x0, P.view_y0); // source-space position, pixel units
        let du = 1.0 / scale;       // source pixels per output pixel

        var flat: vec3f;
        if (P.scale_mode > 2.5) {
            flat = epx_sample(p, scale);
        } else if (P.scale_mode > 1.5) {
            flat = sharp_sample(p, scale);
        } else if (P.scale_mode > 0.5) {
            flat = nearest_sample(p);
        } else {
            flat = flat_sample(p, du);
        }
        if (P.hd_on > 0.5) {
            flat = hd_sample(p, flat);
            flat = wide_sample(p, flat);
        }
        rgb = apply_grid(flat, p, scale);
    }
    if (P.srgb_surface > 0.5) {
        rgb = srgb_eotf(clamp(rgb, vec3f(0.0), vec3f(1.0)));
    }
    return vec4f(rgb, 1.0);
}
