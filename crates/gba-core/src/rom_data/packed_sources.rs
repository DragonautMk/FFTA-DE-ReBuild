//! Declarative registry of raw packed-source resources.
//!
//! A packed-source resource is a list of original ROM spans copied verbatim
//! into one `.bin` file, with each span's offset, length, SHA-256 and role in
//! the manifest. At runtime the bytes are served back to the guest at their
//! original addresses. Verification, dataset I/O, size budgets, runtime
//! attachment and guest reads are all driven by this table.
//!
//! Spans are either fixed (a `SOURCES` table, emitted by `emit_packed_source`)
//! or computed by the extractor from the ROM and earlier resources (emitted by
//! `emit_computed_packed_source` next to that logic). A new fixed table needs
//! only its `SOURCES` module and one entry here; a computed one also needs its
//! range function at its emission point.
//!
//! Each entry is emitted at its historical manifest position, so existing
//! datasets keep byte-identical manifests; dataset hashes for registry entries
//! are assigned by ID, not position. The registry lists entries in that same
//! manifest order, which is also the order in which they were introduced.
use std::ops::Range;

use super::{
    PRE_TILEMAP_TYPE2_REVISION, PRE_TILEMAP_DIRECT_REVISION, PRE_COMPACT_CELL_BANK_REVISION,
    PRE_BACKGROUND_EFFECT_GRAPHICS_REVISION, PRE_LOCALIZED_OBJ_ANIMATION_BANKS_REVISION,
    PRE_BACKGROUND_SCREEN_BANKS_REVISION, PRE_PHYSICAL_AUDIO_BANKS_REVISION,
    PRE_PHYSICAL_COMPACT_OBJ_REGION_REVISION, PRE_COUNTED_EFFECT_TABLES_REVISION,
    PRE_PHYSICAL_UNIT_OBJ_BANK_REVISION,
    AUDIO_DIRECTORY_ID, AUDIO_TONES_ID, COMPACT_OBJ_ANIMATIONS_ID, COMPACT_PRIMARY_ALIAS_ID,
    FIRAGA_6C12C8_OBJ_BANK_ID, FIRAGA_ADJACENT_COMPACT_OBJ_BANK_ID, FIRAGA_COMPACT_OBJ_BANK_ID,
    FIRAGA_INDEXED_OBJ_BANK_ID, FIRAGA_TRANSFER_PROGRAM_ID, INDEXED_TILEMAP_CONTROLS_ID,
    OBJ_STATIC_LISTS_ID, OBSERVED_TILEMAP_DESCRIPTOR_ID, OBSERVED_TILEMAP_ROW_ID,
    OCTONARY_COMPACT_OBJ_ANIMATIONS_ID, QUATERNARY_COMPACT_OBJ_ANIMATIONS_ID,
    QUINARY_COMPACT_OBJ_ANIMATIONS_ID, SCRIPT39_REGISTRY_POSES_ID, SCRIPT39_SPECIAL_POSES_ID,
    SECONDARY_COMPACT_OBJ_ANIMATIONS_ID, SENARY_COMPACT_OBJ_ANIMATIONS_ID,
    SEPTENARY_COMPACT_OBJ_ANIMATIONS_ID, SOIL_SCOPED_VALUES_ID, TERTIARY_COMPACT_OBJ_ANIMATIONS_ID,
    TILEMAP_STREAM_BANK_ID, TILEMAP_TRANSFER_DIRECTORY_ID, UNIT_OBJ_ALTERNATE_BATTLE_ID,
    UNIT_OBJ_EQUIPMENT_ID, UNIT_OBJ_INITIAL_POSE_ID, UNIT_OBJ_NORMAL_BATTLE_ID,
    UNIT_OBJ_SCRIPT_OVERRIDE_ID, UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_ID,
    UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_ID, UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_ID,
    UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_ID,
    screen_update_tables, grouped_selection_tables, fixed_screen_maps, localized_layout_tables, direct_rectangle_directory, indexed_ui_tilemaps, map_height_digits, queued_ui_maps, screen_palette_bank, indexed_tile_attributes, screen_curve_bank, full_screen_map, save_crc32_table, screen_effect_motion, localized_inline_ui, direct_rectangle_bank, flash_and_division_tables, indexed_pair_membership_tables, tiered_draw_rows, configuration_callback_sources, menu_selection_banks, queued_matrix_sources, effect_parameter_sources, effect_group_sources, effect_table_sources, link_string_sources, residual_obj_sources, single_effect_group_sources, branch_timed_sound_sources,
    BLEND_PROGRAMS_ID, COMPACT_OBJ_CATALOG_ID, COPIED_HALFWORD_LOOKUPS_ID, DIRECT_RECTANGLE_DIRECTORY_ID, FIRAGA_COPIED_MATRICES_ID, FIRAGA_PALETTE_ROWS_ID, FIRAGA_QUEUED_TRANSFER_ID, FONT_BANK_ID, INDEXED_GRAPHICS_ID, LAYERED_OBJ_ANIMATIONS_ID, OBSERVED_TILEMAP_ID, RECORDS4_ID, SOIL_REMAINING_RECTANGLES_ID, THUMB_PC_LITERALS_ID, TILEMAP_TYPE2_ID, UI_CUSTOM_GRAPHICS_ID, UI_RAW_PALETTES_ID, WHITE_FLOWERS_ISOLATED_VALUES_ID,
};

/// One raw packed-source resource.
#[derive(Debug, PartialEq, Eq)]
pub struct PackedSourceSpec {
    pub id: &'static str,
    pub file: &'static str,
    pub format: &'static str,
    /// Human-readable name used in error messages.
    pub label: &'static str,
    /// Input guard for the dataset file; equals the packed length of fixed spans.
    pub max_file_bytes: u64,
    pub sources: PackedSpans,
    /// Dependencies at the current revision. A computed emitter may pass an
    /// older prefix of this list for an older selected revision.
    pub dependencies: &'static [&'static str],
    /// The resource is emitted for every (extractor, decoder) revision above this one.
    pub after_revision: (u32, u32),
}

/// Where a packed resource's ROM spans come from.
#[derive(Debug, PartialEq, Eq)]
pub enum PackedSpans {
    /// Fixed spans in manifest order, copied verbatim.
    Fixed(&'static [(Range<u32>, &'static str)]),
    /// Spans the extractor derives from the ROM and the resources emitted
    /// before this one; `emit_computed_packed_source` receives them.
    Computed,
}

impl PackedSourceSpec {
    pub fn present_at(&self, revision: (u32, u32)) -> bool {
        revision > self.after_revision
    }
}

pub const TILEMAP_TYPE2: PackedSourceSpec = PackedSourceSpec {
    id: super::TILEMAP_TYPE2_ID,
    file: super::TILEMAP_TYPE2_FILE,
    format: super::TILEMAP_TYPE2_FORMAT,
    label: "Type-2 tilemap transfer file",
    max_file_bytes: super::MAX_TILEMAP_TYPE2_FILE_BYTES,
    sources: PackedSpans::Computed,
    dependencies: &[
        OBSERVED_TILEMAP_ID,
        OBSERVED_TILEMAP_ROW_ID,
        FIRAGA_TRANSFER_PROGRAM_ID,
        FIRAGA_PALETTE_ROWS_ID,
    ],
    after_revision: PRE_TILEMAP_TYPE2_REVISION,
};

pub const TILEMAP_DIRECT: PackedSourceSpec = PackedSourceSpec {
    id: super::TILEMAP_DIRECT_ID,
    file: super::TILEMAP_DIRECT_FILE,
    format: super::TILEMAP_DIRECT_FORMAT,
    label: "Direct tilemap transfer file",
    max_file_bytes: super::MAX_TILEMAP_DIRECT_FILE_BYTES,
    sources: PackedSpans::Computed,
    dependencies: &[
        OBSERVED_TILEMAP_ROW_ID,
        OBSERVED_TILEMAP_DESCRIPTOR_ID,
        COMPACT_PRIMARY_ALIAS_ID,
        INDEXED_TILEMAP_CONTROLS_ID,
        TILEMAP_STREAM_BANK_ID,
        // Added after the tilemap-origin revision.
        THUMB_PC_LITERALS_ID,
        // Added after the projected-directory revision.
        TILEMAP_TRANSFER_DIRECTORY_ID,
        SOIL_SCOPED_VALUES_ID,
        FIRAGA_TRANSFER_PROGRAM_ID,
    ],
    after_revision: PRE_TILEMAP_DIRECT_REVISION,
};

pub const COMPACT_CELL_BANK: PackedSourceSpec = PackedSourceSpec {
    id: super::COMPACT_CELL_BANK_ID,
    file: super::COMPACT_CELL_BANK_FILE,
    format: super::COMPACT_CELL_BANK_FORMAT,
    label: "Compact-cell bank file",
    max_file_bytes: super::MAX_COMPACT_CELL_BANK_FILE_BYTES,
    sources: PackedSpans::Computed,
    dependencies: &[],
    after_revision: PRE_COMPACT_CELL_BANK_REVISION,
};

pub const BACKGROUND_EFFECT_GRAPHICS: PackedSourceSpec = PackedSourceSpec {
    id: super::BACKGROUND_EFFECT_GRAPHICS_ID,
    file: super::BACKGROUND_EFFECT_GRAPHICS_FILE,
    format: super::BACKGROUND_EFFECT_GRAPHICS_FORMAT,
    label: "Background effect graphics file",
    max_file_bytes: super::MAX_BACKGROUND_EFFECT_GRAPHICS_FILE_BYTES,
    sources: PackedSpans::Computed,
    dependencies: &[],
    after_revision: PRE_BACKGROUND_EFFECT_GRAPHICS_REVISION,
};

pub const LOCALIZED_OBJ_ANIMATION_BANKS: PackedSourceSpec = PackedSourceSpec {
    id: super::LOCALIZED_OBJ_ANIMATION_BANKS_ID,
    file: super::LOCALIZED_OBJ_ANIMATION_BANKS_FILE,
    format: super::LOCALIZED_OBJ_ANIMATION_BANKS_FORMAT,
    label: "Localized OBJ animation file",
    max_file_bytes: super::MAX_LOCALIZED_OBJ_ANIMATION_BANKS_FILE_BYTES,
    sources: PackedSpans::Computed,
    dependencies: &[
        OBJ_STATIC_LISTS_ID,
        FIRAGA_INDEXED_OBJ_BANK_ID,
        THUMB_PC_LITERALS_ID,
        UI_CUSTOM_GRAPHICS_ID,
        INDEXED_GRAPHICS_ID,
    ],
    after_revision: PRE_LOCALIZED_OBJ_ANIMATION_BANKS_REVISION,
};

pub const BACKGROUND_SCREEN_BANKS: PackedSourceSpec = PackedSourceSpec {
    id: super::BACKGROUND_SCREEN_BANKS_ID,
    file: super::BACKGROUND_SCREEN_BANKS_FILE,
    format: super::BACKGROUND_SCREEN_BANKS_FORMAT,
    label: "Background screen bank file",
    max_file_bytes: super::MAX_BACKGROUND_SCREEN_BANKS_FILE_BYTES,
    sources: PackedSpans::Computed,
    dependencies: &[],
    after_revision: PRE_BACKGROUND_SCREEN_BANKS_REVISION,
};

pub const PHYSICAL_AUDIO_BANKS: PackedSourceSpec = PackedSourceSpec {
    id: super::PHYSICAL_AUDIO_BANKS_ID,
    file: super::PHYSICAL_AUDIO_BANKS_FILE,
    format: super::PHYSICAL_AUDIO_BANKS_FORMAT,
    label: "Physical tone bank file",
    max_file_bytes: super::MAX_PHYSICAL_AUDIO_BANKS_FILE_BYTES,
    sources: PackedSpans::Computed,
    dependencies: &[
        AUDIO_DIRECTORY_ID,
        AUDIO_TONES_ID,
    ],
    after_revision: PRE_PHYSICAL_AUDIO_BANKS_REVISION,
};

pub const PHYSICAL_COMPACT_OBJ_REGION: PackedSourceSpec = PackedSourceSpec {
    id: super::PHYSICAL_COMPACT_OBJ_REGION_ID,
    file: super::PHYSICAL_COMPACT_OBJ_REGION_FILE,
    format: super::PHYSICAL_COMPACT_OBJ_REGION_FORMAT,
    label: "Physical compact OBJ file",
    max_file_bytes: super::MAX_PHYSICAL_COMPACT_OBJ_REGION_FILE_BYTES,
    sources: PackedSpans::Computed,
    dependencies: &[
        OBJ_STATIC_LISTS_ID,
        COMPACT_OBJ_ANIMATIONS_ID,
        SECONDARY_COMPACT_OBJ_ANIMATIONS_ID,
        TERTIARY_COMPACT_OBJ_ANIMATIONS_ID,
        QUATERNARY_COMPACT_OBJ_ANIMATIONS_ID,
        QUINARY_COMPACT_OBJ_ANIMATIONS_ID,
        SENARY_COMPACT_OBJ_ANIMATIONS_ID,
        SEPTENARY_COMPACT_OBJ_ANIMATIONS_ID,
        OCTONARY_COMPACT_OBJ_ANIMATIONS_ID,
        COMPACT_OBJ_CATALOG_ID,
        FIRAGA_COMPACT_OBJ_BANK_ID,
        FIRAGA_ADJACENT_COMPACT_OBJ_BANK_ID,
        FIRAGA_6C12C8_OBJ_BANK_ID,
        THUMB_PC_LITERALS_ID,
    ],
    after_revision: PRE_PHYSICAL_COMPACT_OBJ_REGION_REVISION,
};

pub const COUNTED_EFFECT_TABLES: PackedSourceSpec = PackedSourceSpec {
    id: super::COUNTED_EFFECT_TABLES_ID,
    file: super::COUNTED_EFFECT_TABLES_FILE,
    format: super::COUNTED_EFFECT_TABLES_FORMAT,
    label: "Counted effect table file",
    max_file_bytes: super::MAX_COUNTED_EFFECT_TABLES_FILE_BYTES,
    sources: PackedSpans::Computed,
    dependencies: &[],
    after_revision: PRE_COUNTED_EFFECT_TABLES_REVISION,
};

pub const PHYSICAL_UNIT_OBJ_BANK: PackedSourceSpec = PackedSourceSpec {
    id: super::PHYSICAL_UNIT_OBJ_BANK_ID,
    file: super::PHYSICAL_UNIT_OBJ_BANK_FILE,
    format: super::PHYSICAL_UNIT_OBJ_BANK_FORMAT,
    label: "Physical unit OBJ bank",
    max_file_bytes: super::MAX_PHYSICAL_UNIT_OBJ_BANK_FILE_BYTES,
    sources: PackedSpans::Computed,
    dependencies: &[
        UNIT_OBJ_INITIAL_POSE_ID,
        UNIT_OBJ_EQUIPMENT_ID,
        UNIT_OBJ_NORMAL_BATTLE_ID,
        UNIT_OBJ_ALTERNATE_BATTLE_ID,
        UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_ID,
        UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_ID,
        UNIT_OBJ_SCRIPT_OVERRIDE_ID,
        UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_ID,
        UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_ID,
        SCRIPT39_REGISTRY_POSES_ID,
        SCRIPT39_SPECIAL_POSES_ID,
        THUMB_PC_LITERALS_ID,
    ],
    after_revision: PRE_PHYSICAL_UNIT_OBJ_BANK_REVISION,
};

pub const SCREEN_UPDATE_TABLES: PackedSourceSpec = PackedSourceSpec {
    id: super::SCREEN_UPDATE_TABLES_ID,
    file: super::SCREEN_UPDATE_TABLES_FILE,
    format: super::SCREEN_UPDATE_TABLES_FORMAT,
    label: "Screen update table file",
    max_file_bytes: super::MAX_SCREEN_UPDATE_TABLES_FILE_BYTES,
    sources: PackedSpans::Fixed(&screen_update_tables::SOURCES),
    dependencies: &[COMPACT_OBJ_CATALOG_ID],
    after_revision: super::PRE_SCREEN_UPDATE_TABLES_REVISION,
};

pub const GROUPED_SELECTION_TABLES: PackedSourceSpec = PackedSourceSpec {
    id: super::GROUPED_SELECTION_TABLES_ID,
    file: super::GROUPED_SELECTION_TABLES_FILE,
    format: super::GROUPED_SELECTION_TABLES_FORMAT,
    label: "Grouped selection table file",
    max_file_bytes: super::MAX_GROUPED_SELECTION_TABLES_FILE_BYTES,
    sources: PackedSpans::Fixed(&grouped_selection_tables::SOURCES),
    dependencies: &[WHITE_FLOWERS_ISOLATED_VALUES_ID, THUMB_PC_LITERALS_ID],
    after_revision: super::PRE_GROUPED_SELECTION_TABLES_REVISION,
};

pub const FIXED_SCREEN_MAPS: PackedSourceSpec = PackedSourceSpec {
    id: super::FIXED_SCREEN_MAPS_ID,
    file: super::FIXED_SCREEN_MAPS_FILE,
    format: super::FIXED_SCREEN_MAPS_FORMAT,
    label: "Fixed screen map file",
    max_file_bytes: super::MAX_FIXED_SCREEN_MAPS_FILE_BYTES,
    sources: PackedSpans::Fixed(&fixed_screen_maps::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_FIXED_SCREEN_MAPS_REVISION,
};

pub const LOCALIZED_LAYOUT_TABLES: PackedSourceSpec = PackedSourceSpec {
    id: super::LOCALIZED_LAYOUT_TABLES_ID,
    file: super::LOCALIZED_LAYOUT_TABLES_FILE,
    format: super::LOCALIZED_LAYOUT_TABLES_FORMAT,
    label: "Localized layout table file",
    max_file_bytes: super::MAX_LOCALIZED_LAYOUT_TABLES_FILE_BYTES,
    sources: PackedSpans::Fixed(&localized_layout_tables::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_LOCALIZED_LAYOUT_TABLES_REVISION,
};

pub const DIRECT_RECTANGLE_DIRECTORY: PackedSourceSpec = PackedSourceSpec {
    id: super::DIRECT_RECTANGLE_DIRECTORY_ID,
    file: super::DIRECT_RECTANGLE_DIRECTORY_FILE,
    format: super::DIRECT_RECTANGLE_DIRECTORY_FORMAT,
    label: "Direct rectangle directory file",
    max_file_bytes: super::MAX_DIRECT_RECTANGLE_DIRECTORY_FILE_BYTES,
    sources: PackedSpans::Fixed(&direct_rectangle_directory::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_DIRECT_RECTANGLE_DIRECTORY_REVISION,
};

pub const INDEXED_UI_TILEMAPS: PackedSourceSpec = PackedSourceSpec {
    id: super::INDEXED_UI_TILEMAPS_ID,
    file: super::INDEXED_UI_TILEMAPS_FILE,
    format: super::INDEXED_UI_TILEMAPS_FORMAT,
    label: "Indexed UI tilemap file",
    max_file_bytes: super::MAX_INDEXED_UI_TILEMAPS_FILE_BYTES,
    sources: PackedSpans::Fixed(&indexed_ui_tilemaps::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_INDEXED_UI_TILEMAPS_REVISION,
};

pub const MAP_HEIGHT_DIGITS: PackedSourceSpec = PackedSourceSpec {
    id: super::MAP_HEIGHT_DIGITS_ID,
    file: super::MAP_HEIGHT_DIGITS_FILE,
    format: super::MAP_HEIGHT_DIGITS_FORMAT,
    label: "Map-height digit file",
    max_file_bytes: super::MAX_MAP_HEIGHT_DIGITS_FILE_BYTES,
    sources: PackedSpans::Fixed(&map_height_digits::SOURCES),
    dependencies: &[FIRAGA_QUEUED_TRANSFER_ID],
    after_revision: super::PRE_MAP_HEIGHT_DIGITS_REVISION,
};

pub const QUEUED_UI_MAPS: PackedSourceSpec = PackedSourceSpec {
    id: super::QUEUED_UI_MAPS_ID,
    file: super::QUEUED_UI_MAPS_FILE,
    format: super::QUEUED_UI_MAPS_FORMAT,
    label: "Queued UI map file",
    max_file_bytes: super::MAX_QUEUED_UI_MAPS_FILE_BYTES,
    sources: PackedSpans::Fixed(&queued_ui_maps::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_QUEUED_UI_MAPS_REVISION,
};

pub const SCREEN_PALETTE_BANK: PackedSourceSpec = PackedSourceSpec {
    id: super::SCREEN_PALETTE_BANK_ID,
    file: super::SCREEN_PALETTE_BANK_FILE,
    format: super::SCREEN_PALETTE_BANK_FORMAT,
    label: "Screen palette bank",
    max_file_bytes: super::MAX_SCREEN_PALETTE_BANK_FILE_BYTES,
    sources: PackedSpans::Fixed(&screen_palette_bank::SOURCES),
    dependencies: &[UI_RAW_PALETTES_ID, LAYERED_OBJ_ANIMATIONS_ID],
    after_revision: super::PRE_SCREEN_PALETTE_BANK_REVISION,
};

pub const INDEXED_TILE_ATTRIBUTES: PackedSourceSpec = PackedSourceSpec {
    id: super::INDEXED_TILE_ATTRIBUTES_ID,
    file: super::INDEXED_TILE_ATTRIBUTES_FILE,
    format: super::INDEXED_TILE_ATTRIBUTES_FORMAT,
    label: "Indexed tile attributes",
    max_file_bytes: super::MAX_INDEXED_TILE_ATTRIBUTES_FILE_BYTES,
    sources: PackedSpans::Fixed(&indexed_tile_attributes::SOURCES),
    dependencies: &[INDEXED_GRAPHICS_ID, WHITE_FLOWERS_ISOLATED_VALUES_ID, THUMB_PC_LITERALS_ID],
    after_revision: super::PRE_INDEXED_TILE_ATTRIBUTES_REVISION,
};

pub const SCREEN_CURVE_BANK: PackedSourceSpec = PackedSourceSpec {
    id: super::SCREEN_CURVE_BANK_ID,
    file: super::SCREEN_CURVE_BANK_FILE,
    format: super::SCREEN_CURVE_BANK_FORMAT,
    label: "Screen curve bank",
    max_file_bytes: super::MAX_SCREEN_CURVE_BANK_FILE_BYTES,
    sources: PackedSpans::Fixed(&screen_curve_bank::SOURCES),
    dependencies: &[COMPACT_OBJ_CATALOG_ID],
    after_revision: super::PRE_SCREEN_CURVE_BANK_REVISION,
};

pub const FULL_SCREEN_MAP: PackedSourceSpec = PackedSourceSpec {
    id: super::FULL_SCREEN_MAP_ID,
    file: super::FULL_SCREEN_MAP_FILE,
    format: super::FULL_SCREEN_MAP_FORMAT,
    label: "Full-screen map",
    max_file_bytes: super::MAX_FULL_SCREEN_MAP_FILE_BYTES,
    sources: PackedSpans::Fixed(&full_screen_map::SOURCES),
    dependencies: &[UI_CUSTOM_GRAPHICS_ID],
    after_revision: super::PRE_FULL_SCREEN_MAP_REVISION,
};

pub const SAVE_CRC32_TABLE: PackedSourceSpec = PackedSourceSpec {
    id: super::SAVE_CRC32_TABLE_ID,
    file: super::SAVE_CRC32_TABLE_FILE,
    format: super::SAVE_CRC32_TABLE_FORMAT,
    label: "Save CRC32 table",
    max_file_bytes: super::MAX_SAVE_CRC32_TABLE_FILE_BYTES,
    sources: PackedSpans::Fixed(&save_crc32_table::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_SAVE_CRC32_TABLE_REVISION,
};

pub const SCREEN_EFFECT_MOTION: PackedSourceSpec = PackedSourceSpec {
    id: super::SCREEN_EFFECT_MOTION_ID,
    file: super::SCREEN_EFFECT_MOTION_FILE,
    format: super::SCREEN_EFFECT_MOTION_FORMAT,
    label: "Screen-effect motion",
    max_file_bytes: super::MAX_SCREEN_EFFECT_MOTION_FILE_BYTES,
    sources: PackedSpans::Fixed(&screen_effect_motion::SOURCES),
    dependencies: &[BLEND_PROGRAMS_ID],
    after_revision: super::PRE_SCREEN_EFFECT_MOTION_REVISION,
};

pub const LOCALIZED_INLINE_UI: PackedSourceSpec = PackedSourceSpec {
    id: super::LOCALIZED_INLINE_UI_ID,
    file: super::LOCALIZED_INLINE_UI_FILE,
    format: super::LOCALIZED_INLINE_UI_FORMAT,
    label: "Localized inline UI text",
    max_file_bytes: super::MAX_LOCALIZED_INLINE_UI_FILE_BYTES,
    sources: PackedSpans::Fixed(&localized_inline_ui::SOURCES),
    dependencies: &[FONT_BANK_ID],
    after_revision: super::PRE_LOCALIZED_INLINE_UI_REVISION,
};

pub const DIRECT_RECTANGLE_BANK: PackedSourceSpec = PackedSourceSpec {
    id: super::DIRECT_RECTANGLE_BANK_ID,
    file: super::DIRECT_RECTANGLE_BANK_FILE,
    format: super::DIRECT_RECTANGLE_BANK_FORMAT,
    label: "Direct rectangle bank",
    max_file_bytes: super::MAX_DIRECT_RECTANGLE_BANK_FILE_BYTES,
    sources: PackedSpans::Fixed(&direct_rectangle_bank::SOURCES),
    dependencies: &[DIRECT_RECTANGLE_DIRECTORY_ID, OBSERVED_TILEMAP_ID, TILEMAP_TYPE2_ID, SOIL_REMAINING_RECTANGLES_ID, FIRAGA_PALETTE_ROWS_ID, THUMB_PC_LITERALS_ID, COPIED_HALFWORD_LOOKUPS_ID],
    after_revision: super::PRE_DIRECT_RECTANGLE_BANK_REVISION,
};

pub const QUEUED_MATRIX_SOURCES: PackedSourceSpec = PackedSourceSpec {
    id: super::QUEUED_MATRIX_SOURCES_ID,
    file: super::QUEUED_MATRIX_SOURCES_FILE,
    format: super::QUEUED_MATRIX_SOURCES_FORMAT,
    label: "Queued matrix sources",
    max_file_bytes: super::MAX_QUEUED_MATRIX_SOURCES_FILE_BYTES,
    sources: PackedSpans::Fixed(&queued_matrix_sources::SOURCES),
    dependencies: &[FIRAGA_COPIED_MATRICES_ID],
    after_revision: super::PRE_QUEUED_MATRIX_SOURCES_REVISION,
};

pub const MENU_SELECTION_BANKS: PackedSourceSpec = PackedSourceSpec {
    id: super::MENU_SELECTION_BANKS_ID,
    file: super::MENU_SELECTION_BANKS_FILE,
    format: super::MENU_SELECTION_BANKS_FORMAT,
    label: "Menu selection bank",
    max_file_bytes: super::MAX_MENU_SELECTION_BANKS_FILE_BYTES,
    sources: PackedSpans::Fixed(&menu_selection_banks::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_MENU_SELECTION_BANKS_REVISION,
};

pub const FLASH_AND_DIVISION_TABLES: PackedSourceSpec = PackedSourceSpec {
    id: super::FLASH_AND_DIVISION_TABLES_ID,
    file: super::FLASH_AND_DIVISION_TABLES_FILE,
    format: super::FLASH_AND_DIVISION_TABLES_FORMAT,
    label: "Flash and division tables",
    max_file_bytes: super::MAX_FLASH_AND_DIVISION_TABLES_FILE_BYTES,
    sources: PackedSpans::Fixed(&flash_and_division_tables::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_FLASH_AND_DIVISION_TABLES_REVISION,
};

pub const INDEXED_PAIR_MEMBERSHIP_TABLES: PackedSourceSpec = PackedSourceSpec {
    id: super::INDEXED_PAIR_MEMBERSHIP_TABLES_ID,
    file: super::INDEXED_PAIR_MEMBERSHIP_TABLES_FILE,
    format: super::INDEXED_PAIR_MEMBERSHIP_TABLES_FORMAT,
    label: "Indexed pair and membership tables",
    max_file_bytes: super::MAX_INDEXED_PAIR_MEMBERSHIP_TABLES_FILE_BYTES,
    sources: PackedSpans::Fixed(&indexed_pair_membership_tables::SOURCES),
    dependencies: &[RECORDS4_ID],
    after_revision: super::PRE_INDEXED_PAIR_MEMBERSHIP_TABLES_REVISION,
};

pub const TIERED_DRAW_ROWS: PackedSourceSpec = PackedSourceSpec {
    id: super::TIERED_DRAW_ROWS_ID,
    file: super::TIERED_DRAW_ROWS_FILE,
    format: super::TIERED_DRAW_ROWS_FORMAT,
    label: "Tiered draw rows",
    max_file_bytes: super::MAX_TIERED_DRAW_ROWS_FILE_BYTES,
    sources: PackedSpans::Fixed(&tiered_draw_rows::SOURCES),
    // The builder checks each drawn value against the 16-byte item records.
    dependencies: &[super::INDEXED_RECORDS16_ID],
    after_revision: super::PRE_TIERED_DRAW_ROWS_REVISION,
};

pub const CONFIGURATION_CALLBACK_SOURCES: PackedSourceSpec = PackedSourceSpec {
    id: super::CONFIGURATION_CALLBACK_SOURCES_ID,
    file: super::CONFIGURATION_CALLBACK_SOURCES_FILE,
    format: super::CONFIGURATION_CALLBACK_SOURCES_FORMAT,
    label: "Configuration and callback sources",
    max_file_bytes: super::MAX_CONFIGURATION_CALLBACK_SOURCES_FILE_BYTES,
    sources: PackedSpans::Fixed(&configuration_callback_sources::SOURCES),
    // The first configuration slot and the following OBJ list share this owner.
    dependencies: &[OBJ_STATIC_LISTS_ID],
    after_revision: super::PRE_CONFIGURATION_CALLBACK_SOURCES_REVISION,
};

pub const AUDIO_TRACK_TAILS: PackedSourceSpec = PackedSourceSpec {
    id: super::AUDIO_TRACK_TAILS_ID,
    file: super::AUDIO_TRACK_TAILS_FILE,
    format: super::AUDIO_TRACK_TAILS_FORMAT,
    label: "M4A track tails",
    max_file_bytes: super::MAX_AUDIO_TRACK_TAILS_FILE_BYTES,
    sources: PackedSpans::Computed,
    dependencies: &[AUDIO_DIRECTORY_ID, super::AUDIO_SEQUENCES_ID],
    after_revision: super::PRE_AUDIO_TRACK_TAILS_REVISION,
};

pub const EFFECT_PARAMETER_SOURCES: PackedSourceSpec = PackedSourceSpec {
    id: super::EFFECT_PARAMETER_SOURCES_ID,
    file: super::EFFECT_PARAMETER_SOURCES_FILE,
    format: super::EFFECT_PARAMETER_SOURCES_FORMAT,
    label: "Effect parameter sources",
    max_file_bytes: super::MAX_EFFECT_PARAMETER_SOURCES_FILE_BYTES,
    sources: PackedSpans::Fixed(&effect_parameter_sources::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_EFFECT_PARAMETER_SOURCES_REVISION,
};

pub const EFFECT_GROUP_SOURCES: PackedSourceSpec = PackedSourceSpec {
    id: super::EFFECT_GROUP_SOURCES_ID,
    file: super::EFFECT_GROUP_SOURCES_FILE,
    format: super::EFFECT_GROUP_SOURCES_FORMAT,
    label: "Effect group sources",
    max_file_bytes: super::MAX_EFFECT_GROUP_SOURCES_FILE_BYTES,
    sources: PackedSpans::Fixed(&effect_group_sources::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_EFFECT_GROUP_SOURCES_REVISION,
};

pub const EFFECT_TABLE_SOURCES: PackedSourceSpec = PackedSourceSpec {
    id: super::EFFECT_TABLE_SOURCES_ID,
    file: super::EFFECT_TABLE_SOURCES_FILE,
    format: super::EFFECT_TABLE_SOURCES_FORMAT,
    label: "Effect table sources",
    max_file_bytes: super::MAX_EFFECT_TABLE_SOURCES_FILE_BYTES,
    sources: PackedSpans::Fixed(&effect_table_sources::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_EFFECT_TABLE_SOURCES_REVISION,
};

pub const LINK_STRING_SOURCES: PackedSourceSpec = PackedSourceSpec {
    id: super::LINK_STRING_SOURCES_ID,
    file: super::LINK_STRING_SOURCES_FILE,
    format: super::LINK_STRING_SOURCES_FORMAT,
    label: "Link protocol string sources",
    max_file_bytes: super::MAX_LINK_STRING_SOURCES_FILE_BYTES,
    sources: PackedSpans::Fixed(&link_string_sources::SOURCES),
    dependencies: &[],
    after_revision: super::PRE_LINK_STRING_SOURCES_REVISION,
};

pub const RESIDUAL_OBJ_SOURCES: PackedSourceSpec = PackedSourceSpec {
    id: super::RESIDUAL_OBJ_SOURCES_ID,
    file: super::RESIDUAL_OBJ_SOURCES_FILE,
    format: super::RESIDUAL_OBJ_SOURCES_FORMAT,
    label: "Residual compact OBJ sources",
    max_file_bytes: super::MAX_RESIDUAL_OBJ_SOURCES_FILE_BYTES,
    sources: PackedSpans::Fixed(&residual_obj_sources::SOURCES),
    dependencies: &[super::PHYSICAL_COMPACT_OBJ_REGION_ID],
    after_revision: super::PRE_RESIDUAL_OBJ_SOURCES_REVISION,
};

pub const SINGLE_EFFECT_GROUP_SOURCES: PackedSourceSpec = PackedSourceSpec {
    id: super::SINGLE_EFFECT_GROUP_SOURCES_ID,
    file: super::SINGLE_EFFECT_GROUP_SOURCES_FILE,
    format: super::SINGLE_EFFECT_GROUP_SOURCES_FORMAT,
    label: "Single-element effect group sources",
    max_file_bytes: super::MAX_SINGLE_EFFECT_GROUP_SOURCES_FILE_BYTES,
    sources: PackedSpans::Fixed(&single_effect_group_sources::SOURCES),
    dependencies: &[super::EFFECT_GROUP_SOURCES_ID],
    after_revision: super::PRE_SINGLE_EFFECT_GROUP_SOURCES_REVISION,
};

pub const BRANCH_TIMED_SOUND_SOURCES: PackedSourceSpec = PackedSourceSpec {
    id: super::BRANCH_TIMED_SOUND_SOURCES_ID,
    file: super::BRANCH_TIMED_SOUND_SOURCES_FILE,
    format: super::BRANCH_TIMED_SOUND_SOURCES_FORMAT,
    label: "Branch-selected timed-sound sources",
    max_file_bytes: super::MAX_BRANCH_TIMED_SOUND_SOURCES_FILE_BYTES,
    sources: PackedSpans::Fixed(&branch_timed_sound_sources::SOURCES),
    dependencies: &[super::AUDIO_DIRECTORY_ID],
    after_revision: super::PRE_BRANCH_TIMED_SOUND_SOURCES_REVISION,
};

/// All packed-source resources, in manifest order.
pub static PACKED_SOURCE_RESOURCES: [&PackedSourceSpec; 40] = [
    &TILEMAP_TYPE2,
    &TILEMAP_DIRECT,
    &COMPACT_CELL_BANK,
    &BACKGROUND_EFFECT_GRAPHICS,
    &LOCALIZED_OBJ_ANIMATION_BANKS,
    &BACKGROUND_SCREEN_BANKS,
    &PHYSICAL_AUDIO_BANKS,
    &PHYSICAL_COMPACT_OBJ_REGION,
    &SCREEN_UPDATE_TABLES,
    &COUNTED_EFFECT_TABLES,
    &GROUPED_SELECTION_TABLES,
    &FIXED_SCREEN_MAPS,
    &LOCALIZED_LAYOUT_TABLES,
    &DIRECT_RECTANGLE_DIRECTORY,
    &INDEXED_UI_TILEMAPS,
    &MAP_HEIGHT_DIGITS,
    &QUEUED_UI_MAPS,
    &PHYSICAL_UNIT_OBJ_BANK,
    &SCREEN_PALETTE_BANK,
    &INDEXED_TILE_ATTRIBUTES,
    &SCREEN_CURVE_BANK,
    &FULL_SCREEN_MAP,
    &SAVE_CRC32_TABLE,
    &SCREEN_EFFECT_MOTION,
    &LOCALIZED_INLINE_UI,
    &DIRECT_RECTANGLE_BANK,
    &QUEUED_MATRIX_SOURCES,
    &MENU_SELECTION_BANKS,
    &FLASH_AND_DIVISION_TABLES,
    &INDEXED_PAIR_MEMBERSHIP_TABLES,
    &TIERED_DRAW_ROWS,
    &CONFIGURATION_CALLBACK_SOURCES,
    &AUDIO_TRACK_TAILS,
    &EFFECT_PARAMETER_SOURCES,
    &EFFECT_GROUP_SOURCES,
    &EFFECT_TABLE_SOURCES,
    &LINK_STRING_SOURCES,
    &RESIDUAL_OBJ_SOURCES,
    &SINGLE_EFFECT_GROUP_SOURCES,
    &BRANCH_TIMED_SOUND_SOURCES,
];

/// An empty set, for callers without packed-source files.
pub static NO_PACKED_SOURCES: PackedSourceFiles = PackedSourceFiles::new();

/// Packed-source bytes keyed by resource ID, in registry order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PackedSourceFiles(Vec<(&'static PackedSourceSpec, Vec<u8>)>);

impl PackedSourceFiles {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// Insert in registry order; replaces an existing entry for the same spec.
    pub fn insert(&mut self, spec: &'static PackedSourceSpec, bytes: Vec<u8>) {
        if let Some(entry) = self.0.iter_mut().find(|(item, _)| item.id == spec.id) {
            entry.1 = bytes;
            return;
        }
        let rank = |id: &str| PACKED_SOURCE_RESOURCES.iter().position(|item| item.id == id);
        let at = self.0.iter().position(|(item, _)| rank(item.id) > rank(spec.id)).unwrap_or(self.0.len());
        self.0.insert(at, (spec, bytes));
    }

    pub fn get(&self, id: &str) -> Option<&[u8]> {
        self.0.iter().find(|(spec, _)| spec.id == id).map(|(_, bytes)| bytes.as_slice())
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Vec<u8>> {
        self.0.iter_mut().find(|(spec, _)| spec.id == id).map(|(_, bytes)| bytes)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'static PackedSourceSpec, &[u8])> + '_ {
        self.0.iter().map(|(spec, bytes)| (*spec, bytes.as_slice()))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn total_bytes(&self) -> usize {
        self.0.iter().fold(0usize, |total, (_, bytes)| total.saturating_add(bytes.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_is_unique_ordered_and_guards_match_sources() {
        let mut previous = (0, 0);
        for (index, spec) in PACKED_SOURCE_RESOURCES.iter().enumerate() {
            assert!(spec.after_revision > previous, "{} is out of revision order", spec.id);
            previous = spec.after_revision;
            assert!(PACKED_SOURCE_RESOURCES[..index].iter().all(|other| other.id != spec.id && other.file != spec.file));
            assert!(spec.max_file_bytes > 0, "{} has no input guard", spec.id);
            let PackedSpans::Fixed(sources) = spec.sources else { continue };
            let length: u64 = sources.iter().map(|(range, _)| u64::from(range.end - range.start)).sum();
            assert_eq!(length, spec.max_file_bytes, "{} guard differs from its sources", spec.id);
            assert!(sources.windows(2).all(|pair| pair[0].0.end <= pair[1].0.start), "{} spans overlap", spec.id);
        }
    }

    /// Guest reads consult registry entries in one fold; disjoint spans make
    /// that order irrelevant for every address. Computed spans are checked
    /// against a real extraction by the ROM-gated dataset tests.
    #[test]
    fn spans_of_different_resources_are_disjoint() {
        let mut spans: Vec<_> = PACKED_SOURCE_RESOURCES.iter()
            .filter_map(|spec| match spec.sources {
                PackedSpans::Fixed(sources) => Some((spec, sources)),
                PackedSpans::Computed => None,
            })
            .flat_map(|(spec, sources)| sources.iter().map(move |(range, _)| (range.start, range.end, spec.id)))
            .collect();
        spans.sort();
        for pair in spans.windows(2) {
            assert!(pair[0].1 <= pair[1].0, "{} and {} overlap at {:#x}", pair[0].2, pair[1].2, pair[1].0);
        }
    }

    #[test]
    fn files_keep_registry_order() {
        let mut files = PackedSourceFiles::new();
        files.insert(&FLASH_AND_DIVISION_TABLES, vec![3]);
        files.insert(&QUEUED_MATRIX_SOURCES, vec![1]);
        files.insert(&INDEXED_PAIR_MEMBERSHIP_TABLES, vec![4]);
        files.insert(&MENU_SELECTION_BANKS, vec![2]);
        files.insert(&QUEUED_MATRIX_SOURCES, vec![1, 1]);
        let order: Vec<_> = files.iter().map(|(spec, bytes)| (spec.id, bytes.len())).collect();
        assert_eq!(order, [
            (QUEUED_MATRIX_SOURCES.id, 2),
            (MENU_SELECTION_BANKS.id, 1),
            (FLASH_AND_DIVISION_TABLES.id, 1),
            (INDEXED_PAIR_MEMBERSHIP_TABLES.id, 1),
        ]);
        assert_eq!(files.total_bytes(), 5);
        assert_eq!(files.get(MENU_SELECTION_BANKS.id), Some(&[2][..]));
    }
}
