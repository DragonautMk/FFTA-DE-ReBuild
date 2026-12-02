//! Source-authenticated extraction, preparation and verified dataset loading.
use gba_core::rom_data::{
    metadata16::Metadata16, METADATA16_ID, METADATA16_FILE, MAX_METADATA16_FILE_BYTES,
    metadata52::Metadata52, METADATA52_ID, METADATA52_FILE, MAX_METADATA52_FILE_BYTES,
    metadata4::Metadata4, METADATA4_ID, METADATA4_FILE, MAX_METADATA4_FILE_BYTES,
    metadata2::Metadata2, METADATA2_ID, METADATA2_FILE, MAX_METADATA2_FILE_BYTES,
    default48::Template as Default48, DEFAULT48_ID, DEFAULT48_FILE, MAX_DEFAULT48_FILE_BYTES,
    constructor_alternates::Alternates as ConstructorAlternates, CONSTRUCTOR_ALTERNATES_ID, CONSTRUCTOR_ALTERNATES_FILE, MAX_CONSTRUCTOR_ALTERNATES_FILE_BYTES,
    metadata14::Metadata14, METADATA14_ID, METADATA14_FILE, MAX_METADATA14_FILE_BYTES,
    metadata12::Metadata12, METADATA12_ID, METADATA12_FILE, MAX_METADATA12_FILE_BYTES,
    global_pair_flags::GlobalPairFlags, GLOBAL_PAIR_FLAGS_ID, GLOBAL_PAIR_FLAGS_FILE, MAX_GLOBAL_PAIR_FLAGS_FILE_BYTES,
    evaluation_parameters::EvaluationParameters, EVALUATION_PARAMETERS_ID, EVALUATION_PARAMETERS_FILE, MAX_EVALUATION_PARAMETERS_FILE_BYTES,
    progression_rewards::ProgressionRewards, PROGRESSION_REWARDS_ID, PROGRESSION_REWARDS_FILE, MAX_PROGRESSION_REWARDS_FILE_BYTES,
    progression_gates::ProgressionGates, PROGRESSION_GATES_ID, PROGRESSION_GATES_FILE, MAX_PROGRESSION_GATES_FILE_BYTES,
    progression_selection_gates::ProgressionSelectionGates, PROGRESSION_SELECTION_GATES_ID, PROGRESSION_SELECTION_GATES_FILE, MAX_PROGRESSION_SELECTION_GATES_FILE_BYTES,
    aggregate_flag_keys::AggregateFlagKeys, AGGREGATE_FLAG_KEYS_ID, AGGREGATE_FLAG_KEYS_FILE, MAX_AGGREGATE_FLAG_KEYS_FILE_BYTES,
    trade_parameters::TradeParameters, TRADE_PARAMETERS_ID, TRADE_PARAMETERS_FILE, MAX_TRADE_PARAMETERS_FILE_BYTES,
    item_effect_parameters::ItemEffectParameters, ITEM_EFFECT_PARAMETERS_ID, ITEM_EFFECT_PARAMETERS_FILE, MAX_ITEM_EFFECT_PARAMETERS_FILE_BYTES,
    audio_directory::AudioDirectory, AUDIO_DIRECTORY_ID, AUDIO_DIRECTORY_FILE, MAX_AUDIO_DIRECTORY_FILE_BYTES,
    audio_tones::AudioTones, AUDIO_TONES_ID, AUDIO_TONES_FILE, MAX_AUDIO_TONES_FILE_BYTES,
    audio_sequences::AudioSequences, AUDIO_SEQUENCES_ID, AUDIO_SEQUENCES_FILE, MAX_AUDIO_SEQUENCES_FILE_BYTES,
    audio_driver::AudioDriver, AUDIO_DRIVER_ID, AUDIO_DRIVER_FILE, MAX_AUDIO_DRIVER_FILE_BYTES,
    palette_effect_dispatch::PaletteEffectDispatch, PALETTE_EFFECT_DISPATCH_ID, PALETTE_EFFECT_DISPATCH_FILE, MAX_PALETTE_EFFECT_DISPATCH_FILE_BYTES,
    palette_programs::PalettePrograms, PALETTE_PROGRAMS_ID, PALETTE_PROGRAMS_FILE, MAX_PALETTE_PROGRAMS_FILE_BYTES,
    blend_programs::BlendPrograms, BLEND_PROGRAMS_ID, BLEND_PROGRAMS_FILE, MAX_BLEND_PROGRAMS_FILE_BYTES,
    task_descriptors::TaskDescriptors, TASK_DESCRIPTORS_ID, TASK_DESCRIPTORS_FILE, MAX_TASK_DESCRIPTORS_FILE_BYTES,
    effect_event_directories::EffectEventDirectories, EFFECT_EVENT_DIRECTORIES_ID, EFFECT_EVENT_DIRECTORIES_FILE, MAX_EFFECT_EVENT_DIRECTORIES_FILE_BYTES,
    script_commands::ScriptCommands, SCRIPT_COMMANDS_ID, SCRIPT_COMMANDS_FILE, MAX_SCRIPT_COMMANDS_FILE_BYTES,
    script_archive::ScriptArchive, SCRIPT_ARCHIVE_ID, SCRIPT_ARCHIVE_FILE, MAX_SCRIPT_ARCHIVE_FILE_BYTES,
    script_text::ScriptText, SCRIPT_TEXT_ID, SCRIPT_TEXT_FILE, MAX_SCRIPT_TEXT_FILE_BYTES,
    script_coordinates::ScriptCoordinates, SCRIPT_COORDINATES_ID, SCRIPT_COORDINATES_FILE, MAX_SCRIPT_COORDINATES_FILE_BYTES,
    ui_choice_lists::UiChoiceLists, UI_CHOICE_LISTS_ID, UI_CHOICE_LISTS_FILE, MAX_UI_CHOICE_LISTS_FILE_BYTES,
    unit_obj_initial_pose::UnitObjInitialPose, UNIT_OBJ_INITIAL_POSE_ID, UNIT_OBJ_INITIAL_POSE_FILE, MAX_UNIT_OBJ_INITIAL_POSE_FILE_BYTES,
    color_mode_palettes::ColorModePalettes, COLOR_MODE_PALETTES_ID, COLOR_MODE_PALETTES_FILE, MAX_COLOR_MODE_PALETTES_FILE_BYTES,
    unit_obj_equipment::UnitObjEquipment, UNIT_OBJ_EQUIPMENT_ID, UNIT_OBJ_EQUIPMENT_FILE, MAX_UNIT_OBJ_EQUIPMENT_FILE_BYTES,
    unit_obj_normal_battle::UnitObjNormalBattle, UNIT_OBJ_NORMAL_BATTLE_ID, UNIT_OBJ_NORMAL_BATTLE_FILE, MAX_UNIT_OBJ_NORMAL_BATTLE_FILE_BYTES,
    unit_obj_alternate_battle::UnitObjAlternateBattle, UNIT_OBJ_ALTERNATE_BATTLE_ID, UNIT_OBJ_ALTERNATE_BATTLE_FILE, MAX_UNIT_OBJ_ALTERNATE_BATTLE_FILE_BYTES,
    unit_obj_script_special_normal::UnitObjScriptSpecialNormal, UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_ID, UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_FILE, MAX_UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_FILE_BYTES,
    unit_obj_script_special_alternate::UnitObjScriptSpecialAlternate, UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_ID, UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_FILE, MAX_UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_FILE_BYTES,
    unit_obj_script_override::UnitObjScriptOverride, UNIT_OBJ_SCRIPT_OVERRIDE_ID, UNIT_OBJ_SCRIPT_OVERRIDE_FILE, MAX_UNIT_OBJ_SCRIPT_OVERRIDE_FILE_BYTES,
    unit_obj_script_registry_special::UnitObjScriptRegistrySpecial, UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_ID, UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_FILE, MAX_UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_FILE_BYTES,
    unit_obj_script_registry_generic::UnitObjScriptRegistryGeneric, UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_ID, UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_FILE, MAX_UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_FILE_BYTES,
    unit_obj_property_words::UnitObjPropertyWords, UNIT_OBJ_PROPERTY_WORDS_ID, UNIT_OBJ_PROPERTY_WORDS_FILE, MAX_UNIT_OBJ_PROPERTY_WORDS_FILE_BYTES,
    unit_obj_byte_property_words::UnitObjBytePropertyWords, UNIT_OBJ_BYTE_PROPERTY_WORDS_ID, UNIT_OBJ_BYTE_PROPERTY_WORDS_FILE, MAX_UNIT_OBJ_BYTE_PROPERTY_WORDS_FILE_BYTES,
    unit_obj_ffff_reader_fields::UnitObjFfffReaderFields, UNIT_OBJ_FFFF_READER_FIELDS_ID, UNIT_OBJ_FFFF_READER_FIELDS_FILE, MAX_UNIT_OBJ_FFFF_READER_FIELDS_FILE_BYTES,
    slot_job_lookup::SlotJobLookup, SLOT_JOB_LOOKUP_ID, SLOT_JOB_LOOKUP_FILE, MAX_SLOT_JOB_LOOKUP_FILE_BYTES,
    observed_task_parameters::ObservedTaskParameters, OBSERVED_TASK_PARAMETERS_ID, OBSERVED_TASK_PARAMETERS_FILE, MAX_OBSERVED_TASK_PARAMETERS_FILE_BYTES,
    obj_lists::constructor_animation::Animation as ConstructorObjAnimation, CONSTRUCTOR_OBJ_ANIMATION_ID, CONSTRUCTOR_OBJ_ANIMATION_FILE, MAX_CONSTRUCTOR_OBJ_ANIMATION_FILE_BYTES,
    task_cycle_deltas::TaskCycleDeltas, TASK_CYCLE_DELTAS_ID, TASK_CYCLE_DELTAS_FILE, MAX_TASK_CYCLE_DELTAS_FILE_BYTES,
    ui_raw_transfers::RawTransfers, UI_RAW_TRANSFERS_ID, UI_RAW_TRANSFERS_FILE, MAX_UI_RAW_TRANSFERS_FILE_BYTES,
    ui_raw_transfers::dynamic_fragments::Fragments as DynamicRawFragments, DYNAMIC_RAW_FRAGMENTS_ID, DYNAMIC_RAW_FRAGMENTS_FILE, MAX_DYNAMIC_RAW_FRAGMENTS_FILE_BYTES,
    conditional_four_byte_lookup::Lookup as ConditionalFourByteLookup, CONDITIONAL_FOUR_BYTE_LOOKUP_ID, CONDITIONAL_FOUR_BYTE_LOOKUP_FILE, MAX_CONDITIONAL_FOUR_BYTE_LOOKUP_FILE_BYTES,
    conditional_packed_lookup::Lookup as ConditionalPackedLookup, CONDITIONAL_PACKED_LOOKUP_ID, CONDITIONAL_PACKED_LOOKUP_FILE, MAX_CONDITIONAL_PACKED_LOOKUP_FILE_BYTES,
    conditional_descriptor_banks::DescriptorBanks as ConditionalDescriptorBanks, CONDITIONAL_DESCRIPTOR_BANKS_ID, CONDITIONAL_DESCRIPTOR_BANKS_FILE, MAX_CONDITIONAL_DESCRIPTOR_BANKS_FILE_BYTES,
    conditional_descriptor_bank_zero::BankZero as ConditionalDescriptorBankZero, CONDITIONAL_DESCRIPTOR_BANK_ZERO_ID, CONDITIONAL_DESCRIPTOR_BANK_ZERO_FILE, MAX_CONDITIONAL_DESCRIPTOR_BANK_ZERO_FILE_BYTES,
    conditional_property_masks::Masks as ConditionalPropertyMasks, CONDITIONAL_PROPERTY_MASKS_ID, CONDITIONAL_PROPERTY_MASKS_FILE, MAX_CONDITIONAL_PROPERTY_MASKS_FILE_BYTES,
    compact_obj_animations::CompactAnimations as CompactObjAnimations, COMPACT_OBJ_ANIMATIONS_ID, COMPACT_OBJ_ANIMATIONS_FILE, MAX_COMPACT_OBJ_ANIMATIONS_FILE_BYTES,
    compact_obj_animations_secondary::CompactAnimationsSecondary as SecondaryCompactObjAnimations, SECONDARY_COMPACT_OBJ_ANIMATIONS_ID, SECONDARY_COMPACT_OBJ_ANIMATIONS_FILE, MAX_SECONDARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES,
    compact_obj_animations_tertiary::CompactAnimationsTertiary as TertiaryCompactObjAnimations, TERTIARY_COMPACT_OBJ_ANIMATIONS_ID, TERTIARY_COMPACT_OBJ_ANIMATIONS_FILE, MAX_TERTIARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES,
    compact_obj_animations_quaternary::CompactAnimationsQuaternary as QuaternaryCompactObjAnimations, QUATERNARY_COMPACT_OBJ_ANIMATIONS_ID, QUATERNARY_COMPACT_OBJ_ANIMATIONS_FILE, MAX_QUATERNARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES,
    compact_obj_animations_quinary::CompactAnimationsQuinary as QuinaryCompactObjAnimations, QUINARY_COMPACT_OBJ_ANIMATIONS_ID, QUINARY_COMPACT_OBJ_ANIMATIONS_FILE, MAX_QUINARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES,
    compact_obj_animations_senary::CompactAnimationsSenary as SenaryCompactObjAnimations, SENARY_COMPACT_OBJ_ANIMATIONS_ID, SENARY_COMPACT_OBJ_ANIMATIONS_FILE, MAX_SENARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES,
    compact_obj_animations_septenary::CompactAnimationsSeptenary as SeptenaryCompactObjAnimations, SEPTENARY_COMPACT_OBJ_ANIMATIONS_ID, SEPTENARY_COMPACT_OBJ_ANIMATIONS_FILE, MAX_SEPTENARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES,
    compact_obj_animations_octonary::CompactAnimationsOctonary as OctonaryCompactObjAnimations, OCTONARY_COMPACT_OBJ_ANIMATIONS_ID, OCTONARY_COMPACT_OBJ_ANIMATIONS_FILE, MAX_OCTONARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES,
    ui_context_templates::UiContextTemplates, UI_CONTEXT_TEMPLATES_ID, UI_CONTEXT_TEMPLATES_FILE, MAX_UI_CONTEXT_TEMPLATES_FILE_BYTES,
    compact_obj_catalog::CompactObjCatalog, COMPACT_OBJ_CATALOG_ID, COMPACT_OBJ_CATALOG_FILE, MAX_COMPACT_OBJ_CATALOG_FILE_BYTES,
    layered_obj_animations::LayeredObjAnimations, LAYERED_OBJ_ANIMATIONS_ID, LAYERED_OBJ_ANIMATIONS_FILE, MAX_LAYERED_OBJ_ANIMATIONS_FILE_BYTES,
    audio_extended_dispatch::AudioExtendedDispatch, AUDIO_EXTENDED_DISPATCH_ID, AUDIO_EXTENDED_DISPATCH_FILE, MAX_AUDIO_EXTENDED_DISPATCH_FILE_BYTES,
    conditional_item_parameters::ConditionalItemParameters, CONDITIONAL_ITEM_PARAMETERS_ID, CONDITIONAL_ITEM_PARAMETERS_FILE, MAX_CONDITIONAL_ITEM_PARAMETERS_FILE_BYTES,
    range_lookup::RangeLookup, RANGE_LOOKUP_ID, RANGE_LOOKUP_FILE, MAX_RANGE_LOOKUP_FILE_BYTES,
    tilemap_geometry::TilemapGeometry, TILEMAP_GEOMETRY_ID, TILEMAP_GEOMETRY_FILE, MAX_TILEMAP_GEOMETRY_FILE_BYTES,
    script39_registry_poses::Script39RegistryPoses, SCRIPT39_REGISTRY_POSES_ID, SCRIPT39_REGISTRY_POSES_FILE, MAX_SCRIPT39_REGISTRY_POSES_FILE_BYTES,
    script39_special_poses::Script39SpecialPoses, SCRIPT39_SPECIAL_POSES_ID, SCRIPT39_SPECIAL_POSES_FILE, MAX_SCRIPT39_SPECIAL_POSES_FILE_BYTES,
    direct_indexed_graphics::DirectIndexedGraphics, DIRECT_INDEXED_GRAPHICS_ID, DIRECT_INDEXED_GRAPHICS_FILE, MAX_DIRECT_INDEXED_GRAPHICS_FILE_BYTES,
    direct_indexed_dictionary::DirectIndexedDictionary, DIRECT_INDEXED_DICTIONARY_ID, DIRECT_INDEXED_DICTIONARY_FILE, MAX_DIRECT_INDEXED_DICTIONARY_FILE_BYTES,
    context_callback_descriptor::ContextCallbackDescriptor, CONTEXT_CALLBACK_DESCRIPTOR_ID, CONTEXT_CALLBACK_DESCRIPTOR_FILE, MAX_CONTEXT_CALLBACK_DESCRIPTOR_FILE_BYTES,
    conditional_language_pair::ConditionalLanguagePair, CONDITIONAL_LANGUAGE_PAIR_ID, CONDITIONAL_LANGUAGE_PAIR_FILE, MAX_CONDITIONAL_LANGUAGE_PAIR_FILE_BYTES,
    text_reader_registry::TextReaderRegistry, TEXT_READER_REGISTRY_ID, TEXT_READER_REGISTRY_FILE, MAX_TEXT_READER_REGISTRY_FILE_BYTES,
    conditional_substitution_words::ConditionalSubstitutionWords, CONDITIONAL_SUBSTITUTION_WORDS_ID, CONDITIONAL_SUBSTITUTION_WORDS_FILE, MAX_CONDITIONAL_SUBSTITUTION_WORDS_FILE_BYTES,
    display_control_tables::DisplayControlTables, DISPLAY_CONTROL_TABLES_ID, DISPLAY_CONTROL_TABLES_FILE, MAX_DISPLAY_CONTROL_TABLES_FILE_BYTES,
    compact_primary_alias::CompactPrimaryAlias, COMPACT_PRIMARY_ALIAS_ID, COMPACT_PRIMARY_ALIAS_FILE, MAX_COMPACT_PRIMARY_ALIAS_FILE_BYTES,
    observed_lz::ObservedLzBlock, OBSERVED_LZ_ID, OBSERVED_LZ_FILE, MAX_OBSERVED_LZ_FILE_BYTES,
    constructor_template64::ConstructorTemplate64, CONSTRUCTOR_TEMPLATE64_ID, CONSTRUCTOR_TEMPLATE64_FILE, MAX_CONSTRUCTOR_TEMPLATE64_FILE_BYTES,
    observed_tilemap::ObservedTilemap, OBSERVED_TILEMAP_ID, OBSERVED_TILEMAP_FILE, MAX_OBSERVED_TILEMAP_FILE_BYTES,
    observed_tilemap_descriptor::ObservedTilemapDescriptor, OBSERVED_TILEMAP_DESCRIPTOR_ID, OBSERVED_TILEMAP_DESCRIPTOR_FILE, MAX_OBSERVED_TILEMAP_DESCRIPTOR_FILE_BYTES,
    observed_tilemap_row::ObservedTilemapRow, OBSERVED_TILEMAP_ROW_ID, OBSERVED_TILEMAP_ROW_FILE, MAX_OBSERVED_TILEMAP_ROW_FILE_BYTES,
    dma_register_directories::DmaRegisterDirectories, DMA_REGISTER_DIRECTORIES_ID, DMA_REGISTER_DIRECTORIES_FILE, MAX_DMA_REGISTER_DIRECTORIES_FILE_BYTES,
    iwram_memory_helpers::IwramMemoryHelpers, IWRAM_MEMORY_HELPERS_ID, IWRAM_MEMORY_HELPERS_FILE, MAX_IWRAM_MEMORY_HELPERS_FILE_BYTES,
    adjacent_offset_tables::AdjacentOffsetTables, ADJACENT_OFFSET_TABLES_ID, ADJACENT_OFFSET_TABLES_FILE, MAX_ADJACENT_OFFSET_TABLES_FILE_BYTES,
    indexed_records16::IndexedRecords16, INDEXED_RECORDS16_ID, INDEXED_RECORDS16_FILE, MAX_INDEXED_RECORDS16_FILE_BYTES,
    indexed_words_3959::IndexedWords3959, INDEXED_WORDS_3959_ID, INDEXED_WORDS_3959_FILE, MAX_INDEXED_WORDS_3959_FILE_BYTES,
    thumb_switch_tables::ThumbSwitchTables, THUMB_SWITCH_TABLES_ID, THUMB_SWITCH_TABLES_FILE, MAX_THUMB_SWITCH_TABLES_FILE_BYTES,
    thumb_pc_literals::ThumbPcLiterals, THUMB_PC_LITERALS_ID, THUMB_PC_LITERALS_FILE, MAX_THUMB_PC_LITERALS_FILE_BYTES,
    copied_halfword_lookups::CopiedHalfwordLookups, COPIED_HALFWORD_LOOKUPS_ID, COPIED_HALFWORD_LOOKUPS_FILE, MAX_COPIED_HALFWORD_LOOKUPS_FILE_BYTES,
    indexed_halfwords_39a5::IndexedHalfwords39a5, INDEXED_HALFWORDS_39A5_ID, INDEXED_HALFWORDS_39A5_FILE, MAX_INDEXED_HALFWORDS_39A5_FILE_BYTES,
    script_byte_lookup_3ad::ScriptByteLookup3ad, SCRIPT_BYTE_LOOKUP_3AD_ID, SCRIPT_BYTE_LOOKUP_3AD_FILE, MAX_SCRIPT_BYTE_LOOKUP_3AD_FILE_BYTES,
    soil_scene_records::SoilSceneRecords, SOIL_SCENE_RECORDS_ID, SOIL_SCENE_RECORDS_FILE, MAX_SOIL_SCENE_RECORDS_FILE_BYTES,
    soil_indirect_records::SoilIndirectRecords, SOIL_INDIRECT_RECORDS_ID, SOIL_INDIRECT_RECORDS_FILE, MAX_SOIL_INDIRECT_RECORDS_FILE_BYTES,
    soil_indexed_bytes::SoilIndexedBytes, SOIL_INDEXED_BYTES_ID, SOIL_INDEXED_BYTES_FILE, MAX_SOIL_INDEXED_BYTES_FILE_BYTES,
    soil_compact_record::SoilCompactRecord, SOIL_COMPACT_RECORD_ID, SOIL_COMPACT_RECORD_FILE, MAX_SOIL_COMPACT_RECORD_FILE_BYTES,
    soil_scoped_values::SoilScopedValues, SOIL_SCOPED_VALUES_ID, SOIL_SCOPED_VALUES_FILE, MAX_SOIL_SCOPED_VALUES_FILE_BYTES,
    soil_remaining_rectangles::SoilRemainingRectangles, SOIL_REMAINING_RECTANGLES_ID, SOIL_REMAINING_RECTANGLES_FILE, MAX_SOIL_REMAINING_RECTANGLES_FILE_BYTES,
    firaga_copied_matrices::FiragaCopiedMatrices, FIRAGA_COPIED_MATRICES_ID, FIRAGA_COPIED_MATRICES_FILE, MAX_FIRAGA_COPIED_MATRICES_FILE_BYTES,
    firaga_compact_cells::FiragaCompactCells, FIRAGA_COMPACT_CELLS_ID, FIRAGA_COMPACT_CELLS_FILE, MAX_FIRAGA_COMPACT_CELLS_FILE_BYTES,
    firaga_indexed_obj_bank::FiragaIndexedObjBank, FIRAGA_INDEXED_OBJ_BANK_ID, FIRAGA_INDEXED_OBJ_BANK_FILE, MAX_FIRAGA_INDEXED_OBJ_BANK_FILE_BYTES,
    firaga_compact_obj_bank::FiragaCompactObjBank, FIRAGA_COMPACT_OBJ_BANK_ID, FIRAGA_COMPACT_OBJ_BANK_FILE, MAX_FIRAGA_COMPACT_OBJ_BANK_FILE_BYTES,
    firaga_adjacent_compact_obj_bank::FiragaAdjacentCompactObjBank, FIRAGA_ADJACENT_COMPACT_OBJ_BANK_ID, FIRAGA_ADJACENT_COMPACT_OBJ_BANK_FILE, MAX_FIRAGA_ADJACENT_COMPACT_OBJ_BANK_FILE_BYTES,
    firaga_6c12c8_obj_bank::Firaga6c12c8ObjBank, FIRAGA_6C12C8_OBJ_BANK_ID, FIRAGA_6C12C8_OBJ_BANK_FILE, MAX_FIRAGA_6C12C8_OBJ_BANK_FILE_BYTES,
    firaga_transfer_program::FiragaTransferProgram, FIRAGA_TRANSFER_PROGRAM_ID, FIRAGA_TRANSFER_PROGRAM_FILE, MAX_FIRAGA_TRANSFER_PROGRAM_FILE_BYTES,
    firaga_palette_rows::FiragaPaletteRows, FIRAGA_PALETTE_ROWS_ID, FIRAGA_PALETTE_ROWS_FILE, MAX_FIRAGA_PALETTE_ROWS_FILE_BYTES,
    firaga_stack_initialization::FiragaStackInitialization, FIRAGA_STACK_INITIALIZATION_ID, FIRAGA_STACK_INITIALIZATION_FILE, MAX_FIRAGA_STACK_INITIALIZATION_FILE_BYTES,
    firaga_queued_transfer::FiragaQueuedTransfer, FIRAGA_QUEUED_TRANSFER_ID, FIRAGA_QUEUED_TRANSFER_FILE, MAX_FIRAGA_QUEUED_TRANSFER_FILE_BYTES,
    white_flowers_signed_bytes::WhiteFlowersSignedBytes, WHITE_FLOWERS_SIGNED_BYTES_ID, WHITE_FLOWERS_SIGNED_BYTES_FILE, MAX_WHITE_FLOWERS_SIGNED_BYTES_FILE_BYTES,
    white_flowers_isolated_values::WhiteFlowersIsolatedValues, WHITE_FLOWERS_ISOLATED_VALUES_ID, WHITE_FLOWERS_ISOLATED_VALUES_FILE, MAX_WHITE_FLOWERS_ISOLATED_VALUES_FILE_BYTES,
    tilemap_transfer_directory::TilemapTransferDirectory, TILEMAP_TRANSFER_DIRECTORY_ID,
    TILEMAP_TRANSFER_DIRECTORY_FILE, MAX_TILEMAP_TRANSFER_DIRECTORY_FILE_BYTES,
    tilemap_stream_bank::IndexedTilemapControls, INDEXED_TILEMAP_CONTROLS_ID,
    INDEXED_TILEMAP_CONTROLS_FILE, MAX_INDEXED_TILEMAP_CONTROLS_FILE_BYTES,
    TILEMAP_STREAM_BANK_ID, TILEMAP_STREAM_BANK_FILE, MAX_TILEMAP_STREAM_BANK_FILE_BYTES,
    TILEMAP_TRANSFER_LZ77_ID, TILEMAP_TRANSFER_LZ77_FILE, MAX_TILEMAP_TRANSFER_LZ77_FILE_BYTES,
    TILEMAP_TYPE3_ID, TILEMAP_TYPE3_FILE, MAX_TILEMAP_TYPE3_FILE_BYTES,
    TILEMAP_TYPE2_ID, TILEMAP_TYPE2_FILE, MAX_TILEMAP_TYPE2_FILE_BYTES,
    TILEMAP_DIRECT_ID, TILEMAP_DIRECT_FILE, MAX_TILEMAP_DIRECT_FILE_BYTES,
    COMPACT_CELL_BANK_ID, COMPACT_CELL_BANK_FILE, MAX_COMPACT_CELL_BANK_FILE_BYTES,
    BACKGROUND_EFFECT_GRAPHICS_FILE, BACKGROUND_EFFECT_GRAPHICS_ID, MAX_BACKGROUND_EFFECT_GRAPHICS_FILE_BYTES,
    LOCALIZED_OBJ_ANIMATION_BANKS_FILE, LOCALIZED_OBJ_ANIMATION_BANKS_ID,
    MAX_LOCALIZED_OBJ_ANIMATION_BANKS_FILE_BYTES,
    BACKGROUND_SCREEN_BANKS_FILE, BACKGROUND_SCREEN_BANKS_ID, MAX_BACKGROUND_SCREEN_BANKS_FILE_BYTES,
    PHYSICAL_AUDIO_BANKS_FILE, PHYSICAL_AUDIO_BANKS_ID, MAX_PHYSICAL_AUDIO_BANKS_FILE_BYTES,
    PHYSICAL_COMPACT_OBJ_REGION_FILE, PHYSICAL_COMPACT_OBJ_REGION_ID,
    MAX_PHYSICAL_COMPACT_OBJ_REGION_FILE_BYTES,
    SCREEN_UPDATE_TABLES_FILE, SCREEN_UPDATE_TABLES_ID, MAX_SCREEN_UPDATE_TABLES_FILE_BYTES,
    COUNTED_EFFECT_TABLES_FILE, COUNTED_EFFECT_TABLES_ID, MAX_COUNTED_EFFECT_TABLES_FILE_BYTES,
    GROUPED_SELECTION_TABLES_FILE, GROUPED_SELECTION_TABLES_ID, MAX_GROUPED_SELECTION_TABLES_FILE_BYTES,
    FIXED_SCREEN_MAPS_FILE, FIXED_SCREEN_MAPS_ID, MAX_FIXED_SCREEN_MAPS_FILE_BYTES,
    LOCALIZED_LAYOUT_TABLES_FILE, LOCALIZED_LAYOUT_TABLES_ID, MAX_LOCALIZED_LAYOUT_TABLES_FILE_BYTES,
    DIRECT_RECTANGLE_DIRECTORY_FILE, DIRECT_RECTANGLE_DIRECTORY_ID, MAX_DIRECT_RECTANGLE_DIRECTORY_FILE_BYTES,
    INDEXED_UI_TILEMAPS_FILE, INDEXED_UI_TILEMAPS_ID, MAX_INDEXED_UI_TILEMAPS_FILE_BYTES,
    MAP_HEIGHT_DIGITS_FILE, MAP_HEIGHT_DIGITS_ID, MAX_MAP_HEIGHT_DIGITS_FILE_BYTES,
    QUEUED_UI_MAPS_FILE, QUEUED_UI_MAPS_ID, MAX_QUEUED_UI_MAPS_FILE_BYTES,
    PHYSICAL_UNIT_OBJ_BANK_FILE, PHYSICAL_UNIT_OBJ_BANK_ID, MAX_PHYSICAL_UNIT_OBJ_BANK_FILE_BYTES,
    SCREEN_PALETTE_BANK_FILE, SCREEN_PALETTE_BANK_ID, MAX_SCREEN_PALETTE_BANK_FILE_BYTES,
    INDEXED_TILE_ATTRIBUTES_FILE, INDEXED_TILE_ATTRIBUTES_ID, MAX_INDEXED_TILE_ATTRIBUTES_FILE_BYTES,
    SCREEN_CURVE_BANK_FILE, SCREEN_CURVE_BANK_ID, MAX_SCREEN_CURVE_BANK_FILE_BYTES,
    FULL_SCREEN_MAP_FILE, FULL_SCREEN_MAP_ID, MAX_FULL_SCREEN_MAP_FILE_BYTES,
    SAVE_CRC32_TABLE_FILE, SAVE_CRC32_TABLE_ID, MAX_SAVE_CRC32_TABLE_FILE_BYTES,
    SCREEN_EFFECT_MOTION_FILE, SCREEN_EFFECT_MOTION_ID, MAX_SCREEN_EFFECT_MOTION_FILE_BYTES,
    LOCALIZED_INLINE_UI_FILE, LOCALIZED_INLINE_UI_ID, MAX_LOCALIZED_INLINE_UI_FILE_BYTES,
    DIRECT_RECTANGLE_BANK_FILE, DIRECT_RECTANGLE_BANK_ID, MAX_DIRECT_RECTANGLE_BANK_FILE_BYTES,
    QUEUED_MATRIX_SOURCES_FILE, QUEUED_MATRIX_SOURCES_ID, MAX_QUEUED_MATRIX_SOURCES_FILE_BYTES,
    MENU_SELECTION_BANKS_FILE, MENU_SELECTION_BANKS_ID, MAX_MENU_SELECTION_BANKS_FILE_BYTES,
    FLASH_AND_DIVISION_TABLES_FILE, FLASH_AND_DIVISION_TABLES_ID, MAX_FLASH_AND_DIVISION_TABLES_FILE_BYTES,
    INDEXED_PAIR_MEMBERSHIP_TABLES_FILE, INDEXED_PAIR_MEMBERSHIP_TABLES_ID, MAX_INDEXED_PAIR_MEMBERSHIP_TABLES_FILE_BYTES,
    indexed_graphics::IndexedGraphics, INDEXED_GRAPHICS_ID, INDEXED_GRAPHICS_FILE, MAX_INDEXED_GRAPHICS_FILE_BYTES,
    world_records38::WorldRecords38, WORLD_RECORDS38_ID, WORLD_RECORDS38_FILE, MAX_WORLD_RECORDS38_FILE_BYTES,
    parameter_records27::ParameterRecords27, PARAMETER_RECORDS27_ID, PARAMETER_RECORDS27_FILE, MAX_PARAMETER_RECORDS27_FILE_BYTES,
    event_records12::EventRecords12, EVENT_RECORDS12_ID, EVENT_RECORDS12_FILE, MAX_EVENT_RECORDS12_FILE_BYTES,
    selection_byte_tables::ByteTables, SELECTION_BYTE_TABLES_ID, SELECTION_BYTE_TABLES_FILE, MAX_SELECTION_BYTE_TABLES_FILE_BYTES,
    mission_records70::Records70, MISSION_RECORDS70_ID, MISSION_RECORDS70_FILE, MAX_MISSION_RECORDS70_FILE_BYTES,
    conditional_records8::Records8, CONDITIONAL_RECORDS8_ID, CONDITIONAL_RECORDS8_FILE, MAX_CONDITIONAL_RECORDS8_FILE_BYTES,
    records4::Records4, RECORDS4_ID, RECORDS4_FILE, MAX_RECORDS4_FILE_BYTES,
    metadata28::Metadata28, METADATA28_ID, METADATA28_FILE, MAX_METADATA28_FILE_BYTES,
    encounter_coordinates::EncounterCoordinates, ENCOUNTER_COORDINATES_ID, ENCOUNTER_COORDINATES_FILE, MAX_ENCOUNTER_COORDINATES_FILE_BYTES,
    encounter_unit_templates::EncounterUnitTemplates, ENCOUNTER_UNIT_TEMPLATES_ID, ENCOUNTER_UNIT_TEMPLATES_FILE, MAX_ENCOUNTER_UNIT_TEMPLATES_FILE_BYTES,
    encounter_headers::EncounterHeaders, ENCOUNTER_HEADERS_ID, ENCOUNTER_HEADERS_FILE, MAX_ENCOUNTER_HEADERS_FILE_BYTES,
    world_roads::WorldRoads, WORLD_ROADS_ID, WORLD_ROADS_FILE, MAX_WORLD_ROADS_FILE_BYTES,
    world_nodes::WorldNodes, WORLD_NODES_ID, WORLD_NODES_FILE, MAX_WORLD_NODES_FILE_BYTES,
    word_task_obj_animations::WordTaskObjAnimations, WORD_TASK_OBJ_ANIMATIONS_ID, WORD_TASK_OBJ_ANIMATIONS_FILE, MAX_WORD_TASK_OBJ_ANIMATIONS_FILE_BYTES,
    map_raster_palettes::MapRasterPalettes, MAP_RASTER_PALETTES_ID, MAP_RASTER_PALETTES_FILE, MAX_MAP_RASTER_PALETTES_FILE_BYTES,
    auxiliary_scripts::AuxiliaryCommands, AUXILIARY_COMMANDS_ID, AUXILIARY_COMMANDS_FILE, MAX_AUXILIARY_COMMANDS_FILE_BYTES,
    auxiliary_scripts::AuxiliaryArchive, AUXILIARY_ARCHIVE_ID, AUXILIARY_ARCHIVE_FILE, MAX_AUXILIARY_ARCHIVE_FILE_BYTES,
    item_links::Links as ItemLinks, ITEM_LINKS_ID, ITEM_LINKS_FILE, MAX_ITEM_LINKS_FILE_BYTES,
    items::Items, ITEM_RECORDS_ID, ITEM_RECORDS_FILE, MAX_ITEM_RECORDS_FILE_BYTES,
    ui_graphics::Graphics as UiGraphics, UI_CUSTOM_GRAPHICS_ID, UI_CUSTOM_GRAPHICS_FILE, MAX_UI_CUSTOM_GRAPHICS_FILE_BYTES,
    ui_palettes::Palettes as UiPalettes, UI_RAW_PALETTES_ID, UI_RAW_PALETTES_FILE, MAX_UI_RAW_PALETTES_FILE_BYTES,
    obj_graphics::Graphics as ObjGraphics, OBJ_CUSTOM_GRAPHICS_ID, OBJ_CUSTOM_GRAPHICS_FILE, MAX_OBJ_CUSTOM_GRAPHICS_FILE_BYTES,
    obj_animations::Banks as ObjAnimationBanks, OBJ_ANIMATION_BANKS_ID, OBJ_ANIMATION_BANKS_FILE, MAX_OBJ_ANIMATION_BANKS_FILE_BYTES,
    obj_lists::Lists as ObjLists, OBJ_STATIC_LISTS_ID, OBJ_STATIC_LISTS_FILE, MAX_OBJ_STATIC_LISTS_FILE_BYTES,
    fonts::FontBank, FONT_BANK_ID, FONT_BANK_FILE, MAX_FONT_BANK_FILE_BYTES,
    name_keyboard::Keyboard, NAME_KEYBOARD_ID, NAME_KEYBOARD_FILE, MAX_NAME_KEYBOARD_FILE_BYTES,
    bg_descriptors::Descriptors, bg_palettes::Palettes, BaseFiles, Extraction, Manifest,
    ObjDimensions, BG_BASE_PALETTES_FILE, BG_BASE_PALETTES_ID, BG_DESCRIPTORS_FILE,
    BG_DESCRIPTORS_ID, MANIFEST_FILE, MAX_BG_BASE_PALETTES_FILE_BYTES,
    MAX_BG_DESCRIPTORS_FILE_BYTES, MAX_DATASET_BYTES, MAX_FILE_BYTES, MAX_MANIFEST_FILE_BYTES,
    OBJ_DIMENSIONS_FILE,
    bg_alternate_palettes::Palettes as AlternatePalettes,
    BG_ALTERNATE_PALETTES_FILE, BG_ALTERNATE_PALETTES_ID,
    MAX_BG_ALTERNATE_PALETTES_FILE_BYTES,
    bg_packet_data::Programs as PacketPrograms,
    BG_PACKET_PROGRAMS_ID, BG_PACKET_PROGRAMS_FILE, MAX_BG_PACKET_PROGRAMS_FILE_BYTES,
    bg_graphics::Graphics, BG_MAIN_GRAPHICS_ID, BG_MAIN_GRAPHICS_FILE,
    MAX_BG_MAIN_GRAPHICS_FILE_BYTES,
    bg_transfers::Transfers, BG_TRANSFER_PROGRAMS_ID, BG_TRANSFER_PROGRAMS_FILE,
    MAX_BG_TRANSFER_PROGRAMS_FILE_BYTES,
    text_short::ShortTexts, SHORT_TEXTS_ID, SHORT_TEXTS_FILE, MAX_SHORT_TEXTS_FILE_BYTES,
    text_catalogs::TextCatalogs, TEXT_CATALOGS_ID, TEXT_CATALOGS_FILE, MAX_TEXT_CATALOGS_FILE_BYTES,
};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[cfg(test)]
mod alternate_palette_tests;
#[cfg(test)]
mod alternate_palette_data_tests;
#[cfg(test)]
mod alternate_palette_runtime_tests;
#[cfg(test)]
mod bg_descriptor_tests;
#[cfg(test)]
mod bg_graphics_tests;
#[cfg(test)]
mod bg_graphics_managed_tests;
#[cfg(test)]
mod bg_graphics_runtime_tests;
#[cfg(test)]
mod bg_transfer_tests;
#[cfg(test)]
mod bg_transfer_managed_tests;
#[cfg(test)]
mod bg_transfer_runtime_tests;
#[cfg(test)]
mod text_short_tests;
#[cfg(test)]
mod text_short_managed_tests;
#[cfg(test)]
mod text_short_runtime_tests;
#[cfg(test)]
mod text_catalog_tests;
#[cfg(test)]
mod text_catalog_managed_tests;
#[cfg(test)]
mod text_catalog_runtime_tests;
#[cfg(test)]
mod font_keyboard_tests;
#[cfg(test)]
mod obj_list_tests;
#[cfg(test)]
mod obj_list_runtime_tests;
#[cfg(test)]
mod obj_branch_list_tests;
#[cfg(test)]
mod obj_branch_native_tests;
#[cfg(test)]
mod obj_context_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod obj_context_ordinary_native_draw_tests;
#[cfg(test)]
mod base_save_identity_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod context_obj_selector_tests;
#[cfg(test)]
mod battle_obj_list_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod battle_directory_list_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod battle_phase_threshold_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod context_language_position_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod context_activation_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod context_target_coordinate_tests;
#[cfg(test)]
mod context_additional_geometry_tests;
#[cfg(test)]
mod obj_context_native_tests;
#[cfg(test)]
mod fixed_obj_transfer_tests;
#[cfg(test)]
mod fixed_obj_transfer_native_tests;
#[cfg(test)]
mod context_transfer_tests;
#[cfg(test)]
mod context_coordinate_tests;
#[cfg(test)]
mod context_timeline_tests;
#[cfg(test)]
mod context_event_tests;
#[cfg(test)]
mod context_transfer_native_tests;
#[cfg(test)]
mod obj_extra_tests;
#[cfg(test)]
mod obj_ui_property_tests;
#[cfg(test)]
mod observed_obj_lists_model_tests;
#[cfg(test)]
mod conditional_marker_runtime_tests;
#[cfg(test)]
mod layered_obj_runtime_tests;
#[cfg(test)]
mod constructor_obj_animation_model_tests;
#[cfg(test)]
mod constructor_obj_animation_runtime_tests;
#[cfg(test)]
mod constructor_obj_animation_scene_tests;
#[cfg(test)]
mod observed_obj_lists_runtime_tests;
#[cfg(test)]
mod iwram_obj_callbacks_tests;
#[cfg(test)]
mod iwram_extra_callbacks_tests;
#[cfg(test)]
mod obj_layout_offsets_tests;
#[cfg(test)]
mod dma_register_directories_tests;
#[cfg(test)]
mod iwram_memory_helpers_tests;
#[cfg(test)]
mod adjacent_offset_tables_tests;
#[cfg(test)]
mod indexed_records16_tests;
#[cfg(test)]
mod indexed_words_3959_tests;
#[cfg(test)]
mod soil_e3838_tests;
#[cfg(test)]
mod soil_sprite_lists_tests;
#[cfg(test)]
mod firaga_sprite_lists_tests;
#[cfg(test)]
mod firaga_copied_matrices_tests;
#[cfg(test)]
mod firaga_compact_cells_tests;
#[cfg(test)]
mod firaga_indexed_obj_bank_tests;
#[cfg(test)]
mod firaga_compact_obj_bank_tests;
#[cfg(test)]
mod firaga_adjacent_compact_obj_bank_tests;
#[cfg(test)]
mod firaga_6c12c8_obj_bank_tests;
#[cfg(test)]
mod firaga_transfer_program_tests;
#[cfg(test)]
mod firaga_palette_rows_tests;
#[cfg(test)]
mod firaga_stack_initialization_tests;
#[cfg(test)]
mod firaga_queued_transfer_tests;
#[cfg(test)]
mod soil_compact_metadata_tests;
#[cfg(test)]
mod soil_a83c2_switch_tests;
#[cfg(test)]
mod soil_remaining_switch_tests;
#[cfg(test)]
mod soil_copied_halfwords_tests;
#[cfg(test)]
mod soil_transfer_records_tests;
#[cfg(test)]
mod firaga_linked_transfer_tests;
#[cfg(test)]
mod firaga_palette_projection_tests;
#[cfg(test)]
mod firaga_ccec_indirect_tests;
#[cfg(test)]
mod white_flowers_indexed_archive_tests;
#[cfg(test)]
mod additional_indexed_graphics_tests;
#[cfg(test)]
mod indexed_reader_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod indexed_vram_selector_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod world_map_lookup_tests;
#[cfg(test)]
mod white_flowers_queued_rows_tests;
#[cfg(test)]
mod white_flowers_direct_indexed_tests;
#[cfg(test)]
mod white_flowers_literal_pools_tests;
#[cfg(test)]
mod white_flowers_additional_literals_tests;
#[cfg(test)]
mod white_flowers_later_literals_tests;
#[cfg(test)]
mod white_flowers_thirteen_literals_tests;
#[cfg(test)]
mod white_flowers_many_literals_tests;
#[cfg(test)]
mod white_flowers_bulk_literals_tests;
#[cfg(test)]
mod white_flowers_remaining_literals_tests;
#[cfg(test)]
mod white_flowers_switch_tests;
#[cfg(test)]
mod white_flowers_residual_switches_tests;
#[cfg(test)]
mod white_flowers_mixed_switches_tests;
#[cfg(test)]
mod white_flowers_final_switches_tests;
#[cfg(test)]
mod white_flowers_isolated_values_tests;
#[cfg(test)]
mod white_flowers_signed_bytes_tests;
#[cfg(test)]
mod soil_other_transfer_tests;
#[cfg(test)]
mod soil_scene_records_tests;
#[cfg(test)]
mod soil_indirect_records_tests;
#[cfg(test)]
mod soil_indexed_bytes_tests;
#[cfg(test)]
mod soil_compact_record_tests;
#[cfg(test)]
mod soil_scoped_values_tests;
#[cfg(test)]
mod soil_remaining_rectangles_tests;
#[cfg(test)]
mod thumb_switch_tables_tests;
#[cfg(test)]
mod thumb_switch_tables_additional_tests;
#[cfg(test)]
mod obj_derived_dimensions_tests;
#[cfg(test)]
mod copied_halfword_lookups_tests;
#[cfg(test)]
mod red_spring_final_copy_tests;
#[cfg(test)]
mod indexed_halfwords_39a5_tests;
#[cfg(test)]
mod script_byte_lookup_3ad_tests;
#[cfg(test)]
mod thumb_pc_literals_tests;
#[cfg(test)]
mod thumb_pc_literals_additional_tests;
#[cfg(test)]
mod thumb_pc_literals_observed_tests;
#[cfg(test)]
mod thumb_pc_literals_home_tests;
#[cfg(test)]
mod home_residual_code_support_tests;
#[cfg(test)]
mod red_spring_observed_literals_tests;
#[cfg(test)]
mod red_spring_switch_tables_tests;
#[cfg(test)]
mod red_spring_final_switch_tables_tests;
#[cfg(test)]
mod red_spring_anchored_literals_tests;
#[cfg(test)]
mod post_indexed_observed_literals_tests;
#[cfg(test)]
mod post_indexed_anchored_literals_tests;
#[cfg(test)]
mod bank_observed_literals_tests;
#[cfg(test)]
mod bank_switch_tables_tests;
#[cfg(test)]
mod blue_screw_observed_literals_tests;
#[cfg(test)]
mod soil_evidence_observed_literals_tests;
#[cfg(test)]
mod soil_146_observed_literals_tests;
#[cfg(test)]
mod firaga_observed_literals_tests;
#[cfg(test)]
mod firaga_2d2e_observed_literals_tests;
#[cfg(test)]
mod firaga_eb83_ebc_observed_literals_tests;
#[cfg(test)]
mod firaga_code_observed_literals_tests;
#[cfg(test)]
mod firaga_mixed_observed_literals_tests;
#[cfg(test)]
mod firaga_residual_observed_literals_tests;
#[cfg(test)]
mod blue_screw_switch_tables_tests;
#[cfg(test)]
mod obj_animation_tests;
#[cfg(test)]
mod obj_zero_count_tests;
#[cfg(test)]
mod obj_zero_count_runtime_tests;
#[cfg(test)]
mod obj_localized_tests;
#[cfg(test)]
mod obj_localized_runtime_tests;
#[cfg(test)]
mod obj_graphics_tests;
#[cfg(test)]
mod ui_palette_tests;
#[cfg(test)]
mod ui_graphics_tests;
#[cfg(test)]
mod item_tests;
#[cfg(test)]
mod item_link_tests;
#[cfg(test)]
mod metadata16_tests;
#[cfg(test)]
mod metadata52_tests;
#[cfg(test)]
mod metadata4_tests;
#[cfg(test)]
mod metadata2_tests;
#[cfg(test)]
mod default48_tests;
#[cfg(test)]
mod constructor_alternate_tests;
#[cfg(test)]
mod metadata14_tests;
#[cfg(test)]
mod metadata12_tests;
#[cfg(test)]
mod global_pair_flags_tests;
#[cfg(test)]
mod evaluation_parameter_tests;
#[cfg(test)]
mod progression_reward_tests;
#[cfg(test)]
mod progression_gate_tests;
#[cfg(test)]
mod progression_selection_gate_tests;
#[cfg(test)]
mod aggregate_flag_key_tests;
#[cfg(test)]
mod trade_parameter_tests;
#[cfg(test)]
mod item_effect_parameter_tests;
#[cfg(test)]
mod audio_directory_tests;
#[cfg(test)]
mod red_spring_sound_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod timed_sound_bank_tests;
#[cfg(test)]
mod initializer_copy_bank_tests;
#[cfg(test)]
mod initializer_variant_bank_tests;
#[cfg(test)]
mod initializer_pair_bank_tests;
#[cfg(test)]
mod audio_tone_source_tests;
#[cfg(test)]
mod audio_tone_model_tests;
#[cfg(test)]
mod audio_sequence_model_tests;
#[cfg(test)]
mod audio_driver_model_tests;
#[cfg(test)]
mod palette_effect_dispatch_model_tests;
#[cfg(test)]
mod palette_program_model_tests;
#[cfg(test)]
mod blend_program_model_tests;
#[cfg(test)]
mod task_descriptor_model_tests;
#[cfg(test)]
mod effect_event_directory_model_tests;
#[cfg(test)]
mod script_command_model_tests;
#[cfg(test)]
mod script_archive_model_tests;
#[cfg(test)]
mod script_obj_query_tests;
#[cfg(test)]
mod script_text_model_tests;
#[cfg(test)]
mod script_coordinates_model_tests;
#[cfg(test)]
mod auxiliary_scripts_model_tests;
#[cfg(test)]
mod map_raster_palette_model_tests;
#[cfg(test)]
mod ui_choice_list_model_tests;
#[cfg(test)]
mod unit_obj_initial_pose_model_tests;
#[cfg(test)]
mod unit_obj_equipment_model_tests;
#[cfg(test)]
mod unit_obj_normal_battle_model_tests;
#[cfg(test)]
mod script_special_normal_model_tests;
#[cfg(test)]
mod script_special_alternate_model_tests;
#[cfg(test)]
mod script_override_model_tests;
#[cfg(test)]
mod script_registry_special_model_tests;
#[cfg(test)]
mod script_registry_generic_model_tests;
#[cfg(test)]
mod unit_obj_property_words_model_tests;
#[cfg(test)]
mod unit_obj_byte_property_words_model_tests;
#[cfg(test)]
mod unit_obj_ffff_reader_fields_model_tests;
#[cfg(test)]
mod slot_job_lookup_model_tests;
#[cfg(test)]
mod observed_task_parameters_model_tests;
#[cfg(test)]
mod task_cycle_deltas_model_tests;
#[cfg(test)]
mod task_cycle_deltas_runtime_tests;
#[cfg(test)]
mod metadata28_scene_tests;
#[cfg(test)]
mod conditional_records8_scene_tests;
#[cfg(test)]
mod mission_records70_scene_tests;
#[cfg(test)]
mod selection_byte_tables_scene_tests;
#[cfg(test)]
mod event_records12_scene_tests;
#[cfg(test)]
mod world_records38_scene_tests;
#[cfg(test)]
mod parameter_records27_scene_tests;
#[cfg(test)]
mod indexed_graphics_scene_tests;
#[cfg(test)]
mod records4_scene_tests;
#[cfg(test)]
mod metadata28_runtime_tests;
#[cfg(test)]
mod records4_runtime_tests;
#[cfg(test)]
mod records4_callbacks_tests;
#[cfg(test)]
mod records4_action_callbacks_tests;
#[cfg(test)]
mod conditional_records8_runtime_tests;
#[cfg(test)]
mod mission_records70_runtime_tests;
#[cfg(test)]
mod selection_byte_tables_runtime_tests;
#[cfg(test)]
mod event_records12_runtime_tests;
#[cfg(test)]
mod parameter_records27_runtime_tests;
#[cfg(test)]
mod world_records38_runtime_tests;
#[cfg(test)]
mod indexed_graphics_runtime_tests;
#[cfg(test)]
mod ui_raw_transfers_runtime_tests;
#[cfg(test)]
mod halfword_copy_bank_tests;
#[cfg(test)]
mod halfword_preload_tests;
#[cfg(test)]
mod vram_loader_copy_tests;
#[cfg(test)]
mod row_pair_copy_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod color_mode_pair_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod scanline_blend_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod tilemap_rectangle_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod signed_map_delta_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod world_node_dispatch_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod world_state_task_literal_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod stack_byte_copy_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod fixed_byte_copy_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod direct_byte_copy_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod byte_copy_producer_literal_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod helper_field_dispatch_tests;
#[cfg(test)]
mod state_initializer_tests;
#[cfg(test)]
mod scroll_register_table_tests;
#[cfg(test)]
mod dynamic_raw_fragments_runtime_tests;
#[cfg(test)]
mod localized_whole_bank_tests;
#[cfg(test)]
mod localized_queued_catalog_tests;
#[cfg(test)]
mod clan_table_alias_runtime_tests;
#[cfg(test)]
mod clan_table_alias_native_tests;
#[cfg(test)]
mod conditional_four_byte_lookup_tests;
#[cfg(test)]
mod conditional_packed_lookup_tests;
#[cfg(test)]
mod conditional_descriptor_banks_tests;
#[cfg(test)]
mod conditional_descriptor_bank_zero_tests;
#[cfg(test)]
mod conditional_property_masks_tests;
#[cfg(test)]
mod compact_obj_animations_tests;
#[cfg(test)]
mod compact_obj_animations_secondary_tests;
#[cfg(test)]
mod compact_obj_animations_tertiary_tests;
#[cfg(test)]
mod compact_obj_animations_quaternary_tests;
#[cfg(test)]
mod compact_obj_animations_quinary_tests;
#[cfg(test)]
mod compact_obj_animations_senary_tests;
#[cfg(test)]
mod compact_obj_animations_septenary_tests;
#[cfg(test)]
mod compact_obj_animations_octonary_tests;
#[cfg(test)]
mod compact_obj_animations_tertiary_runtime_tests;
#[cfg(test)]
mod compact_obj_animations_quaternary_runtime_tests;
#[cfg(test)]
mod compact_obj_animations_quinary_runtime_tests;
#[cfg(test)]
mod compact_obj_animations_senary_runtime_tests;
#[cfg(test)]
mod compact_obj_animations_septenary_runtime_tests;
#[cfg(test)]
mod compact_obj_animations_octonary_runtime_tests;
#[cfg(test)]
mod ui_context_templates_tests;
#[cfg(test)]
mod compact_obj_catalog_tests;
#[cfg(test)]
mod compact_redspring_tests;
#[cfg(test)]
mod compact_starcross_tests;
#[cfg(test)]
mod star_cross_lz_tests;
#[cfg(test)]
mod star_cross_literals_tests;
#[cfg(test)]
mod star_cross_copied_tables_tests;
#[cfg(test)]
mod star_cross_indirect_records_tests;
#[cfg(test)]
mod star_cross_descriptors_tests;
#[cfg(test)]
mod star_cross_transfer_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod redspring_lz_source_tests;
#[cfg(test)]
mod observed_lz_tests;
#[cfg(test)]
mod vram_lz_bank_tests;
#[cfg(test)]
mod soil_evidence_lz_tests;
#[cfg(test)]
mod firaga_lz_tests;
#[cfg(test)]
mod interleaved_lz_chain_tests;
#[cfg(test)]
mod constructor_template64_tests;
#[cfg(test)]
mod observed_tilemap_tests;
#[cfg(test)]
mod observed_tilemap_rectangles_tests;
#[cfg(test)]
mod observed_tilemap_alternates_tests;
#[cfg(test)]
mod observed_tilemap_pointers_tests;
#[cfg(test)]
mod observed_tilemap_streams_tests;
#[cfg(test)]
mod observed_tilemap_additional_rectangles_tests;
#[cfg(test)]
mod observed_tilemap_roots_tests;
#[cfg(test)]
mod observed_tilemap_list_row_tests;
#[cfg(test)]
mod compact_redspring_records_tests;
#[cfg(test)]
mod observed_tilemap_descriptor_tests;
#[cfg(test)]
mod observed_tilemap_direct_descriptors_tests;
#[cfg(test)]
mod observed_tilemap_descriptors_tests;
#[cfg(test)]
mod observed_transfer_records_tests;
#[cfg(test)]
mod observed_tilemap_row_tests;
#[cfg(test)]
mod observed_tilemap_rows_tests;
#[cfg(test)]
mod observed_tilemap_direct_rows_tests;
#[cfg(test)]
mod compact_obj_catalog_table_tests;
#[cfg(test)]
mod compact_obj_animations_secondary_runtime_tests;
#[cfg(test)]
mod compact_obj_animations_runtime_tests;
#[cfg(test)]
mod conditional_property_masks_runtime_tests;
#[cfg(test)]
mod conditional_descriptor_bank_zero_runtime_tests;
#[cfg(test)]
mod conditional_descriptor_banks_runtime_tests;
#[cfg(test)]
mod conditional_packed_lookup_runtime_tests;
#[cfg(test)]
mod conditional_four_byte_lookup_runtime_tests;
#[cfg(test)]
mod encounter_coordinate_runtime_tests;
#[cfg(test)]
mod encounter_unit_template_runtime_tests;
#[cfg(test)]
mod encounter_header_runtime_tests;
#[cfg(test)]
mod world_road_runtime_tests;
#[cfg(test)]
mod world_node_runtime_tests;
#[cfg(test)]
mod word_task_obj_runtime_tests;
#[cfg(test)]
mod battle_obj_bank_tests;
#[cfg(test)]
mod battle_obj_support_tests;
#[cfg(test)]
mod unit_obj_alternate_battle_model_tests;
#[cfg(test)]
mod color_mode_palette_model_tests;
#[cfg(test)]
mod metadata4_runtime_tests;
#[cfg(test)]
mod metadata2_runtime_tests;
#[cfg(test)]
mod default48_runtime_tests;
#[cfg(test)]
mod constructor_alternate_runtime_tests;
#[cfg(test)]
mod metadata14_runtime_tests;
#[cfg(test)]
mod metadata12_runtime_tests;
#[cfg(test)]
mod global_pair_flags_runtime_tests;
#[cfg(test)]
mod evaluation_parameter_runtime_tests;
#[cfg(test)]
mod progression_reward_runtime_tests;
#[cfg(test)]
mod progression_gate_runtime_tests;
#[cfg(test)]
mod progression_selection_gate_runtime_tests;
#[cfg(test)]
mod trade_parameter_runtime_tests;
#[cfg(test)]
mod item_effect_parameter_runtime_tests;
#[cfg(test)]
mod audio_directory_runtime_tests;
#[cfg(test)]
mod audio_tone_runtime_tests;
#[cfg(test)]
mod audio_sequence_runtime_tests;
#[cfg(test)]
mod audio_extended_dispatch_runtime_tests;
#[cfg(test)]
mod conditional_item_parameters_runtime_tests;
#[cfg(test)]
mod audio_driver_runtime_tests;
#[cfg(test)]
mod palette_effect_dispatch_runtime_tests;
#[cfg(test)]
mod palette_program_runtime_tests;
#[cfg(test)]
mod blend_program_runtime_tests;
#[cfg(test)]
mod task_descriptor_runtime_tests;
#[cfg(test)]
mod effect_event_directory_runtime_tests;
#[cfg(test)]
mod script_command_runtime_tests;
#[cfg(test)]
mod script_archive_runtime_tests;
#[cfg(test)]
mod script_text_runtime_tests;
#[cfg(test)]
mod script_coordinate_runtime_tests;
#[cfg(test)]
mod auxiliary_scripts_runtime_tests;
#[cfg(test)]
mod ui_choice_list_runtime_tests;
#[cfg(test)]
mod unit_obj_initial_pose_runtime_tests;
#[cfg(test)]
mod color_mode_palette_runtime_tests;
#[cfg(test)]
mod unit_obj_equipment_runtime_tests;
#[cfg(test)]
mod unit_obj_normal_battle_runtime_tests;
#[cfg(test)]
mod unit_obj_alternate_battle_runtime_tests;
#[cfg(test)]
mod script_special_normal_runtime_tests;
#[cfg(test)]
mod script_special_alternate_runtime_tests;
#[cfg(test)]
mod script_override_runtime_tests;
#[cfg(test)]
mod script_registry_special_runtime_tests;
#[cfg(test)]
mod script_registry_generic_runtime_tests;
#[cfg(test)]
mod unit_obj_property_words_runtime_tests;
#[cfg(test)]
mod unit_obj_byte_property_words_runtime_tests;
#[cfg(test)]
mod unit_obj_ffff_reader_fields_runtime_tests;
#[cfg(test)]
mod slot_job_lookup_runtime_tests;
#[cfg(test)]
mod observed_task_parameters_runtime_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod vertical_correction_extension_tests;
#[cfg(test)]
mod firaga_vertical_extension_tests;
#[cfg(test)]
mod firaga_scoped_index2_tests;
#[cfg(test)]
mod firaga_palette_switches_tests;
#[cfg(test)]
mod firaga_signed_halfwords_tests;
#[cfg(test)]
mod firaga_index2_fields_tests;
#[cfg(test)]
mod firaga_indirect_index2_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod llednar_draw_list_tests;
#[cfg(test)]
mod llednar_lookup_caller_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod llednar_actor_lookup_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod dialogue_draw_sequence_tests;
#[cfg(test)]
mod title_language_publisher_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod title_language_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod title_cursor_languages_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod title_animation_ordinary_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod title_main_sources_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod title_main_bank_ordinary_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod title_opening_obj_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod title_opening_draw_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod title_opening_coordinates_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod indexed_graphics_context_tests;
#[cfg(test)]
mod text_substitution_callback_tests;
#[cfg(test)]
mod range_lookup_tests;
#[cfg(test)]
mod tilemap_geometry_tests;
#[cfg(test)]
mod tilemap_eight_row_tests;
#[cfg(test)]
mod task_signed_lookup_tests;
#[cfg(test)]
mod script39_registry_poses_tests;
#[cfg(test)]
mod script39_special_poses_tests;
#[cfg(test)]
mod script39_registry_runtime_tests;
#[cfg(test)]
mod script39_special_runtime_tests;
#[cfg(test)]
mod script39_action13_tests;
#[cfg(test)]
mod script39_action13_callee_tests;
#[cfg(test)]
mod direct_indexed_graphics_tests;
#[cfg(test)]
mod direct_indexed_dictionary_tests;
#[cfg(test)]
mod color_indexed_graphics_tests;
#[cfg(test)]
mod context_callback_descriptor_tests;
#[cfg(test)]
mod conditional_language_pair_tests;
#[cfg(test)]
mod text_reader_registry_tests;
#[cfg(test)]
mod conditional_substitution_words_tests;
#[cfg(test)]
mod display_control_tables_tests;
#[cfg(test)]
mod compact_primary_alias_tests;
#[cfg(test)]
mod direct_indexed_ordinary_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod e162_scene_matrix_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod title_opening_sparse_ordinary_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod title_main_bank_draw_tests;
#[cfg(test)]
mod phase_zero_threshold_tests;
#[cfg(test)]
mod map_raster_palette_runtime_tests;
#[cfg(test)]
mod aggregate_flag_key_runtime_tests;
#[cfg(test)]
mod metadata52_runtime_tests;
#[cfg(test)]
mod metadata16_runtime_tests;
#[cfg(test)]
mod item_link_runtime_tests;
#[cfg(test)]
mod item_runtime_tests;
#[cfg(test)]
mod ui_localized_graphics_tests;
#[cfg(test)]
mod ui_localized_graphics_runtime_tests;
#[cfg(test)]
mod table_graphics_runtime_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod additional_ui_table_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod literal_ui_graphics_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod custom_decoder_root_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod localized_text_root_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod startup_task_root_tests;
#[cfg(test)]
mod ui_graphics_runtime_tests;
#[cfg(test)]
mod ui_palette_runtime_tests;
#[cfg(test)]
mod obj_graphics_runtime_tests;
#[cfg(test)]
mod obj_relative_graphics_tests;
#[cfg(test)]
mod obj_animation_runtime_tests;
#[cfg(test)]
mod font_keyboard_runtime_tests;
#[cfg(test)]
mod bg_packet_tests;
#[cfg(test)]
mod bg_packet_catalog_tests;
#[cfg(test)]
mod bg_packet_data_tests;
#[cfg(test)]
mod bg_packet_managed_tests;
#[cfg(test)]
mod bg_packet_runtime_tests;
#[cfg(test)]
mod bg_palette_tests;
#[cfg(test)]
mod bg_runtime_tests;
#[cfg(test)]
mod compression_tests;
#[cfg(test)]
mod managed_tests;
#[cfg(test)]
mod native_tests;
#[cfg(test)]
mod palette_data_tests;
#[cfg(test)]
mod palette_runtime_tests;
mod bank_ownership;
mod tilemap_bank_plan;
#[cfg(test)]
mod tilemap_transfer_directory_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod tilemap_stream_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod tilemap_type3_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod tilemap_type2_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod tilemap_direct_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod tilemap_origin_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod tilemap_directory_sources_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod compact_cell_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod background_effect_graphics_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod localized_obj_animation_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod background_screen_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod physical_audio_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod physical_compact_obj_region_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod compact_obj_setup_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod indexed_compact_obj_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod screen_update_table_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod counted_effect_table_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod grouped_selection_table_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod fixed_screen_map_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod localized_layout_table_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod direct_rectangle_directory_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod indexed_ui_tilemaps_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod map_height_digits_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod queued_ui_maps_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod physical_unit_obj_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod screen_palette_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod indexed_tile_attributes_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod screen_curve_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod full_screen_map_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod save_crc32_table_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod screen_effect_motion_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod localized_inline_ui_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod direct_rectangle_bank_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod queued_matrix_sources_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod menu_selection_banks_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod flash_and_division_tables_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod indexed_pair_membership_tables_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod world_map_labels_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod localized_text_ids_tests;
mod preparation;
pub(crate) mod diagnosis;
#[cfg(test)]
mod validation_tests;
#[cfg(test)]
mod native_rom_data_residue_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod host_rom_read_audit_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod lower_rom_read_sites_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod white_flowers_operand_sites_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod bank_rom_read_audit_tests;
#[cfg(all(test, feature = "rom-data-read-audit"))]
mod world_location_read_audit_tests;
pub use preparation::{prepare_startup, prepare_for_menu, MenuProgress};

fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|e| format!("Cannot inspect {}: {e}", path.display()))?;
    if !metadata.file_type().is_file() || metadata.len() > limit {
        return Err(format!(
            "Resource must be a regular file of at most {limit} bytes: {}",
            path.display()
        ));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(limit + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    if bytes.len() as u64 > limit {
        return Err("Resource grew beyond the file size limit".into());
    }
    Ok(bytes)
}

fn parse<T: serde::de::DeserializeOwned>(bytes: &[u8], label: &str) -> Result<T, String> {
    let value = std::str::from_utf8(bytes).map_err(|_| format!("{label} is not UTF-8"))?;
    toml::from_str(value).map_err(|e| format!("Invalid {label}: {e}"))
}

fn parse_background(bytes: &[u8]) -> Result<Descriptors, String> {
    // Deserialize directly into bounded typed records. A generic TOML/JSON
    // document tree needlessly multiplies temporary memory for this family.
    let result: Descriptors = serde_json::from_slice(bytes)
        .map_err(|e| format!("Invalid background descriptors: {e}"))?;
    if result.entries.is_empty()
        || result.entries.len() > gba_core::rom_data::bg_descriptors::MAX_RECORDS
    {
        return Err("Invalid background descriptor count".into());
    }
    Ok(result)
}

fn encode_background(background: &Descriptors) -> Result<Vec<u8>, String> {
    serde_json::to_vec_pretty(background)
        .map_err(|e| format!("Cannot encode background descriptors: {e}"))
}

fn parse_palettes(bytes: &[u8]) -> Result<Palettes, String> {
    let palettes: Palettes =
        serde_json::from_slice(bytes).map_err(|e| format!("Invalid base palettes: {e}"))?;
    palettes.validate()?;
    Ok(palettes)
}

fn encode_palettes(palettes: &Palettes) -> Result<Vec<u8>, String> {
    palettes.validate()?;
    serde_json::to_vec_pretty(palettes).map_err(|e| format!("Cannot encode base palettes: {e}"))
}

fn parse_alternate_palettes(bytes: &[u8]) -> Result<AlternatePalettes, String> {
    let palettes: AlternatePalettes = serde_json::from_slice(bytes)
        .map_err(|e| format!("Invalid alternate palettes: {e}"))?;
    palettes.validate()?;
    Ok(palettes)
}

fn encode_alternate_palettes(palettes: &AlternatePalettes) -> Result<Vec<u8>, String> {
    palettes.validate()?;
    serde_json::to_vec_pretty(palettes).map_err(|e| format!("Cannot encode alternate palettes: {e}"))
}

fn parse_packet_programs(bytes: &[u8]) -> Result<PacketPrograms, String> {
    let programs: PacketPrograms = serde_json::from_slice(bytes)
        .map_err(|e| format!("Invalid packet programs: {e}"))?;
    programs.validate()?;
    Ok(programs)
}

fn encode_packet_programs(programs: &PacketPrograms) -> Result<Vec<u8>, String> {
    programs.validate()?;
    serde_json::to_vec_pretty(programs).map_err(|e| format!("Cannot encode packet programs: {e}"))
}

fn parse_main_graphics(bytes: &[u8]) -> Result<Graphics, String> {
    let graphics: Graphics = serde_json::from_slice(bytes)
        .map_err(|e| format!("Invalid main graphics: {e}"))?;
    graphics.validate()?;
    Ok(graphics)
}

fn encode_main_graphics(graphics: &Graphics) -> Result<Vec<u8>, String> {
    graphics.validate()?;
    serde_json::to_vec_pretty(graphics).map_err(|e| format!("Cannot encode main graphics: {e}"))
}

fn parse_transfers(bytes: &[u8]) -> Result<Transfers, String> {
    let transfers: Transfers = serde_json::from_slice(bytes)
        .map_err(|e| format!("Invalid transfer programs: {e}"))?;
    transfers.validate()?;
    Ok(transfers)
}

fn encode_transfers(transfers: &Transfers) -> Result<Vec<u8>, String> {
    transfers.validate()?;
    serde_json::to_vec_pretty(transfers).map_err(|e| format!("Cannot encode transfer programs: {e}"))
}

fn parse_short_texts(bytes: &[u8]) -> Result<ShortTexts, String> {
    let value: ShortTexts = serde_json::from_slice(bytes)
        .map_err(|e| format!("Invalid short texts: {e}"))?;
    value.validate()?;
    Ok(value)
}

fn encode_short_texts(value: &ShortTexts) -> Result<Vec<u8>, String> {
    value.validate()?;
    serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode short texts: {e}"))
}

fn parse_metadata16(bytes:&[u8])->Result<Metadata16,String> {
    let value:Metadata16=serde_json::from_slice(bytes).map_err(|e|format!("Invalid metadata16: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_metadata16(value:&Metadata16)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode metadata16: {e}"))}

fn parse_metadata52(bytes:&[u8])->Result<Metadata52,String> {
    let value:Metadata52=serde_json::from_slice(bytes).map_err(|e|format!("Invalid metadata52: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_metadata52(value:&Metadata52)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode metadata52: {e}"))}

fn parse_metadata4(bytes:&[u8])->Result<Metadata4,String> {
    let value:Metadata4=serde_json::from_slice(bytes).map_err(|e|format!("Invalid metadata4: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_metadata4(value:&Metadata4)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode metadata4: {e}"))}
fn parse_metadata2(bytes:&[u8])->Result<Metadata2,String> {
    let value:Metadata2=serde_json::from_slice(bytes).map_err(|e|format!("Invalid metadata2: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_metadata2(value:&Metadata2)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode metadata2: {e}"))}
fn parse_default48(bytes:&[u8])->Result<Default48,String> {
    let value:Default48=serde_json::from_slice(bytes).map_err(|e|format!("Invalid default48: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_default48(value:&Default48)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode default48: {e}"))}
fn parse_constructor_alternates(bytes:&[u8])->Result<ConstructorAlternates,String> {
    let value:ConstructorAlternates=serde_json::from_slice(bytes).map_err(|e|format!("Invalid constructor_alternates: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_constructor_alternates(value:&ConstructorAlternates)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode constructor_alternates: {e}"))}
fn parse_metadata14(bytes:&[u8])->Result<Metadata14,String> {
    let value:Metadata14=serde_json::from_slice(bytes).map_err(|e|format!("Invalid metadata14: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_metadata14(value:&Metadata14)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode metadata14: {e}"))}
fn parse_metadata12(bytes:&[u8])->Result<Metadata12,String> {
    let value:Metadata12=serde_json::from_slice(bytes).map_err(|e|format!("Invalid metadata12: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_metadata12(value:&Metadata12)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode metadata12: {e}"))}
fn parse_global_pair_flags(bytes:&[u8])->Result<GlobalPairFlags,String> {
    let value:GlobalPairFlags=serde_json::from_slice(bytes).map_err(|e|format!("Invalid global_pair_flags: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_global_pair_flags(value:&GlobalPairFlags)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode global_pair_flags: {e}"))}
fn parse_evaluation_parameters(bytes:&[u8])->Result<EvaluationParameters,String> {
    let value:EvaluationParameters=serde_json::from_slice(bytes).map_err(|e|format!("Invalid evaluation_parameters: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_evaluation_parameters(value:&EvaluationParameters)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode evaluation_parameters: {e}"))}
fn parse_progression_rewards(bytes:&[u8])->Result<ProgressionRewards,String> {
    let value:ProgressionRewards=serde_json::from_slice(bytes).map_err(|e|format!("Invalid progression_rewards: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_progression_rewards(value:&ProgressionRewards)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode progression_rewards: {e}"))}
fn parse_progression_gates(bytes:&[u8])->Result<ProgressionGates,String> {
    let value:ProgressionGates=serde_json::from_slice(bytes).map_err(|e|format!("Invalid progression_gates: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_progression_gates(value:&ProgressionGates)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode progression_gates: {e}"))}
fn parse_progression_selection_gates(bytes:&[u8])->Result<ProgressionSelectionGates,String> {
    let value:ProgressionSelectionGates=serde_json::from_slice(bytes).map_err(|e|format!("Invalid progression_selection_gates: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_progression_selection_gates(value:&ProgressionSelectionGates)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode progression_selection_gates: {e}"))}
fn parse_aggregate_flag_keys(bytes:&[u8])->Result<AggregateFlagKeys,String> {
    let value:AggregateFlagKeys=serde_json::from_slice(bytes).map_err(|e|format!("Invalid aggregate_flag_keys: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_aggregate_flag_keys(value:&AggregateFlagKeys)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode aggregate_flag_keys: {e}"))}
fn parse_trade_parameters(bytes:&[u8])->Result<TradeParameters,String> {
    let value:TradeParameters=serde_json::from_slice(bytes).map_err(|e|format!("Invalid trade_parameters: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_trade_parameters(value:&TradeParameters)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode trade_parameters: {e}"))}
fn parse_item_effect_parameters(bytes:&[u8])->Result<ItemEffectParameters,String> {
    let value:ItemEffectParameters=serde_json::from_slice(bytes).map_err(|e|format!("Invalid item_effect_parameters: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_item_effect_parameters(value:&ItemEffectParameters)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode item_effect_parameters: {e}"))}
fn parse_audio_directory(bytes:&[u8])->Result<AudioDirectory,String> {
    let value:AudioDirectory=serde_json::from_slice(bytes).map_err(|e|format!("Invalid audio_directory: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_audio_directory(value:&AudioDirectory)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode audio_directory: {e}"))}
fn parse_audio_tones(bytes:&[u8])->Result<AudioTones,String> {
    let value:AudioTones=serde_json::from_slice(bytes).map_err(|e|format!("Invalid audio_tones: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_audio_tones(value:&AudioTones)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode audio_tones: {e}"))}
fn parse_audio_sequences(bytes:&[u8])->Result<AudioSequences,String> {
    let value:AudioSequences=serde_json::from_slice(bytes).map_err(|e|format!("Invalid audio_sequences: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_audio_sequences(value:&AudioSequences)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode audio_sequences: {e}"))}
fn parse_audio_driver(bytes:&[u8])->Result<AudioDriver,String> {
    let value:AudioDriver=serde_json::from_slice(bytes).map_err(|e|format!("Invalid audio_driver: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_audio_driver(value:&AudioDriver)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode audio_driver: {e}"))}
fn parse_palette_effect_dispatch(bytes:&[u8])->Result<PaletteEffectDispatch,String> {
    let value:PaletteEffectDispatch=serde_json::from_slice(bytes).map_err(|e|format!("Invalid palette_effect_dispatch: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_palette_effect_dispatch(value:&PaletteEffectDispatch)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode palette_effect_dispatch: {e}"))}
fn parse_palette_programs(bytes:&[u8])->Result<PalettePrograms,String> {
    let value:PalettePrograms=serde_json::from_slice(bytes).map_err(|e|format!("Invalid palette_programs: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_palette_programs(value:&PalettePrograms)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode palette_programs: {e}"))}
fn parse_blend_programs(bytes:&[u8])->Result<BlendPrograms,String> {
    let value:BlendPrograms=serde_json::from_slice(bytes).map_err(|e|format!("Invalid blend_programs: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_blend_programs(value:&BlendPrograms)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode blend_programs: {e}"))}
fn parse_task_descriptors(bytes:&[u8])->Result<TaskDescriptors,String> {
    let value:TaskDescriptors=serde_json::from_slice(bytes).map_err(|e|format!("Invalid task_descriptors: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_task_descriptors(value:&TaskDescriptors)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode task_descriptors: {e}"))}
fn parse_effect_event_directories(bytes:&[u8])->Result<EffectEventDirectories,String> {
    let value:EffectEventDirectories=serde_json::from_slice(bytes).map_err(|e|format!("Invalid effect_event_directories: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_effect_event_directories(value:&EffectEventDirectories)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode effect_event_directories: {e}"))}
fn parse_script_commands(bytes:&[u8])->Result<ScriptCommands,String> {
    let value:ScriptCommands=serde_json::from_slice(bytes).map_err(|e|format!("Invalid script_commands: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_script_commands(value:&ScriptCommands)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode script_commands: {e}"))}
fn parse_script_archive(bytes:&[u8])->Result<ScriptArchive,String> {
    let value:ScriptArchive=serde_json::from_slice(bytes).map_err(|e|format!("Invalid script_archive: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_script_archive(value:&ScriptArchive)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode script_archive: {e}"))}
fn parse_script_text(bytes:&[u8])->Result<ScriptText,String> {
    let value:ScriptText=serde_json::from_slice(bytes).map_err(|e|format!("Invalid script_text: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_script_text(value:&ScriptText)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode script_text: {e}"))}
fn parse_script_coordinates(bytes:&[u8])->Result<ScriptCoordinates,String> {
    let value:ScriptCoordinates=serde_json::from_slice(bytes).map_err(|e|format!("Invalid script_coordinates: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_script_coordinates(value:&ScriptCoordinates)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode script_coordinates: {e}"))}
fn parse_ui_choice_lists(bytes:&[u8])->Result<UiChoiceLists,String> {
    let value:UiChoiceLists=serde_json::from_slice(bytes).map_err(|e|format!("Invalid ui_choice_lists: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_ui_choice_lists(value:&UiChoiceLists)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode ui_choice_lists: {e}"))}
fn parse_unit_obj_initial_pose(bytes:&[u8])->Result<UnitObjInitialPose,String> {
    let value:UnitObjInitialPose=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_initial_pose: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_initial_pose(value:&UnitObjInitialPose)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_initial_pose: {e}"))}
fn parse_color_mode_palettes(bytes:&[u8])->Result<ColorModePalettes,String> {
    let value:ColorModePalettes=serde_json::from_slice(bytes).map_err(|e|format!("Invalid color_mode_palettes: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_color_mode_palettes(value:&ColorModePalettes)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode color_mode_palettes: {e}"))}
fn parse_unit_obj_equipment(bytes:&[u8])->Result<UnitObjEquipment,String> {
    let value:UnitObjEquipment=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_equipment: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_equipment(value:&UnitObjEquipment)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_equipment: {e}"))}
fn parse_unit_obj_normal_battle(bytes:&[u8])->Result<UnitObjNormalBattle,String> {
    let value:UnitObjNormalBattle=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_normal_battle: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_normal_battle(value:&UnitObjNormalBattle)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_normal_battle: {e}"))}
fn parse_unit_obj_alternate_battle(bytes:&[u8])->Result<UnitObjAlternateBattle,String> {
    let value:UnitObjAlternateBattle=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_alternate_battle: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_alternate_battle(value:&UnitObjAlternateBattle)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_alternate_battle: {e}"))}
fn parse_unit_obj_script_special_normal(bytes:&[u8])->Result<UnitObjScriptSpecialNormal,String> {
    let value:UnitObjScriptSpecialNormal=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_script_special_normal: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_script_special_normal(value:&UnitObjScriptSpecialNormal)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_script_special_normal: {e}"))}
fn parse_unit_obj_script_special_alternate(bytes:&[u8])->Result<UnitObjScriptSpecialAlternate,String> {
    let value:UnitObjScriptSpecialAlternate=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_script_special_alternate: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_script_special_alternate(value:&UnitObjScriptSpecialAlternate)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_script_special_alternate: {e}"))}
fn parse_unit_obj_script_override(bytes:&[u8])->Result<UnitObjScriptOverride,String> {
    let value:UnitObjScriptOverride=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_script_override: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_script_override(value:&UnitObjScriptOverride)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_script_override: {e}"))}
fn parse_unit_obj_script_registry_special(bytes:&[u8])->Result<UnitObjScriptRegistrySpecial,String> {
    let value:UnitObjScriptRegistrySpecial=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_script_registry_special: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_script_registry_special(value:&UnitObjScriptRegistrySpecial)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_script_registry_special: {e}"))}
fn parse_unit_obj_script_registry_generic(bytes:&[u8])->Result<UnitObjScriptRegistryGeneric,String> {
    let value:UnitObjScriptRegistryGeneric=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_script_registry_generic: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_script_registry_generic(value:&UnitObjScriptRegistryGeneric)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_script_registry_generic: {e}"))}
fn parse_unit_obj_property_words(bytes:&[u8])->Result<UnitObjPropertyWords,String> {
    let value:UnitObjPropertyWords=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_property_words: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_property_words(value:&UnitObjPropertyWords)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_property_words: {e}"))}
fn parse_unit_obj_byte_property_words(bytes:&[u8])->Result<UnitObjBytePropertyWords,String> {
    let value:UnitObjBytePropertyWords=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_byte_property_words: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_byte_property_words(value:&UnitObjBytePropertyWords)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_byte_property_words: {e}"))}
fn parse_unit_obj_ffff_reader_fields(bytes:&[u8])->Result<UnitObjFfffReaderFields,String> {
    let value:UnitObjFfffReaderFields=serde_json::from_slice(bytes).map_err(|e|format!("Invalid unit_obj_ffff_reader_fields: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_unit_obj_ffff_reader_fields(value:&UnitObjFfffReaderFields)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode unit_obj_ffff_reader_fields: {e}"))}
fn parse_slot_job_lookup(bytes:&[u8])->Result<SlotJobLookup,String> {
    let value:SlotJobLookup=serde_json::from_slice(bytes).map_err(|e|format!("Invalid slot_job_lookup: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_slot_job_lookup(value:&SlotJobLookup)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode slot_job_lookup: {e}"))}
fn parse_observed_task_parameters(bytes:&[u8])->Result<ObservedTaskParameters,String> {
    let value:ObservedTaskParameters=serde_json::from_slice(bytes).map_err(|e|format!("Invalid observed_task_parameters: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_observed_task_parameters(value:&ObservedTaskParameters)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode observed_task_parameters: {e}"))}
fn parse_constructor_obj_animation(bytes:&[u8])->Result<ConstructorObjAnimation,String> {
    let value:ConstructorObjAnimation=serde_json::from_slice(bytes).map_err(|e|format!("Invalid constructor_obj_animation: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_constructor_obj_animation(value:&ConstructorObjAnimation)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode constructor_obj_animation: {e}"))}
fn parse_task_cycle_deltas(bytes:&[u8])->Result<TaskCycleDeltas,String> {
    let value:TaskCycleDeltas=serde_json::from_slice(bytes).map_err(|e|format!("Invalid task_cycle_deltas: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_task_cycle_deltas(value:&TaskCycleDeltas)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode task_cycle_deltas: {e}"))}
fn parse_ui_raw_transfers(bytes:&[u8])->Result<RawTransfers,String> {let value:RawTransfers=serde_json::from_slice(bytes).map_err(|e|format!("Invalid ui_raw_transfers: {e}"))?;value.validate()?;Ok(value)}
fn parse_dynamic_raw_fragments(bytes:&[u8])->Result<DynamicRawFragments,String> {let value:DynamicRawFragments=serde_json::from_slice(bytes).map_err(|e|format!("Invalid dynamic_raw_fragments: {e}"))?;value.validate()?;Ok(value)}
fn parse_conditional_four_byte_lookup(bytes:&[u8])->Result<ConditionalFourByteLookup,String> {let value:ConditionalFourByteLookup=serde_json::from_slice(bytes).map_err(|e|format!("Invalid conditional_four_byte_lookup: {e}"))?;value.validate()?;Ok(value)}
fn encode_conditional_four_byte_lookup(value:&ConditionalFourByteLookup)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode conditional_four_byte_lookup: {e}"))}
fn parse_conditional_packed_lookup(bytes:&[u8])->Result<ConditionalPackedLookup,String> {let value:ConditionalPackedLookup=serde_json::from_slice(bytes).map_err(|e|format!("Invalid conditional_packed_lookup: {e}"))?;value.validate()?;Ok(value)}
fn encode_conditional_packed_lookup(value:&ConditionalPackedLookup)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode conditional_packed_lookup: {e}"))}
fn parse_conditional_descriptor_banks(bytes:&[u8])->Result<ConditionalDescriptorBanks,String> {let value:ConditionalDescriptorBanks=serde_json::from_slice(bytes).map_err(|e|format!("Invalid conditional_descriptor_banks: {e}"))?;value.validate()?;Ok(value)}
fn encode_conditional_descriptor_banks(value:&ConditionalDescriptorBanks)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode conditional_descriptor_banks: {e}"))}
fn parse_conditional_descriptor_bank_zero(bytes:&[u8])->Result<ConditionalDescriptorBankZero,String> {let value:ConditionalDescriptorBankZero=serde_json::from_slice(bytes).map_err(|e|format!("Invalid conditional_descriptor_bank_zero: {e}"))?;value.validate()?;Ok(value)}
fn encode_conditional_descriptor_bank_zero(value:&ConditionalDescriptorBankZero)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode conditional_descriptor_bank_zero: {e}"))}
fn parse_conditional_property_masks(bytes:&[u8])->Result<ConditionalPropertyMasks,String> {let value:ConditionalPropertyMasks=serde_json::from_slice(bytes).map_err(|e|format!("Invalid conditional_property_masks: {e}"))?;value.validate()?;Ok(value)}
fn parse_compact_obj_animations(bytes:&[u8])->Result<CompactObjAnimations,String> {let value:CompactObjAnimations=serde_json::from_slice(bytes).map_err(|e|format!("Invalid compact_obj_animations: {e}"))?;value.validate()?;Ok(value)}
fn parse_secondary_compact_obj_animations(bytes:&[u8])->Result<SecondaryCompactObjAnimations,String> {let value:SecondaryCompactObjAnimations=serde_json::from_slice(bytes).map_err(|e|format!("Invalid secondary_compact_obj_animations: {e}"))?;value.validate()?;Ok(value)}
fn parse_tertiary_compact_obj_animations(bytes:&[u8])->Result<TertiaryCompactObjAnimations,String> {let value:TertiaryCompactObjAnimations=serde_json::from_slice(bytes).map_err(|e|format!("Invalid tertiary_compact_obj_animations: {e}"))?;value.validate()?;Ok(value)}
fn parse_quaternary_compact_obj_animations(bytes:&[u8])->Result<QuaternaryCompactObjAnimations,String> {let value:QuaternaryCompactObjAnimations=serde_json::from_slice(bytes).map_err(|e|format!("Invalid quaternary_compact_obj_animations: {e}"))?;value.validate()?;Ok(value)}
fn parse_quinary_compact_obj_animations(bytes:&[u8])->Result<QuinaryCompactObjAnimations,String> {let value:QuinaryCompactObjAnimations=serde_json::from_slice(bytes).map_err(|e|format!("Invalid quinary_compact_obj_animations: {e}"))?;value.validate()?;Ok(value)}
fn parse_senary_compact_obj_animations(bytes:&[u8])->Result<SenaryCompactObjAnimations,String> {let value:SenaryCompactObjAnimations=serde_json::from_slice(bytes).map_err(|e|format!("Invalid senary_compact_obj_animations: {e}"))?;value.validate()?;Ok(value)}
fn parse_septenary_compact_obj_animations(bytes:&[u8])->Result<SeptenaryCompactObjAnimations,String> {let value:SeptenaryCompactObjAnimations=serde_json::from_slice(bytes).map_err(|e|format!("Invalid septenary_compact_obj_animations: {e}"))?;value.validate()?;Ok(value)}
fn parse_octonary_compact_obj_animations(bytes:&[u8])->Result<OctonaryCompactObjAnimations,String> {let value:OctonaryCompactObjAnimations=serde_json::from_slice(bytes).map_err(|e|format!("Invalid octonary_compact_obj_animations: {e}"))?;value.validate()?;Ok(value)}
fn parse_ui_context_templates(bytes:&[u8])->Result<UiContextTemplates,String> {let value:UiContextTemplates=serde_json::from_slice(bytes).map_err(|e|format!("Invalid ui_context_templates: {e}"))?;value.validate()?;Ok(value)}
fn parse_compact_obj_catalog(bytes:&[u8])->Result<CompactObjCatalog,String> {let value:CompactObjCatalog=serde_json::from_slice(bytes).map_err(|e|format!("Invalid compact_obj_catalog: {e}"))?;value.validate()?;Ok(value)}
fn parse_layered_obj_animations(bytes:&[u8])->Result<LayeredObjAnimations,String> {let value:LayeredObjAnimations=serde_json::from_slice(bytes).map_err(|e|format!("Invalid layered_obj_animations: {e}"))?;value.validate()?;Ok(value)}
fn parse_audio_extended_dispatch(bytes: &[u8]) -> Result<AudioExtendedDispatch, String> { let value: AudioExtendedDispatch = serde_json::from_slice(bytes).map_err(|e| format!("Invalid audio_extended_dispatch: {e}"))?; value.validate()?; Ok(value) }
fn parse_conditional_item_parameters(bytes: &[u8]) -> Result<ConditionalItemParameters, String> { let value: ConditionalItemParameters = serde_json::from_slice(bytes).map_err(|e| format!("Invalid conditional_item_parameters: {e}"))?; value.validate()?; Ok(value) }
fn parse_range_lookup(bytes: &[u8]) -> Result<RangeLookup, String> { let value: RangeLookup = serde_json::from_slice(bytes).map_err(|e| format!("Invalid range_lookup: {e}"))?; value.validate()?; Ok(value) }
fn parse_tilemap_geometry(bytes: &[u8]) -> Result<TilemapGeometry, String> { let value: TilemapGeometry = serde_json::from_slice(bytes).map_err(|e| format!("Invalid tilemap_geometry: {e}"))?; value.validate()?; Ok(value) }
fn parse_script39_registry_poses(bytes: &[u8]) -> Result<Script39RegistryPoses, String> { let value: Script39RegistryPoses = serde_json::from_slice(bytes).map_err(|e| format!("Invalid script39_registry_poses: {e}"))?; value.validate()?; Ok(value) }
fn parse_script39_special_poses(bytes: &[u8]) -> Result<Script39SpecialPoses, String> { let value: Script39SpecialPoses = serde_json::from_slice(bytes).map_err(|e| format!("Invalid script39_special_poses: {e}"))?; value.validate()?; Ok(value) }
fn parse_direct_indexed_graphics(bytes: &[u8]) -> Result<DirectIndexedGraphics, String> { let value: DirectIndexedGraphics = serde_json::from_slice(bytes).map_err(|e| format!("Invalid direct_indexed_graphics: {e}"))?; value.validate()?; Ok(value) }
fn parse_direct_indexed_dictionary(bytes: &[u8]) -> Result<DirectIndexedDictionary, String> { let value: DirectIndexedDictionary = serde_json::from_slice(bytes).map_err(|e| format!("Invalid direct_indexed_dictionary: {e}"))?; value.validate()?; Ok(value) }
fn parse_context_callback_descriptor(bytes: &[u8]) -> Result<ContextCallbackDescriptor, String> { let value: ContextCallbackDescriptor = serde_json::from_slice(bytes).map_err(|e| format!("Invalid context_callback_descriptor: {e}"))?; value.validate()?; Ok(value) }
fn parse_conditional_language_pair(bytes: &[u8]) -> Result<ConditionalLanguagePair, String> { let value: ConditionalLanguagePair = serde_json::from_slice(bytes).map_err(|e| format!("Invalid conditional_language_pair: {e}"))?; value.validate()?; Ok(value) }
fn parse_text_reader_registry(bytes: &[u8]) -> Result<TextReaderRegistry, String> { let value: TextReaderRegistry = serde_json::from_slice(bytes).map_err(|e| format!("Invalid text_reader_registry: {e}"))?; value.validate()?; Ok(value) }
fn parse_conditional_substitution_words(bytes: &[u8]) -> Result<ConditionalSubstitutionWords, String> { let value: ConditionalSubstitutionWords = serde_json::from_slice(bytes).map_err(|e| format!("Invalid conditional_substitution_words: {e}"))?; value.validate()?; Ok(value) }
fn parse_display_control_tables(bytes: &[u8]) -> Result<DisplayControlTables, String> { let value: DisplayControlTables = serde_json::from_slice(bytes).map_err(|e| format!("Invalid display_control_tables: {e}"))?; value.validate()?; Ok(value) }
fn parse_compact_primary_alias(bytes: &[u8]) -> Result<CompactPrimaryAlias, String> { let value: CompactPrimaryAlias = serde_json::from_slice(bytes).map_err(|e| format!("Invalid compact_primary_alias: {e}"))?; value.validate()?; Ok(value) }
fn parse_observed_lz(bytes: &[u8]) -> Result<ObservedLzBlock, String> { let value: ObservedLzBlock = serde_json::from_slice(bytes).map_err(|e| format!("Invalid observed_lz: {e}"))?; value.validate()?; Ok(value) }
fn parse_constructor_template64(bytes: &[u8]) -> Result<ConstructorTemplate64, String> { let value: ConstructorTemplate64 = serde_json::from_slice(bytes).map_err(|e| format!("Invalid constructor_template64: {e}"))?; value.validate()?; Ok(value) }
fn parse_observed_tilemap(bytes: &[u8]) -> Result<ObservedTilemap, String> { let value: ObservedTilemap = serde_json::from_slice(bytes).map_err(|e| format!("Invalid observed_tilemap: {e}"))?; value.validate()?; Ok(value) }
fn parse_observed_tilemap_descriptor(bytes: &[u8]) -> Result<ObservedTilemapDescriptor, String> { let value: ObservedTilemapDescriptor = serde_json::from_slice(bytes).map_err(|e| format!("Invalid observed_tilemap_descriptor: {e}"))?; value.validate()?; Ok(value) }
fn parse_observed_tilemap_row(bytes: &[u8]) -> Result<ObservedTilemapRow, String> { let value: ObservedTilemapRow = serde_json::from_slice(bytes).map_err(|e| format!("Invalid observed_tilemap_row: {e}"))?; value.validate()?; Ok(value) }
fn parse_dma_register_directories(bytes: &[u8]) -> Result<DmaRegisterDirectories, String> { let value: DmaRegisterDirectories = serde_json::from_slice(bytes).map_err(|e| format!("Invalid dma_register_directories: {e}"))?; value.validate()?; Ok(value) }
fn parse_iwram_memory_helpers(bytes: &[u8]) -> Result<IwramMemoryHelpers, String> { let value: IwramMemoryHelpers = serde_json::from_slice(bytes).map_err(|e| format!("Invalid iwram_memory_helpers: {e}"))?; value.validate()?; Ok(value) }
fn parse_adjacent_offset_tables(bytes: &[u8]) -> Result<AdjacentOffsetTables, String> { let value: AdjacentOffsetTables = serde_json::from_slice(bytes).map_err(|e| format!("Invalid adjacent_offset_tables: {e}"))?; value.validate()?; Ok(value) }
fn parse_indexed_records16(bytes: &[u8]) -> Result<IndexedRecords16, String> { let value: IndexedRecords16 = serde_json::from_slice(bytes).map_err(|e| format!("Invalid indexed_records16: {e}"))?; value.validate()?; Ok(value) }
fn parse_indexed_words_3959(bytes: &[u8]) -> Result<IndexedWords3959, String> { let value: IndexedWords3959 = serde_json::from_slice(bytes).map_err(|e| format!("Invalid indexed_words_3959: {e}"))?; value.validate()?; Ok(value) }
fn parse_thumb_switch_tables(bytes: &[u8]) -> Result<ThumbSwitchTables, String> { let value: ThumbSwitchTables = serde_json::from_slice(bytes).map_err(|e| format!("Invalid thumb_switch_tables: {e}"))?; value.validate()?; Ok(value) }
fn parse_thumb_pc_literals(bytes: &[u8]) -> Result<ThumbPcLiterals, String> { let value: ThumbPcLiterals = serde_json::from_slice(bytes).map_err(|e| format!("Invalid thumb_pc_literals: {e}"))?; value.validate()?; Ok(value) }
fn parse_copied_halfword_lookups(bytes: &[u8]) -> Result<CopiedHalfwordLookups, String> { let value: CopiedHalfwordLookups = serde_json::from_slice(bytes).map_err(|e| format!("Invalid copied_halfword_lookups: {e}"))?; value.validate()?; Ok(value) }
fn parse_indexed_halfwords_39a5(bytes: &[u8]) -> Result<IndexedHalfwords39a5, String> { let value: IndexedHalfwords39a5 = serde_json::from_slice(bytes).map_err(|e| format!("Invalid indexed_halfwords_39a5: {e}"))?; value.validate()?; Ok(value) }
fn parse_script_byte_lookup_3ad(bytes: &[u8]) -> Result<ScriptByteLookup3ad, String> { let value: ScriptByteLookup3ad = serde_json::from_slice(bytes).map_err(|e| format!("Invalid script_byte_lookup_3ad: {e}"))?; value.validate()?; Ok(value) }
fn parse_soil_scene_records(bytes: &[u8]) -> Result<SoilSceneRecords, String> { let value: SoilSceneRecords = serde_json::from_slice(bytes).map_err(|e| format!("Invalid soil_scene_records: {e}"))?; value.validate()?; Ok(value) }
fn parse_soil_indirect_records(bytes: &[u8]) -> Result<SoilIndirectRecords, String> { let value: SoilIndirectRecords = serde_json::from_slice(bytes).map_err(|e| format!("Invalid soil_indirect_records: {e}"))?; value.validate()?; Ok(value) }
fn parse_soil_indexed_bytes(bytes: &[u8]) -> Result<SoilIndexedBytes, String> { let value: SoilIndexedBytes = serde_json::from_slice(bytes).map_err(|e| format!("Invalid soil_indexed_bytes: {e}"))?; value.validate()?; Ok(value) }
fn parse_soil_compact_record(bytes: &[u8]) -> Result<SoilCompactRecord, String> { let value: SoilCompactRecord = serde_json::from_slice(bytes).map_err(|e| format!("Invalid soil_compact_record: {e}"))?; value.validate()?; Ok(value) }
fn parse_soil_scoped_values(bytes: &[u8]) -> Result<SoilScopedValues, String> { let value: SoilScopedValues = serde_json::from_slice(bytes).map_err(|e| format!("Invalid soil_scoped_values: {e}"))?; value.validate()?; Ok(value) }
fn parse_soil_remaining_rectangles(bytes: &[u8]) -> Result<SoilRemainingRectangles, String> { let value: SoilRemainingRectangles = serde_json::from_slice(bytes).map_err(|e| format!("Invalid soil_remaining_rectangles: {e}"))?; value.validate()?; Ok(value) }
fn parse_firaga_copied_matrices(bytes: &[u8]) -> Result<FiragaCopiedMatrices, String> { let value: FiragaCopiedMatrices = serde_json::from_slice(bytes).map_err(|e| format!("Invalid firaga_copied_matrices: {e}"))?; value.validate()?; Ok(value) }
fn parse_firaga_compact_cells(bytes: &[u8]) -> Result<FiragaCompactCells, String> { let value: FiragaCompactCells = serde_json::from_slice(bytes).map_err(|e| format!("Invalid firaga_compact_cells: {e}"))?; value.validate()?; Ok(value) }
fn parse_firaga_indexed_obj_bank(bytes: &[u8]) -> Result<FiragaIndexedObjBank, String> { let value: FiragaIndexedObjBank = serde_json::from_slice(bytes).map_err(|e| format!("Invalid firaga_indexed_obj_bank: {e}"))?; value.validate()?; Ok(value) }
fn parse_firaga_compact_obj_bank(bytes: &[u8]) -> Result<FiragaCompactObjBank, String> { let value: FiragaCompactObjBank = serde_json::from_slice(bytes).map_err(|e| format!("Invalid firaga_compact_obj_bank: {e}"))?; value.validate()?; Ok(value) }
fn parse_firaga_adjacent_compact_obj_bank(bytes: &[u8]) -> Result<FiragaAdjacentCompactObjBank, String> { let value: FiragaAdjacentCompactObjBank = serde_json::from_slice(bytes).map_err(|e| format!("Invalid firaga_adjacent_compact_obj_bank: {e}"))?; value.validate()?; Ok(value) }
fn parse_firaga_6c12c8_obj_bank(bytes: &[u8]) -> Result<Firaga6c12c8ObjBank, String> { let value: Firaga6c12c8ObjBank = serde_json::from_slice(bytes).map_err(|e| format!("Invalid firaga_6c12c8_obj_bank: {e}"))?; value.validate()?; Ok(value) }
fn parse_firaga_transfer_program(bytes: &[u8]) -> Result<FiragaTransferProgram, String> { let value: FiragaTransferProgram = serde_json::from_slice(bytes).map_err(|e| format!("Invalid firaga_transfer_program: {e}"))?; value.validate()?; Ok(value) }
fn parse_firaga_palette_rows(bytes: &[u8]) -> Result<FiragaPaletteRows, String> { let value: FiragaPaletteRows = serde_json::from_slice(bytes).map_err(|e| format!("Invalid firaga_palette_rows: {e}"))?; value.validate()?; Ok(value) }
fn parse_firaga_stack_initialization(bytes: &[u8]) -> Result<FiragaStackInitialization, String> { let value: FiragaStackInitialization = serde_json::from_slice(bytes).map_err(|e| format!("Invalid firaga_stack_initialization: {e}"))?; value.validate()?; Ok(value) }
fn parse_firaga_queued_transfer(bytes: &[u8]) -> Result<FiragaQueuedTransfer, String> { let value: FiragaQueuedTransfer = serde_json::from_slice(bytes).map_err(|e| format!("Invalid firaga_queued_transfer: {e}"))?; value.validate()?; Ok(value) }
fn parse_white_flowers_signed_bytes(bytes: &[u8]) -> Result<WhiteFlowersSignedBytes, String> { let value: WhiteFlowersSignedBytes = serde_json::from_slice(bytes).map_err(|e| format!("Invalid white_flowers_signed_bytes: {e}"))?; value.validate()?; Ok(value) }
fn parse_white_flowers_isolated_values(bytes: &[u8]) -> Result<WhiteFlowersIsolatedValues, String> { let value: WhiteFlowersIsolatedValues = serde_json::from_slice(bytes).map_err(|e| format!("Invalid white_flowers_isolated_values: {e}"))?; value.validate()?; Ok(value) }
fn parse_tilemap_transfer_directory(bytes: &[u8]) -> Result<TilemapTransferDirectory, String> {
    let value: TilemapTransferDirectory = serde_json::from_slice(bytes)
        .map_err(|error| format!("Invalid tilemap transfer directory: {error}"))?;
    value.validate()?;
    Ok(value)
}
fn encode_conditional_property_masks(value:&ConditionalPropertyMasks)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode conditional_property_masks: {e}"))}
fn encode_compact_obj_animations(value:&CompactObjAnimations)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode compact_obj_animations: {e}"))}
fn encode_secondary_compact_obj_animations(value:&SecondaryCompactObjAnimations)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode secondary_compact_obj_animations: {e}"))}
fn encode_tertiary_compact_obj_animations(value:&TertiaryCompactObjAnimations)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode tertiary_compact_obj_animations: {e}"))}
fn encode_quaternary_compact_obj_animations(value:&QuaternaryCompactObjAnimations)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode quaternary_compact_obj_animations: {e}"))}
fn encode_quinary_compact_obj_animations(value:&QuinaryCompactObjAnimations)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode quinary_compact_obj_animations: {e}"))}
fn encode_senary_compact_obj_animations(value:&SenaryCompactObjAnimations)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode senary_compact_obj_animations: {e}"))}
fn encode_septenary_compact_obj_animations(value:&SeptenaryCompactObjAnimations)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode septenary_compact_obj_animations: {e}"))}
fn encode_octonary_compact_obj_animations(value:&OctonaryCompactObjAnimations)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode octonary_compact_obj_animations: {e}"))}
fn encode_ui_context_templates(value:&UiContextTemplates)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode ui_context_templates: {e}"))}
fn encode_compact_obj_catalog(value:&CompactObjCatalog)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode compact_obj_catalog: {e}"))}
fn encode_layered_obj_animations(value:&LayeredObjAnimations)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode layered_obj_animations: {e}"))}
fn encode_audio_extended_dispatch(value: &AudioExtendedDispatch) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode audio_extended_dispatch: {e}")) }
fn encode_conditional_item_parameters(value: &ConditionalItemParameters) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode conditional_item_parameters: {e}")) }
fn encode_range_lookup(value: &RangeLookup) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode range_lookup: {e}")) }
fn encode_tilemap_geometry(value: &TilemapGeometry) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode tilemap_geometry: {e}")) }
fn encode_script39_registry_poses(value: &Script39RegistryPoses) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode script39_registry_poses: {e}")) }
fn encode_script39_special_poses(value: &Script39SpecialPoses) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode script39_special_poses: {e}")) }
fn encode_direct_indexed_graphics(value: &DirectIndexedGraphics) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode direct_indexed_graphics: {e}")) }
fn encode_direct_indexed_dictionary(value: &DirectIndexedDictionary) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode direct_indexed_dictionary: {e}")) }
fn encode_context_callback_descriptor(value: &ContextCallbackDescriptor) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode context_callback_descriptor: {e}")) }
fn encode_conditional_language_pair(value: &ConditionalLanguagePair) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode conditional_language_pair: {e}")) }
fn encode_text_reader_registry(value: &TextReaderRegistry) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode text_reader_registry: {e}")) }
fn encode_conditional_substitution_words(value: &ConditionalSubstitutionWords) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode conditional_substitution_words: {e}")) }
fn encode_display_control_tables(value: &DisplayControlTables) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode display_control_tables: {e}")) }
fn encode_compact_primary_alias(value: &CompactPrimaryAlias) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode compact_primary_alias: {e}")) }
fn encode_observed_lz(value: &ObservedLzBlock) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode observed_lz: {e}")) }
fn encode_constructor_template64(value: &ConstructorTemplate64) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode constructor_template64: {e}")) }
fn encode_observed_tilemap(value: &ObservedTilemap) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode observed_tilemap: {e}")) }
fn encode_observed_tilemap_descriptor(value: &ObservedTilemapDescriptor) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode observed_tilemap_descriptor: {e}")) }
fn encode_observed_tilemap_row(value: &ObservedTilemapRow) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode observed_tilemap_row: {e}")) }
fn encode_dma_register_directories(value: &DmaRegisterDirectories) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode dma_register_directories: {e}")) }
fn encode_iwram_memory_helpers(value: &IwramMemoryHelpers) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode iwram_memory_helpers: {e}")) }
fn encode_adjacent_offset_tables(value: &AdjacentOffsetTables) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode adjacent_offset_tables: {e}")) }
fn encode_indexed_records16(value: &IndexedRecords16) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode indexed_records16: {e}")) }
fn encode_indexed_words_3959(value: &IndexedWords3959) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode indexed_words_3959: {e}")) }
fn encode_thumb_switch_tables(value: &ThumbSwitchTables) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode thumb_switch_tables: {e}")) }
fn encode_thumb_pc_literals(value: &ThumbPcLiterals) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode thumb_pc_literals: {e}")) }
fn encode_copied_halfword_lookups(value: &CopiedHalfwordLookups) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode copied_halfword_lookups: {e}")) }
fn encode_indexed_halfwords_39a5(value: &IndexedHalfwords39a5) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode indexed_halfwords_39a5: {e}")) }
fn encode_script_byte_lookup_3ad(value: &ScriptByteLookup3ad) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode script_byte_lookup_3ad: {e}")) }
fn encode_soil_scene_records(value: &SoilSceneRecords) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode soil_scene_records: {e}")) }
fn encode_soil_indirect_records(value: &SoilIndirectRecords) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode soil_indirect_records: {e}")) }
fn encode_soil_indexed_bytes(value: &SoilIndexedBytes) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode soil_indexed_bytes: {e}")) }
fn encode_soil_compact_record(value: &SoilCompactRecord) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode soil_compact_record: {e}")) }
fn encode_soil_scoped_values(value: &SoilScopedValues) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode soil_scoped_values: {e}")) }
fn encode_soil_remaining_rectangles(value: &SoilRemainingRectangles) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode soil_remaining_rectangles: {e}")) }
fn encode_firaga_copied_matrices(value: &FiragaCopiedMatrices) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode firaga_copied_matrices: {e}")) }
fn encode_firaga_compact_cells(value: &FiragaCompactCells) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode firaga_compact_cells: {e}")) }
fn encode_firaga_indexed_obj_bank(value: &FiragaIndexedObjBank) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode firaga_indexed_obj_bank: {e}")) }
fn encode_firaga_compact_obj_bank(value: &FiragaCompactObjBank) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode firaga_compact_obj_bank: {e}")) }
fn encode_firaga_adjacent_compact_obj_bank(value: &FiragaAdjacentCompactObjBank) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode firaga_adjacent_compact_obj_bank: {e}")) }
fn encode_firaga_6c12c8_obj_bank(value: &Firaga6c12c8ObjBank) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode firaga_6c12c8_obj_bank: {e}")) }
fn encode_firaga_transfer_program(value: &FiragaTransferProgram) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode firaga_transfer_program: {e}")) }
fn encode_firaga_palette_rows(value: &FiragaPaletteRows) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode firaga_palette_rows: {e}")) }
fn encode_firaga_stack_initialization(value: &FiragaStackInitialization) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode firaga_stack_initialization: {e}")) }
fn encode_firaga_queued_transfer(value: &FiragaQueuedTransfer) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode firaga_queued_transfer: {e}")) }
fn encode_white_flowers_signed_bytes(value: &WhiteFlowersSignedBytes) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode white_flowers_signed_bytes: {e}")) }
fn encode_white_flowers_isolated_values(value: &WhiteFlowersIsolatedValues) -> Result<Vec<u8>, String> { serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode white_flowers_isolated_values: {e}")) }
fn encode_tilemap_transfer_directory(value: &TilemapTransferDirectory) -> Result<Vec<u8>, String> {
    serde_json::to_vec_pretty(value)
        .map_err(|error| format!("Cannot encode tilemap transfer directory: {error}"))
}
fn encode_ui_raw_transfers(value:&RawTransfers)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode ui_raw_transfers: {e}"))}
fn encode_dynamic_raw_fragments(value:&DynamicRawFragments)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode dynamic_raw_fragments: {e}"))}
fn parse_indexed_graphics(bytes:&[u8])->Result<IndexedGraphics,String> {let value:IndexedGraphics=serde_json::from_slice(bytes).map_err(|e|format!("Invalid indexed_graphics: {e}"))?;value.validate()?;Ok(value)}
fn encode_indexed_graphics(value:&IndexedGraphics)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode indexed_graphics: {e}"))}
fn parse_world_records38(bytes:&[u8])->Result<WorldRecords38,String> {let value:WorldRecords38=serde_json::from_slice(bytes).map_err(|e|format!("Invalid world_records38: {e}"))?;value.validate()?;Ok(value)}
fn encode_world_records38(value:&WorldRecords38)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode world_records38: {e}"))}
fn parse_parameter_records27(bytes:&[u8])->Result<ParameterRecords27,String> {let value:ParameterRecords27=serde_json::from_slice(bytes).map_err(|e|format!("Invalid parameter_records27: {e}"))?;value.validate()?;Ok(value)}
fn encode_parameter_records27(value:&ParameterRecords27)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode parameter_records27: {e}"))}
fn parse_event_records12(bytes:&[u8])->Result<EventRecords12,String> {let value:EventRecords12=serde_json::from_slice(bytes).map_err(|e|format!("Invalid event_records12: {e}"))?;value.validate()?;Ok(value)}
fn encode_event_records12(value:&EventRecords12)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode event_records12: {e}"))}
fn parse_selection_byte_tables(bytes:&[u8])->Result<ByteTables,String> {let value:ByteTables=serde_json::from_slice(bytes).map_err(|e|format!("Invalid selection_byte_tables: {e}"))?;value.validate()?;Ok(value)}
fn encode_selection_byte_tables(value:&ByteTables)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode selection_byte_tables: {e}"))}
fn parse_mission_records70(bytes:&[u8])->Result<Records70,String> {let value:Records70=serde_json::from_slice(bytes).map_err(|e|format!("Invalid mission_records70: {e}"))?;value.validate()?;Ok(value)}
fn encode_mission_records70(value:&Records70)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode mission_records70: {e}"))}
fn parse_conditional_records8(bytes:&[u8])->Result<Records8,String> {let value:Records8=serde_json::from_slice(bytes).map_err(|e|format!("Invalid conditional_records8: {e}"))?;value.validate()?;Ok(value)}
fn encode_conditional_records8(value:&Records8)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode conditional_records8: {e}"))}
fn parse_records4(bytes:&[u8])->Result<Records4,String> {let value:Records4=serde_json::from_slice(bytes).map_err(|e|format!("Invalid records4: {e}"))?;value.validate()?;Ok(value)}
fn encode_records4(value:&Records4)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode records4: {e}"))}
fn parse_metadata28(bytes:&[u8])->Result<Metadata28,String> {let value:Metadata28=serde_json::from_slice(bytes).map_err(|e|format!("Invalid metadata28: {e}"))?;value.validate()?;Ok(value)}
fn encode_metadata28(value:&Metadata28)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode metadata28: {e}"))}
fn parse_encounter_coordinates(bytes:&[u8])->Result<EncounterCoordinates,String> {let value:EncounterCoordinates=serde_json::from_slice(bytes).map_err(|e|format!("Invalid coordinates: {e}"))?;value.validate()?;Ok(value)}
fn encode_encounter_coordinates(value:&EncounterCoordinates)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode coordinates: {e}"))}
fn parse_encounter_unit_templates(bytes:&[u8])->Result<EncounterUnitTemplates,String> {
    let value:EncounterUnitTemplates=serde_json::from_slice(bytes).map_err(|e|format!("Invalid encounter_unit_templates: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_encounter_unit_templates(value:&EncounterUnitTemplates)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode encounter_unit_templates: {e}"))}
fn parse_encounter_headers(bytes:&[u8])->Result<EncounterHeaders,String> {
    let value:EncounterHeaders=serde_json::from_slice(bytes).map_err(|e|format!("Invalid encounter_headers: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_encounter_headers(value:&EncounterHeaders)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode encounter_headers: {e}"))}
fn parse_world_roads(bytes:&[u8])->Result<WorldRoads,String> {
    let value:WorldRoads=serde_json::from_slice(bytes).map_err(|e|format!("Invalid world_roads: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_world_roads(value:&WorldRoads)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode world_roads: {e}"))}
fn parse_world_nodes(bytes:&[u8])->Result<WorldNodes,String> {
    let value:WorldNodes=serde_json::from_slice(bytes).map_err(|e|format!("Invalid world_nodes: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_world_nodes(value:&WorldNodes)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode world_nodes: {e}"))}
fn parse_word_task_obj_animations(bytes:&[u8])->Result<WordTaskObjAnimations,String> {
    let value:WordTaskObjAnimations=serde_json::from_slice(bytes).map_err(|e|format!("Invalid word_task_obj_animations: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_word_task_obj_animations(value:&WordTaskObjAnimations)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode word_task_obj_animations: {e}"))}
fn parse_map_raster_palettes(bytes:&[u8])->Result<MapRasterPalettes,String> {
    let value:MapRasterPalettes=serde_json::from_slice(bytes).map_err(|e|format!("Invalid map_raster_palettes: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_map_raster_palettes(value:&MapRasterPalettes)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode map_raster_palettes: {e}"))}
fn parse_auxiliary_commands(bytes:&[u8])->Result<AuxiliaryCommands,String> {
    let value:AuxiliaryCommands=serde_json::from_slice(bytes).map_err(|e|format!("Invalid auxiliary_commands: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_auxiliary_commands(value:&AuxiliaryCommands)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode auxiliary_commands: {e}"))}
fn parse_auxiliary_archive(bytes:&[u8])->Result<AuxiliaryArchive,String> {
    let value:AuxiliaryArchive=serde_json::from_slice(bytes).map_err(|e|format!("Invalid auxiliary_archive: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_auxiliary_archive(value:&AuxiliaryArchive)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode auxiliary_archive: {e}"))}

fn parse_item_links(bytes:&[u8])->Result<ItemLinks,String> {
    let value:ItemLinks=serde_json::from_slice(bytes).map_err(|e|format!("Invalid item links: {e}"))?;
    value.validate()?;Ok(value)
}
fn encode_item_links(value:&ItemLinks)->Result<Vec<u8>,String> {serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode item links: {e}"))}

fn parse_items(bytes: &[u8]) -> Result<Items, String> {
    let value: Items = serde_json::from_slice(bytes).map_err(|e|format!("Invalid item records: {e}"))?;
    value.validate()?;
    Ok(value)
}
fn encode_items(value: &Items) -> Result<Vec<u8>,String> {
    serde_json::to_vec_pretty(value).map_err(|e|format!("Cannot encode item records: {e}"))
}

fn parse_ui_graphics(bytes: &[u8]) -> Result<UiGraphics, String> {
    let value: UiGraphics = serde_json::from_slice(bytes).map_err(|e| format!("Invalid UI custom graphics: {e}"))?;
    value.validate()?;
    Ok(value)
}
fn encode_ui_graphics(value: &UiGraphics) -> Result<Vec<u8>, String> {
    serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode UI custom graphics: {e}"))
}

fn parse_ui_palettes(bytes: &[u8]) -> Result<UiPalettes, String> {
    let value: UiPalettes = serde_json::from_slice(bytes).map_err(|e| format!("Invalid UI raw palettes: {e}"))?;
    value.validate()?;
    Ok(value)
}
fn encode_ui_palettes(value: &UiPalettes) -> Result<Vec<u8>, String> {
    serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode UI raw palettes: {e}"))
}

fn parse_obj_graphics(bytes: &[u8]) -> Result<ObjGraphics, String> {
    let value: ObjGraphics = serde_json::from_slice(bytes).map_err(|e| format!("Invalid OBJ custom graphics: {e}"))?;
    value.validate()?;
    Ok(value)
}
fn encode_obj_graphics(value: &ObjGraphics) -> Result<Vec<u8>, String> {
    serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode OBJ custom graphics: {e}"))
}

fn parse_obj_animations(bytes: &[u8]) -> Result<ObjAnimationBanks, String> {
    let value: ObjAnimationBanks = serde_json::from_slice(bytes).map_err(|e| format!("Invalid OBJ animation banks: {e}"))?;
    value.validate()?; Ok(value)
}
fn encode_obj_animations(value: &ObjAnimationBanks) -> Result<Vec<u8>, String> {
    value.validate()?; serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode OBJ animation banks: {e}"))
}

fn parse_obj_lists(bytes: &[u8]) -> Result<ObjLists, String> {
    let value: ObjLists = serde_json::from_slice(bytes).map_err(|e| format!("Invalid OBJ static lists: {e}"))?;
    value.validate()?;
    Ok(value)
}
fn encode_obj_lists(value: &ObjLists) -> Result<Vec<u8>, String> {
    value.validate()?;
    serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode OBJ static lists: {e}"))
}

fn parse_font_bank(bytes: &[u8]) -> Result<FontBank, String> {
    let value: FontBank = serde_json::from_slice(bytes).map_err(|e| format!("Invalid font-bank: {e}"))?;
    value.validate()?;
    Ok(value)
}
fn encode_font_bank(value: &FontBank) -> Result<Vec<u8>, String> {
    value.validate()?;
    serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode font-bank: {e}"))
}

fn parse_name_keyboard(bytes: &[u8]) -> Result<Keyboard, String> {
    let value: Keyboard = serde_json::from_slice(bytes).map_err(|e| format!("Invalid name-keyboard: {e}"))?;
    value.validate()?;
    Ok(value)
}
fn encode_name_keyboard(value: &Keyboard) -> Result<Vec<u8>, String> {
    value.validate()?;
    serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode name-keyboard: {e}"))
}

fn parse_text_catalogs(bytes: &[u8]) -> Result<TextCatalogs, String> {
    let value: TextCatalogs = serde_json::from_slice(bytes).map_err(|e| format!("Invalid text catalogs: {e}"))?;
    value.validate()?; Ok(value)
}
fn encode_text_catalogs(value: &TextCatalogs) -> Result<Vec<u8>, String> {
    value.validate()?; serde_json::to_vec_pretty(value).map_err(|e| format!("Cannot encode text catalogs: {e}"))
}

pub fn verify(path: &Path, source: &Extraction) -> Result<ObjDimensions, String> {
    let dataset = read_dataset(path)?;
    source.validate_files(dataset.files())?;
    Ok(dataset.dimensions)
}

struct Dataset {
    manifest: Manifest,
    dimensions: ObjDimensions,
    obj_bytes: Vec<u8>,
    background: Descriptors,
    bg_bytes: Vec<u8>,
    palettes: Palettes,
    palette_bytes: Vec<u8>,
    alternate_palettes: AlternatePalettes,
    alternate_palette_bytes: Vec<u8>,
    packet_programs: PacketPrograms,
    packet_program_bytes: Vec<u8>,
    main_graphics: Option<Graphics>,
    main_graphic_bytes: Option<Vec<u8>>,
    transfers: Option<Transfers>,
    transfer_bytes: Option<Vec<u8>>,
    short_texts: Option<ShortTexts>,
    short_text_bytes: Option<Vec<u8>>,
    font_bank: Option<FontBank>,
    font_bank_bytes: Option<Vec<u8>>,
    name_keyboard: Option<Keyboard>,
    name_keyboard_bytes: Option<Vec<u8>>,
    obj_lists: Option<ObjLists>,
    obj_list_bytes: Option<Vec<u8>>,
    obj_animations: Option<ObjAnimationBanks>,
    obj_animation_bytes: Option<Vec<u8>>,
    obj_graphics: Option<ObjGraphics>,
    obj_graphic_bytes: Option<Vec<u8>>,
    ui_palettes: Option<UiPalettes>,
    ui_palette_bytes: Option<Vec<u8>>,
    ui_graphics: Option<UiGraphics>,
    ui_graphic_bytes: Option<Vec<u8>>,
    items: Option<Items>,
    item_bytes: Option<Vec<u8>>,
    item_links: Option<ItemLinks>,
    metadata16: Option<Metadata16>,
    metadata52: Option<Metadata52>,
    metadata4: Option<Metadata4>,
    metadata2: Option<Metadata2>,
    default48: Option<Default48>,
    constructor_alternates: Option<ConstructorAlternates>,
    metadata14: Option<Metadata14>,
    metadata12: Option<Metadata12>,
    global_pair_flags: Option<GlobalPairFlags>,
    evaluation_parameters: Option<EvaluationParameters>,
    progression_rewards: Option<ProgressionRewards>,
    progression_gates: Option<ProgressionGates>,
    progression_selection_gates: Option<ProgressionSelectionGates>,
    aggregate_flag_keys: Option<AggregateFlagKeys>,
    trade_parameters: Option<TradeParameters>,
    item_effect_parameters: Option<ItemEffectParameters>,
    audio_directory: Option<AudioDirectory>,
    audio_tones: Option<AudioTones>,
    audio_sequences: Option<AudioSequences>,
    audio_driver: Option<AudioDriver>,
    palette_effect_dispatch: Option<PaletteEffectDispatch>,
    palette_programs: Option<PalettePrograms>,
    blend_programs: Option<BlendPrograms>,
    task_descriptors: Option<TaskDescriptors>,
    effect_event_directories: Option<EffectEventDirectories>,
    script_commands: Option<ScriptCommands>,
    script_archive: Option<ScriptArchive>,
    script_text: Option<ScriptText>,
    script_coordinates: Option<ScriptCoordinates>,
    ui_choice_lists: Option<UiChoiceLists>,
    unit_obj_initial_pose: Option<UnitObjInitialPose>,
    color_mode_palettes: Option<ColorModePalettes>,
    unit_obj_equipment: Option<UnitObjEquipment>,
    unit_obj_normal_battle: Option<UnitObjNormalBattle>,
    unit_obj_alternate_battle: Option<UnitObjAlternateBattle>,
    unit_obj_script_special_normal: Option<UnitObjScriptSpecialNormal>,
    unit_obj_script_special_alternate: Option<UnitObjScriptSpecialAlternate>,
    unit_obj_script_override: Option<UnitObjScriptOverride>,
    unit_obj_script_registry_special: Option<UnitObjScriptRegistrySpecial>,
    unit_obj_script_registry_generic: Option<UnitObjScriptRegistryGeneric>,
    unit_obj_property_words: Option<UnitObjPropertyWords>,
    unit_obj_byte_property_words: Option<UnitObjBytePropertyWords>,
    unit_obj_ffff_reader_fields: Option<UnitObjFfffReaderFields>,
    slot_job_lookup: Option<SlotJobLookup>,
    observed_task_parameters: Option<ObservedTaskParameters>,
    constructor_obj_animation: Option<ConstructorObjAnimation>,
    task_cycle_deltas: Option<TaskCycleDeltas>,
    word_task_obj_animations: Option<WordTaskObjAnimations>,
    world_nodes: Option<WorldNodes>,
    world_roads: Option<WorldRoads>,
    encounter_headers: Option<EncounterHeaders>,
    encounter_unit_templates: Option<EncounterUnitTemplates>,
    encounter_coordinates: Option<EncounterCoordinates>,
    metadata28: Option<Metadata28>,
    records4: Option<Records4>,
    conditional_records8: Option<Records8>,
    mission_records70: Option<Records70>,
    selection_byte_tables: Option<ByteTables>,
    event_records12: Option<EventRecords12>,
    parameter_records27: Option<ParameterRecords27>,
    world_records38: Option<WorldRecords38>,
    indexed_graphics: Option<IndexedGraphics>,
    ui_raw_transfers: Option<RawTransfers>,
    dynamic_raw_fragments: Option<DynamicRawFragments>,
    conditional_four_byte_lookup: Option<ConditionalFourByteLookup>,
    conditional_packed_lookup: Option<ConditionalPackedLookup>,
    conditional_descriptor_banks: Option<ConditionalDescriptorBanks>,
    conditional_descriptor_bank_zero: Option<ConditionalDescriptorBankZero>,
    conditional_property_masks: Option<ConditionalPropertyMasks>,
    compact_obj_animations: Option<CompactObjAnimations>,
    secondary_compact_obj_animations: Option<SecondaryCompactObjAnimations>,
    tertiary_compact_obj_animations: Option<TertiaryCompactObjAnimations>,
    quaternary_compact_obj_animations: Option<QuaternaryCompactObjAnimations>,
    quinary_compact_obj_animations: Option<QuinaryCompactObjAnimations>,
    senary_compact_obj_animations: Option<SenaryCompactObjAnimations>,
    septenary_compact_obj_animations: Option<SeptenaryCompactObjAnimations>,
    octonary_compact_obj_animations: Option<OctonaryCompactObjAnimations>,
    ui_context_templates: Option<UiContextTemplates>,
    compact_obj_catalog: Option<CompactObjCatalog>,
    layered_obj_animations: Option<LayeredObjAnimations>,
    audio_extended_dispatch: Option<AudioExtendedDispatch>,
    conditional_item_parameters: Option<ConditionalItemParameters>,
    range_lookup: Option<RangeLookup>,
    tilemap_geometry: Option<TilemapGeometry>,
    script39_registry_poses: Option<Script39RegistryPoses>,
    script39_special_poses: Option<Script39SpecialPoses>,
    direct_indexed_graphics: Option<DirectIndexedGraphics>,
    direct_indexed_dictionary: Option<DirectIndexedDictionary>,
    context_callback_descriptor: Option<ContextCallbackDescriptor>,
    conditional_language_pair: Option<ConditionalLanguagePair>,
    text_reader_registry: Option<TextReaderRegistry>,
    conditional_substitution_words: Option<ConditionalSubstitutionWords>,
    display_control_tables: Option<DisplayControlTables>,
    compact_primary_alias: Option<CompactPrimaryAlias>,
    observed_lz: Option<ObservedLzBlock>,
    constructor_template64: Option<ConstructorTemplate64>,
    observed_tilemap: Option<ObservedTilemap>,
    observed_tilemap_descriptor: Option<ObservedTilemapDescriptor>,
    observed_tilemap_row: Option<ObservedTilemapRow>,
    dma_register_directories: Option<DmaRegisterDirectories>,
    iwram_memory_helpers: Option<IwramMemoryHelpers>,
    adjacent_offset_tables: Option<AdjacentOffsetTables>,
    indexed_records16: Option<IndexedRecords16>,
    indexed_words_3959: Option<IndexedWords3959>,
    thumb_switch_tables: Option<ThumbSwitchTables>,
    thumb_pc_literals: Option<ThumbPcLiterals>,
    copied_halfword_lookups: Option<CopiedHalfwordLookups>,
    indexed_halfwords_39a5: Option<IndexedHalfwords39a5>,
    script_byte_lookup_3ad: Option<ScriptByteLookup3ad>,
    soil_scene_records: Option<SoilSceneRecords>,
    soil_indirect_records: Option<SoilIndirectRecords>,
    soil_indexed_bytes: Option<SoilIndexedBytes>,
    soil_compact_record: Option<SoilCompactRecord>,
    soil_scoped_values: Option<SoilScopedValues>,
    soil_remaining_rectangles: Option<SoilRemainingRectangles>,
    firaga_copied_matrices: Option<FiragaCopiedMatrices>,
    firaga_compact_cells: Option<FiragaCompactCells>,
    firaga_indexed_obj_bank: Option<FiragaIndexedObjBank>,
    firaga_compact_obj_bank: Option<FiragaCompactObjBank>,
    firaga_adjacent_compact_obj_bank: Option<FiragaAdjacentCompactObjBank>,
    firaga_6c12c8_obj_bank: Option<Firaga6c12c8ObjBank>,
    firaga_transfer_program: Option<FiragaTransferProgram>,
    firaga_palette_rows: Option<FiragaPaletteRows>,
    firaga_stack_initialization: Option<FiragaStackInitialization>,
    firaga_queued_transfer: Option<FiragaQueuedTransfer>,
    white_flowers_signed_bytes: Option<WhiteFlowersSignedBytes>,
    white_flowers_isolated_values: Option<WhiteFlowersIsolatedValues>,
    tilemap_transfer_directory: Option<TilemapTransferDirectory>,
    indexed_tilemap_controls: Option<IndexedTilemapControls>,
    map_raster_palettes: Option<MapRasterPalettes>,
    auxiliary_commands: Option<AuxiliaryCommands>,
    auxiliary_archive: Option<AuxiliaryArchive>,
    metadata16_bytes: Option<Vec<u8>>,
    metadata52_bytes: Option<Vec<u8>>,
    metadata4_bytes: Option<Vec<u8>>,
    metadata2_bytes: Option<Vec<u8>>,
    default48_bytes: Option<Vec<u8>>,
    constructor_alternates_bytes: Option<Vec<u8>>,
    metadata14_bytes: Option<Vec<u8>>,
    metadata12_bytes: Option<Vec<u8>>,
    global_pair_flags_bytes: Option<Vec<u8>>,
    evaluation_parameters_bytes: Option<Vec<u8>>,
    progression_rewards_bytes: Option<Vec<u8>>,
    progression_gates_bytes: Option<Vec<u8>>,
    progression_selection_gates_bytes: Option<Vec<u8>>,
    aggregate_flag_keys_bytes: Option<Vec<u8>>,
    trade_parameters_bytes: Option<Vec<u8>>,
    item_effect_parameters_bytes: Option<Vec<u8>>,
    audio_directory_bytes: Option<Vec<u8>>,
    audio_tones_bytes: Option<Vec<u8>>,
    audio_sequences_bytes: Option<Vec<u8>>,
    audio_driver_bytes: Option<Vec<u8>>,
    palette_effect_dispatch_bytes: Option<Vec<u8>>,
    palette_programs_bytes: Option<Vec<u8>>,
    blend_programs_bytes: Option<Vec<u8>>,
    task_descriptors_bytes: Option<Vec<u8>>,
    effect_event_directories_bytes: Option<Vec<u8>>,
    script_commands_bytes: Option<Vec<u8>>,
    script_archive_bytes: Option<Vec<u8>>,
    script_text_bytes: Option<Vec<u8>>,
    script_coordinates_bytes: Option<Vec<u8>>,
    ui_choice_lists_bytes: Option<Vec<u8>>,
    unit_obj_initial_pose_bytes: Option<Vec<u8>>,
    color_mode_palettes_bytes: Option<Vec<u8>>,
    unit_obj_equipment_bytes: Option<Vec<u8>>,
    unit_obj_normal_battle_bytes: Option<Vec<u8>>,
    unit_obj_alternate_battle_bytes: Option<Vec<u8>>,
    unit_obj_script_special_normal_bytes: Option<Vec<u8>>,
    unit_obj_script_special_alternate_bytes: Option<Vec<u8>>,
    unit_obj_script_override_bytes: Option<Vec<u8>>,
    unit_obj_script_registry_special_bytes: Option<Vec<u8>>,
    unit_obj_script_registry_generic_bytes: Option<Vec<u8>>,
    unit_obj_property_words_bytes: Option<Vec<u8>>,
    unit_obj_byte_property_words_bytes: Option<Vec<u8>>,
    unit_obj_ffff_reader_fields_bytes: Option<Vec<u8>>,
    slot_job_lookup_bytes: Option<Vec<u8>>,
    observed_task_parameters_bytes: Option<Vec<u8>>,
    constructor_obj_animation_bytes: Option<Vec<u8>>,
    task_cycle_deltas_bytes: Option<Vec<u8>>,
    word_task_obj_animations_bytes: Option<Vec<u8>>,
    world_nodes_bytes: Option<Vec<u8>>,
    world_roads_bytes: Option<Vec<u8>>,
    encounter_headers_bytes: Option<Vec<u8>>,
    encounter_unit_templates_bytes: Option<Vec<u8>>,
    encounter_coordinates_bytes: Option<Vec<u8>>,
    metadata28_bytes: Option<Vec<u8>>,
    records4_bytes: Option<Vec<u8>>,
    conditional_records8_bytes: Option<Vec<u8>>,
    mission_records70_bytes: Option<Vec<u8>>,
    selection_byte_tables_bytes: Option<Vec<u8>>,
    event_records12_bytes: Option<Vec<u8>>,
    parameter_records27_bytes: Option<Vec<u8>>,
    world_records38_bytes: Option<Vec<u8>>,
    indexed_graphics_bytes: Option<Vec<u8>>,
    ui_raw_transfers_bytes: Option<Vec<u8>>,
    dynamic_raw_fragments_bytes: Option<Vec<u8>>,
    conditional_four_byte_lookup_bytes: Option<Vec<u8>>,
    conditional_packed_lookup_bytes: Option<Vec<u8>>,
    conditional_descriptor_banks_bytes: Option<Vec<u8>>,
    conditional_descriptor_bank_zero_bytes: Option<Vec<u8>>,
    conditional_property_masks_bytes: Option<Vec<u8>>,
    compact_obj_animations_bytes: Option<Vec<u8>>,
    secondary_compact_obj_animations_bytes: Option<Vec<u8>>,
    tertiary_compact_obj_animations_bytes: Option<Vec<u8>>,
    quaternary_compact_obj_animations_bytes: Option<Vec<u8>>,
    quinary_compact_obj_animations_bytes: Option<Vec<u8>>,
    senary_compact_obj_animations_bytes: Option<Vec<u8>>,
    septenary_compact_obj_animations_bytes: Option<Vec<u8>>,
    octonary_compact_obj_animations_bytes: Option<Vec<u8>>,
    ui_context_templates_bytes: Option<Vec<u8>>,
    compact_obj_catalog_bytes: Option<Vec<u8>>,
    layered_obj_animations_bytes: Option<Vec<u8>>,
    audio_extended_dispatch_bytes: Option<Vec<u8>>,
    conditional_item_parameters_bytes: Option<Vec<u8>>,
    range_lookup_bytes: Option<Vec<u8>>,
    tilemap_geometry_bytes: Option<Vec<u8>>,
    script39_registry_poses_bytes: Option<Vec<u8>>,
    script39_special_poses_bytes: Option<Vec<u8>>,
    direct_indexed_graphics_bytes: Option<Vec<u8>>,
    direct_indexed_dictionary_bytes: Option<Vec<u8>>,
    context_callback_descriptor_bytes: Option<Vec<u8>>,
    conditional_language_pair_bytes: Option<Vec<u8>>,
    text_reader_registry_bytes: Option<Vec<u8>>,
    conditional_substitution_words_bytes: Option<Vec<u8>>,
    display_control_tables_bytes: Option<Vec<u8>>,
    compact_primary_alias_bytes: Option<Vec<u8>>,
    observed_lz_bytes: Option<Vec<u8>>,
    constructor_template64_bytes: Option<Vec<u8>>,
    observed_tilemap_bytes: Option<Vec<u8>>,
    observed_tilemap_descriptor_bytes: Option<Vec<u8>>,
    observed_tilemap_row_bytes: Option<Vec<u8>>,
    dma_register_directories_bytes: Option<Vec<u8>>,
    iwram_memory_helpers_bytes: Option<Vec<u8>>,
    adjacent_offset_tables_bytes: Option<Vec<u8>>,
    indexed_records16_bytes: Option<Vec<u8>>,
    indexed_words_3959_bytes: Option<Vec<u8>>,
    thumb_switch_tables_bytes: Option<Vec<u8>>,
    thumb_pc_literals_bytes: Option<Vec<u8>>,
    copied_halfword_lookups_bytes: Option<Vec<u8>>,
    indexed_halfwords_39a5_bytes: Option<Vec<u8>>,
    script_byte_lookup_3ad_bytes: Option<Vec<u8>>,
    soil_scene_records_bytes: Option<Vec<u8>>,
    soil_indirect_records_bytes: Option<Vec<u8>>,
    soil_indexed_bytes_bytes: Option<Vec<u8>>,
    soil_compact_record_bytes: Option<Vec<u8>>,
    soil_scoped_values_bytes: Option<Vec<u8>>,
    soil_remaining_rectangles_bytes: Option<Vec<u8>>,
    firaga_copied_matrices_bytes: Option<Vec<u8>>,
    firaga_compact_cells_bytes: Option<Vec<u8>>,
    firaga_indexed_obj_bank_bytes: Option<Vec<u8>>,
    firaga_compact_obj_bank_bytes: Option<Vec<u8>>,
    firaga_adjacent_compact_obj_bank_bytes: Option<Vec<u8>>,
    firaga_6c12c8_obj_bank_bytes: Option<Vec<u8>>,
    firaga_transfer_program_bytes: Option<Vec<u8>>,
    firaga_palette_rows_bytes: Option<Vec<u8>>,
    firaga_stack_initialization_bytes: Option<Vec<u8>>,
    firaga_queued_transfer_bytes: Option<Vec<u8>>,
    white_flowers_signed_bytes_bytes: Option<Vec<u8>>,
    white_flowers_isolated_values_bytes: Option<Vec<u8>>,
    tilemap_transfer_directory_bytes: Option<Vec<u8>>,
    indexed_tilemap_controls_bytes: Option<Vec<u8>>,
    tilemap_stream_bank_bytes: Option<Vec<u8>>,
    tilemap_transfer_lz77_bytes: Option<Vec<u8>>,
    tilemap_type3_bytes: Option<Vec<u8>>,
    tilemap_type2_bytes: Option<Vec<u8>>,
    tilemap_direct_bytes: Option<Vec<u8>>,
    compact_cell_bank_bytes: Option<Vec<u8>>,
    background_effect_graphics_bytes: Option<Vec<u8>>,
    localized_obj_animation_banks_bytes: Option<Vec<u8>>,
    background_screen_banks_bytes: Option<Vec<u8>>,
    physical_audio_banks_bytes: Option<Vec<u8>>,
    physical_compact_obj_region_bytes: Option<Vec<u8>>,
    screen_update_table_bytes: Option<Vec<u8>>,
    counted_effect_table_bytes: Option<Vec<u8>>,
    grouped_selection_table_bytes: Option<Vec<u8>>,
    fixed_screen_map_bytes: Option<Vec<u8>>,
    localized_layout_table_bytes: Option<Vec<u8>>,
    direct_rectangle_directory_bytes: Option<Vec<u8>>,
    indexed_ui_tilemaps_bytes: Option<Vec<u8>>,
    map_height_digits_bytes: Option<Vec<u8>>,
    queued_ui_maps_bytes: Option<Vec<u8>>,
    physical_unit_obj_bank_bytes: Option<Vec<u8>>,
    screen_palette_bank_bytes: Option<Vec<u8>>,
    indexed_tile_attributes_bytes: Option<Vec<u8>>,
    screen_curve_bank_bytes: Option<Vec<u8>>,
    full_screen_map_bytes: Option<Vec<u8>>,
    save_crc32_table_bytes: Option<Vec<u8>>,
    screen_effect_motion_bytes: Option<Vec<u8>>,
    localized_inline_ui_bytes: Option<Vec<u8>>,
    direct_rectangle_bank_bytes: Option<Vec<u8>>,
    queued_matrix_sources_bytes: Option<Vec<u8>>,
    menu_selection_banks_bytes: Option<Vec<u8>>,
    flash_and_division_tables_bytes: Option<Vec<u8>>,
    indexed_pair_membership_tables_bytes: Option<Vec<u8>>,
    map_raster_palettes_bytes: Option<Vec<u8>>,
    auxiliary_commands_bytes: Option<Vec<u8>>,
    auxiliary_archive_bytes: Option<Vec<u8>>,
    item_link_bytes: Option<Vec<u8>>,
    text_catalogs: Option<TextCatalogs>,
    text_catalog_bytes: Option<Vec<u8>>,
}

impl Dataset {
    fn files(&self) -> BaseFiles<'_> {
        BaseFiles {
            manifest: &self.manifest,
            dimensions: (&self.dimensions, &self.obj_bytes),
            background: Some((&self.background, &self.bg_bytes)),
            palettes: Some((&self.palettes, &self.palette_bytes)),
            alternate_palettes: Some((&self.alternate_palettes, &self.alternate_palette_bytes)),
            packet_programs: Some((&self.packet_programs, &self.packet_program_bytes)),
            main_graphics: self.main_graphics.as_ref().zip(self.main_graphic_bytes.as_deref()),
            transfers: self.transfers.as_ref().zip(self.transfer_bytes.as_deref()),
            short_texts: self.short_texts.as_ref().zip(self.short_text_bytes.as_deref()),
            font_bank: self.font_bank.as_ref().zip(self.font_bank_bytes.as_deref()),
            name_keyboard: self.name_keyboard.as_ref().zip(self.name_keyboard_bytes.as_deref()),
            obj_lists: self.obj_lists.as_ref().zip(self.obj_list_bytes.as_deref()),
            obj_animations: self.obj_animations.as_ref().zip(self.obj_animation_bytes.as_deref()),
            obj_graphics: self.obj_graphics.as_ref().zip(self.obj_graphic_bytes.as_deref()),
            ui_palettes: self.ui_palettes.as_ref().zip(self.ui_palette_bytes.as_deref()),
            ui_graphics: self.ui_graphics.as_ref().zip(self.ui_graphic_bytes.as_deref()),
            items: self.items.as_ref().zip(self.item_bytes.as_deref()),
            item_links: self.item_links.as_ref().zip(self.item_link_bytes.as_deref()),
            metadata16: self.metadata16.as_ref().zip(self.metadata16_bytes.as_deref()),
            metadata52: self.metadata52.as_ref().zip(self.metadata52_bytes.as_deref()),
            metadata4: self.metadata4.as_ref().zip(self.metadata4_bytes.as_deref()),
            metadata2: self.metadata2.as_ref().zip(self.metadata2_bytes.as_deref()),
            default48: self.default48.as_ref().zip(self.default48_bytes.as_deref()),
            constructor_alternates: self.constructor_alternates.as_ref().zip(self.constructor_alternates_bytes.as_deref()),
            metadata14: self.metadata14.as_ref().zip(self.metadata14_bytes.as_deref()),
            metadata12: self.metadata12.as_ref().zip(self.metadata12_bytes.as_deref()),
            global_pair_flags: self.global_pair_flags.as_ref().zip(self.global_pair_flags_bytes.as_deref()),
            evaluation_parameters: self.evaluation_parameters.as_ref().zip(self.evaluation_parameters_bytes.as_deref()),
            progression_rewards: self.progression_rewards.as_ref().zip(self.progression_rewards_bytes.as_deref()),
            progression_gates: self.progression_gates.as_ref().zip(self.progression_gates_bytes.as_deref()),
            progression_selection_gates: self.progression_selection_gates.as_ref().zip(self.progression_selection_gates_bytes.as_deref()),
            aggregate_flag_keys: self.aggregate_flag_keys.as_ref().zip(self.aggregate_flag_keys_bytes.as_deref()),
            trade_parameters: self.trade_parameters.as_ref().zip(self.trade_parameters_bytes.as_deref()),
            item_effect_parameters: self.item_effect_parameters.as_ref().zip(self.item_effect_parameters_bytes.as_deref()),
            audio_directory: self.audio_directory.as_ref().zip(self.audio_directory_bytes.as_deref()),
            audio_tones: self.audio_tones.as_ref().zip(self.audio_tones_bytes.as_deref()),
            audio_sequences: self.audio_sequences.as_ref().zip(self.audio_sequences_bytes.as_deref()),
            audio_driver: self.audio_driver.as_ref().zip(self.audio_driver_bytes.as_deref()),
            palette_effect_dispatch: self.palette_effect_dispatch.as_ref().zip(self.palette_effect_dispatch_bytes.as_deref()),
            palette_programs: self.palette_programs.as_ref().zip(self.palette_programs_bytes.as_deref()),
            blend_programs: self.blend_programs.as_ref().zip(self.blend_programs_bytes.as_deref()),
            task_descriptors: self.task_descriptors.as_ref().zip(self.task_descriptors_bytes.as_deref()),
            effect_event_directories: self.effect_event_directories.as_ref().zip(self.effect_event_directories_bytes.as_deref()),
            script_commands: self.script_commands.as_ref().zip(self.script_commands_bytes.as_deref()),
            script_archive: self.script_archive.as_ref().zip(self.script_archive_bytes.as_deref()),
            script_text: self.script_text.as_ref().zip(self.script_text_bytes.as_deref()),
            script_coordinates: self.script_coordinates.as_ref().zip(self.script_coordinates_bytes.as_deref()),
            ui_choice_lists: self.ui_choice_lists.as_ref().zip(self.ui_choice_lists_bytes.as_deref()),
            unit_obj_initial_pose: self.unit_obj_initial_pose.as_ref().zip(self.unit_obj_initial_pose_bytes.as_deref()),
            color_mode_palettes: self.color_mode_palettes.as_ref().zip(self.color_mode_palettes_bytes.as_deref()),
            unit_obj_equipment: self.unit_obj_equipment.as_ref().zip(self.unit_obj_equipment_bytes.as_deref()),
            unit_obj_normal_battle: self.unit_obj_normal_battle.as_ref().zip(self.unit_obj_normal_battle_bytes.as_deref()),
            unit_obj_alternate_battle: self.unit_obj_alternate_battle.as_ref().zip(self.unit_obj_alternate_battle_bytes.as_deref()),
            unit_obj_script_special_normal: self.unit_obj_script_special_normal.as_ref().zip(self.unit_obj_script_special_normal_bytes.as_deref()),
            unit_obj_script_special_alternate: self.unit_obj_script_special_alternate.as_ref().zip(self.unit_obj_script_special_alternate_bytes.as_deref()),
            unit_obj_script_override: self.unit_obj_script_override.as_ref().zip(self.unit_obj_script_override_bytes.as_deref()),
            unit_obj_script_registry_special: self.unit_obj_script_registry_special.as_ref().zip(self.unit_obj_script_registry_special_bytes.as_deref()),
            unit_obj_script_registry_generic: self.unit_obj_script_registry_generic.as_ref().zip(self.unit_obj_script_registry_generic_bytes.as_deref()),
            unit_obj_property_words: self.unit_obj_property_words.as_ref().zip(self.unit_obj_property_words_bytes.as_deref()),
            unit_obj_byte_property_words: self.unit_obj_byte_property_words.as_ref().zip(self.unit_obj_byte_property_words_bytes.as_deref()),
            unit_obj_ffff_reader_fields: self.unit_obj_ffff_reader_fields.as_ref().zip(self.unit_obj_ffff_reader_fields_bytes.as_deref()),
            slot_job_lookup: self.slot_job_lookup.as_ref().zip(self.slot_job_lookup_bytes.as_deref()),
            observed_task_parameters: self.observed_task_parameters.as_ref().zip(self.observed_task_parameters_bytes.as_deref()),
            constructor_obj_animation: self.constructor_obj_animation.as_ref().zip(self.constructor_obj_animation_bytes.as_deref()),
            task_cycle_deltas: self.task_cycle_deltas.as_ref().zip(self.task_cycle_deltas_bytes.as_deref()),
            word_task_obj_animations: self.word_task_obj_animations.as_ref().zip(self.word_task_obj_animations_bytes.as_deref()),
            world_nodes: self.world_nodes.as_ref().zip(self.world_nodes_bytes.as_deref()),
            world_roads: self.world_roads.as_ref().zip(self.world_roads_bytes.as_deref()),
            encounter_headers: self.encounter_headers.as_ref().zip(self.encounter_headers_bytes.as_deref()),
            encounter_unit_templates: self.encounter_unit_templates.as_ref().zip(self.encounter_unit_templates_bytes.as_deref()),
            encounter_coordinates: self.encounter_coordinates.as_ref().zip(self.encounter_coordinates_bytes.as_deref()),
            metadata28: self.metadata28.as_ref().zip(self.metadata28_bytes.as_deref()),
            records4: self.records4.as_ref().zip(self.records4_bytes.as_deref()),
            conditional_records8: self.conditional_records8.as_ref().zip(self.conditional_records8_bytes.as_deref()),
            mission_records70: self.mission_records70.as_ref().zip(self.mission_records70_bytes.as_deref()),
            selection_byte_tables: self.selection_byte_tables.as_ref().zip(self.selection_byte_tables_bytes.as_deref()),
            event_records12: self.event_records12.as_ref().zip(self.event_records12_bytes.as_deref()),
            parameter_records27: self.parameter_records27.as_ref().zip(self.parameter_records27_bytes.as_deref()),
            world_records38: self.world_records38.as_ref().zip(self.world_records38_bytes.as_deref()),
            indexed_graphics: self.indexed_graphics.as_ref().zip(self.indexed_graphics_bytes.as_deref()),
            ui_raw_transfers: self.ui_raw_transfers.as_ref().zip(self.ui_raw_transfers_bytes.as_deref()),
            dynamic_raw_fragments: self.dynamic_raw_fragments.as_ref().zip(self.dynamic_raw_fragments_bytes.as_deref()),
            conditional_four_byte_lookup: self.conditional_four_byte_lookup.as_ref().zip(self.conditional_four_byte_lookup_bytes.as_deref()),
            conditional_packed_lookup: self.conditional_packed_lookup.as_ref().zip(self.conditional_packed_lookup_bytes.as_deref()),
            conditional_descriptor_banks: self.conditional_descriptor_banks.as_ref().zip(self.conditional_descriptor_banks_bytes.as_deref()),
            conditional_descriptor_bank_zero: self.conditional_descriptor_bank_zero.as_ref().zip(self.conditional_descriptor_bank_zero_bytes.as_deref()),
            conditional_property_masks: self.conditional_property_masks.as_ref().zip(self.conditional_property_masks_bytes.as_deref()),
            compact_obj_animations: self.compact_obj_animations.as_ref().zip(self.compact_obj_animations_bytes.as_deref()),
            secondary_compact_obj_animations: self.secondary_compact_obj_animations.as_ref().zip(self.secondary_compact_obj_animations_bytes.as_deref()),
            tertiary_compact_obj_animations: self.tertiary_compact_obj_animations.as_ref().zip(self.tertiary_compact_obj_animations_bytes.as_deref()),
            quaternary_compact_obj_animations: self.quaternary_compact_obj_animations.as_ref().zip(self.quaternary_compact_obj_animations_bytes.as_deref()),
            quinary_compact_obj_animations: self.quinary_compact_obj_animations.as_ref().zip(self.quinary_compact_obj_animations_bytes.as_deref()),
            senary_compact_obj_animations: self.senary_compact_obj_animations.as_ref().zip(self.senary_compact_obj_animations_bytes.as_deref()),
            septenary_compact_obj_animations: self.septenary_compact_obj_animations.as_ref().zip(self.septenary_compact_obj_animations_bytes.as_deref()),
            octonary_compact_obj_animations: self.octonary_compact_obj_animations.as_ref().zip(self.octonary_compact_obj_animations_bytes.as_deref()),
            ui_context_templates: self.ui_context_templates.as_ref().zip(self.ui_context_templates_bytes.as_deref()),
            compact_obj_catalog: self.compact_obj_catalog.as_ref().zip(self.compact_obj_catalog_bytes.as_deref()),
            layered_obj_animations: self.layered_obj_animations.as_ref().zip(self.layered_obj_animations_bytes.as_deref()),
            audio_extended_dispatch: self.audio_extended_dispatch.as_ref().zip(self.audio_extended_dispatch_bytes.as_deref()),
            conditional_item_parameters: self.conditional_item_parameters.as_ref().zip(self.conditional_item_parameters_bytes.as_deref()),
            range_lookup: self.range_lookup.as_ref().zip(self.range_lookup_bytes.as_deref()),
            tilemap_geometry: self.tilemap_geometry.as_ref().zip(self.tilemap_geometry_bytes.as_deref()),
            script39_registry_poses: self.script39_registry_poses.as_ref().zip(self.script39_registry_poses_bytes.as_deref()),
            script39_special_poses: self.script39_special_poses.as_ref().zip(self.script39_special_poses_bytes.as_deref()),
            direct_indexed_graphics: self.direct_indexed_graphics.as_ref().zip(self.direct_indexed_graphics_bytes.as_deref()),
            direct_indexed_dictionary: self.direct_indexed_dictionary.as_ref().zip(self.direct_indexed_dictionary_bytes.as_deref()),
            context_callback_descriptor: self.context_callback_descriptor.as_ref().zip(self.context_callback_descriptor_bytes.as_deref()),
            conditional_language_pair: self.conditional_language_pair.as_ref().zip(self.conditional_language_pair_bytes.as_deref()),
            text_reader_registry: self.text_reader_registry.as_ref().zip(self.text_reader_registry_bytes.as_deref()),
            conditional_substitution_words: self.conditional_substitution_words.as_ref().zip(self.conditional_substitution_words_bytes.as_deref()),
            display_control_tables: self.display_control_tables.as_ref().zip(self.display_control_tables_bytes.as_deref()),
            compact_primary_alias: self.compact_primary_alias.as_ref().zip(self.compact_primary_alias_bytes.as_deref()),
            observed_lz: self.observed_lz.as_ref().zip(self.observed_lz_bytes.as_deref()),
            constructor_template64: self.constructor_template64.as_ref().zip(self.constructor_template64_bytes.as_deref()),
            observed_tilemap: self.observed_tilemap.as_ref().zip(self.observed_tilemap_bytes.as_deref()),
            observed_tilemap_descriptor: self.observed_tilemap_descriptor.as_ref().zip(self.observed_tilemap_descriptor_bytes.as_deref()),
            observed_tilemap_row: self.observed_tilemap_row.as_ref().zip(self.observed_tilemap_row_bytes.as_deref()),
            dma_register_directories: self.dma_register_directories.as_ref().zip(self.dma_register_directories_bytes.as_deref()),
            iwram_memory_helpers: self.iwram_memory_helpers.as_ref().zip(self.iwram_memory_helpers_bytes.as_deref()),
            adjacent_offset_tables: self.adjacent_offset_tables.as_ref().zip(self.adjacent_offset_tables_bytes.as_deref()),
            indexed_records16: self.indexed_records16.as_ref().zip(self.indexed_records16_bytes.as_deref()),
            indexed_words_3959: self.indexed_words_3959.as_ref().zip(self.indexed_words_3959_bytes.as_deref()),
            thumb_switch_tables: self.thumb_switch_tables.as_ref().zip(self.thumb_switch_tables_bytes.as_deref()),
            thumb_pc_literals: self.thumb_pc_literals.as_ref().zip(self.thumb_pc_literals_bytes.as_deref()),
            copied_halfword_lookups: self.copied_halfword_lookups.as_ref().zip(self.copied_halfword_lookups_bytes.as_deref()),
            indexed_halfwords_39a5: self.indexed_halfwords_39a5.as_ref().zip(self.indexed_halfwords_39a5_bytes.as_deref()),
            script_byte_lookup_3ad: self.script_byte_lookup_3ad.as_ref().zip(self.script_byte_lookup_3ad_bytes.as_deref()),
            soil_scene_records: self.soil_scene_records.as_ref().zip(self.soil_scene_records_bytes.as_deref()),
            soil_indirect_records: self.soil_indirect_records.as_ref().zip(self.soil_indirect_records_bytes.as_deref()),
            soil_indexed_bytes: self.soil_indexed_bytes.as_ref().zip(self.soil_indexed_bytes_bytes.as_deref()),
            soil_compact_record: self.soil_compact_record.as_ref().zip(self.soil_compact_record_bytes.as_deref()),
            soil_scoped_values: self.soil_scoped_values.as_ref().zip(self.soil_scoped_values_bytes.as_deref()),
            soil_remaining_rectangles: self.soil_remaining_rectangles.as_ref().zip(self.soil_remaining_rectangles_bytes.as_deref()),
            firaga_copied_matrices: self.firaga_copied_matrices.as_ref().zip(self.firaga_copied_matrices_bytes.as_deref()),
            firaga_compact_cells: self.firaga_compact_cells.as_ref().zip(self.firaga_compact_cells_bytes.as_deref()),
            firaga_indexed_obj_bank: self.firaga_indexed_obj_bank.as_ref().zip(self.firaga_indexed_obj_bank_bytes.as_deref()),
            firaga_compact_obj_bank: self.firaga_compact_obj_bank.as_ref().zip(self.firaga_compact_obj_bank_bytes.as_deref()),
            firaga_adjacent_compact_obj_bank: self.firaga_adjacent_compact_obj_bank.as_ref().zip(self.firaga_adjacent_compact_obj_bank_bytes.as_deref()),
            firaga_6c12c8_obj_bank: self.firaga_6c12c8_obj_bank.as_ref().zip(self.firaga_6c12c8_obj_bank_bytes.as_deref()),
            firaga_transfer_program: self.firaga_transfer_program.as_ref().zip(self.firaga_transfer_program_bytes.as_deref()),
            firaga_palette_rows: self.firaga_palette_rows.as_ref().zip(self.firaga_palette_rows_bytes.as_deref()),
            firaga_stack_initialization: self.firaga_stack_initialization.as_ref().zip(self.firaga_stack_initialization_bytes.as_deref()),
            firaga_queued_transfer: self.firaga_queued_transfer.as_ref().zip(self.firaga_queued_transfer_bytes.as_deref()),
            white_flowers_signed_bytes: self.white_flowers_signed_bytes.as_ref().zip(self.white_flowers_signed_bytes_bytes.as_deref()),
            white_flowers_isolated_values: self.white_flowers_isolated_values.as_ref().zip(self.white_flowers_isolated_values_bytes.as_deref()),
            tilemap_transfer_directory: self.tilemap_transfer_directory.as_ref()
                .zip(self.tilemap_transfer_directory_bytes.as_deref()),
            indexed_tilemap_controls: self.indexed_tilemap_controls.as_ref()
                .zip(self.indexed_tilemap_controls_bytes.as_deref()),
            tilemap_stream_bank: self.tilemap_stream_bank_bytes.as_deref(),
            tilemap_transfer_lz77: self.tilemap_transfer_lz77_bytes.as_deref(),
            tilemap_type3: self.tilemap_type3_bytes.as_deref(),
            tilemap_type2: self.tilemap_type2_bytes.as_deref(),
            tilemap_direct: self.tilemap_direct_bytes.as_deref(),
            compact_cell_bank: self.compact_cell_bank_bytes.as_deref(),
            background_effect_graphics: self.background_effect_graphics_bytes.as_deref(),
            localized_obj_animation_banks: self.localized_obj_animation_banks_bytes.as_deref(),
            background_screen_banks: self.background_screen_banks_bytes.as_deref(),
            physical_audio_banks: self.physical_audio_banks_bytes.as_deref(),
            physical_compact_obj_region: self.physical_compact_obj_region_bytes.as_deref(),
            screen_update_tables: self.screen_update_table_bytes.as_deref(),
            counted_effect_tables: self.counted_effect_table_bytes.as_deref(),
            grouped_selection_tables: self.grouped_selection_table_bytes.as_deref(),
            fixed_screen_maps: self.fixed_screen_map_bytes.as_deref(),
            localized_layout_tables: self.localized_layout_table_bytes.as_deref(),
            direct_rectangle_directory: self.direct_rectangle_directory_bytes.as_deref(),
            indexed_ui_tilemaps: self.indexed_ui_tilemaps_bytes.as_deref(),
            map_height_digits: self.map_height_digits_bytes.as_deref(),
            queued_ui_maps: self.queued_ui_maps_bytes.as_deref(),
            physical_unit_obj_bank: self.physical_unit_obj_bank_bytes.as_deref(),
            screen_palette_bank: self.screen_palette_bank_bytes.as_deref(),
            indexed_tile_attributes: self.indexed_tile_attributes_bytes.as_deref(),
            screen_curve_bank: self.screen_curve_bank_bytes.as_deref(),
            full_screen_map: self.full_screen_map_bytes.as_deref(),
            save_crc32_table: self.save_crc32_table_bytes.as_deref(),
            screen_effect_motion: self.screen_effect_motion_bytes.as_deref(),
            localized_inline_ui: self.localized_inline_ui_bytes.as_deref(),
            direct_rectangle_bank: self.direct_rectangle_bank_bytes.as_deref(),
            queued_matrix_sources: self.queued_matrix_sources_bytes.as_deref(),
            menu_selection_banks: self.menu_selection_banks_bytes.as_deref(),
            flash_and_division_tables: self.flash_and_division_tables_bytes.as_deref(),
            indexed_pair_membership_tables: self.indexed_pair_membership_tables_bytes.as_deref(),
            map_raster_palettes: self.map_raster_palettes.as_ref().zip(self.map_raster_palettes_bytes.as_deref()),
            auxiliary_commands: self.auxiliary_commands.as_ref().zip(self.auxiliary_commands_bytes.as_deref()),
            auxiliary_archive: self.auxiliary_archive.as_ref().zip(self.auxiliary_archive_bytes.as_deref()),
            text_catalogs: self.text_catalogs.as_ref().zip(self.text_catalog_bytes.as_deref()),
        }
    }
}

fn read_dataset(path: &Path) -> Result<Dataset, String> {
    if !fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_dir()) {
        return Err(format!(
            "Dataset must be a directory, not a symlink: {}",
            path.display()
        ));
    }
    let manifest_bytes = read_bounded(&path.join(MANIFEST_FILE), MAX_MANIFEST_FILE_BYTES)?;
    let manifest: Manifest = parse(&manifest_bytes, "resource manifest")?;
    // Never follow paths from a manifest. The supported resource set and names
    // are fixed, and each file has its own bound before parsing.
    let obj_bytes = read_bounded(&path.join(OBJ_DIMENSIONS_FILE), MAX_FILE_BYTES)?;
    let bg_bytes = read_bounded(
        &path.join(BG_DESCRIPTORS_FILE),
        MAX_BG_DESCRIPTORS_FILE_BYTES,
    )?;
    let palette_bytes = read_bounded(
        &path.join(BG_BASE_PALETTES_FILE),
        MAX_BG_BASE_PALETTES_FILE_BYTES,
    )?;
    let alternate_palette_bytes = read_bounded(
        &path.join(BG_ALTERNATE_PALETTES_FILE), MAX_BG_ALTERNATE_PALETTES_FILE_BYTES,
    )?;
    let packet_program_bytes = read_bounded(
        &path.join(BG_PACKET_PROGRAMS_FILE), MAX_BG_PACKET_PROGRAMS_FILE_BYTES,
    )?;
    // Presence selects only a fixed filename, never a manifest-provided path.
    // Authentication below rejects missing/unexpected resources against ROM.
    let main_graphic_bytes = manifest.coverage.iter().any(|id| id == BG_MAIN_GRAPHICS_ID)
        .then(|| read_bounded(&path.join(BG_MAIN_GRAPHICS_FILE), MAX_BG_MAIN_GRAPHICS_FILE_BYTES))
        .transpose()?;
    let transfer_bytes = manifest.coverage.iter().any(|id| id == BG_TRANSFER_PROGRAMS_ID)
        .then(|| read_bounded(&path.join(BG_TRANSFER_PROGRAMS_FILE), MAX_BG_TRANSFER_PROGRAMS_FILE_BYTES))
        .transpose()?;
    let short_text_bytes = manifest.coverage.iter().any(|id| id == SHORT_TEXTS_ID)
        .then(|| read_bounded(&path.join(SHORT_TEXTS_FILE), MAX_SHORT_TEXTS_FILE_BYTES))
        .transpose()?;
    let text_catalog_bytes = manifest.coverage.iter().any(|id| id == TEXT_CATALOGS_ID)
        .then(|| read_bounded(&path.join(TEXT_CATALOGS_FILE), MAX_TEXT_CATALOGS_FILE_BYTES)).transpose()?;
    let font_bank_bytes = manifest.coverage.iter().any(|id| id == FONT_BANK_ID)
        .then(|| read_bounded(&path.join(FONT_BANK_FILE), MAX_FONT_BANK_FILE_BYTES)).transpose()?;
    let name_keyboard_bytes = manifest.coverage.iter().any(|id| id == NAME_KEYBOARD_ID)
        .then(|| read_bounded(&path.join(NAME_KEYBOARD_FILE), MAX_NAME_KEYBOARD_FILE_BYTES)).transpose()?;
    let obj_list_bytes = manifest.coverage.iter().any(|id| id == OBJ_STATIC_LISTS_ID)
        .then(|| read_bounded(&path.join(OBJ_STATIC_LISTS_FILE), MAX_OBJ_STATIC_LISTS_FILE_BYTES)).transpose()?;
    let obj_animation_bytes = manifest.coverage.iter().any(|id| id == OBJ_ANIMATION_BANKS_ID)
        .then(|| read_bounded(&path.join(OBJ_ANIMATION_BANKS_FILE), MAX_OBJ_ANIMATION_BANKS_FILE_BYTES)).transpose()?;
    let obj_graphic_bytes = manifest.coverage.iter().any(|id| id == OBJ_CUSTOM_GRAPHICS_ID)
        .then(|| read_bounded(&path.join(OBJ_CUSTOM_GRAPHICS_FILE), MAX_OBJ_CUSTOM_GRAPHICS_FILE_BYTES)).transpose()?;
    let ui_palette_bytes = manifest.coverage.iter().any(|id| id == UI_RAW_PALETTES_ID)
        .then(|| read_bounded(&path.join(UI_RAW_PALETTES_FILE), MAX_UI_RAW_PALETTES_FILE_BYTES)).transpose()?;
    let ui_graphic_bytes = manifest.coverage.iter().any(|id| id == UI_CUSTOM_GRAPHICS_ID)
        .then(|| read_bounded(&path.join(UI_CUSTOM_GRAPHICS_FILE), MAX_UI_CUSTOM_GRAPHICS_FILE_BYTES)).transpose()?;
    let item_bytes = manifest.coverage.iter().any(|id|id == ITEM_RECORDS_ID)
        .then(||read_bounded(&path.join(ITEM_RECORDS_FILE),MAX_ITEM_RECORDS_FILE_BYTES)).transpose()?;
    let item_link_bytes=manifest.coverage.iter().any(|id|id==ITEM_LINKS_ID)
        .then(||read_bounded(&path.join(ITEM_LINKS_FILE),MAX_ITEM_LINKS_FILE_BYTES)).transpose()?;
    let metadata16_bytes=manifest.coverage.iter().any(|id|id==METADATA16_ID)
        .then(||read_bounded(&path.join(METADATA16_FILE),MAX_METADATA16_FILE_BYTES)).transpose()?;
    let metadata52_bytes=manifest.coverage.iter().any(|id|id==METADATA52_ID)
        .then(||read_bounded(&path.join(METADATA52_FILE),MAX_METADATA52_FILE_BYTES)).transpose()?;
    let metadata4_bytes=manifest.coverage.iter().any(|id|id==METADATA4_ID)
        .then(||read_bounded(&path.join(METADATA4_FILE),MAX_METADATA4_FILE_BYTES)).transpose()?;
    let metadata2_bytes=manifest.coverage.iter().any(|id|id==METADATA2_ID)
        .then(||read_bounded(&path.join(METADATA2_FILE),MAX_METADATA2_FILE_BYTES)).transpose()?;
    let default48_bytes=manifest.coverage.iter().any(|id|id==DEFAULT48_ID)
        .then(||read_bounded(&path.join(DEFAULT48_FILE),MAX_DEFAULT48_FILE_BYTES)).transpose()?;
    let constructor_alternates_bytes=manifest.coverage.iter().any(|id|id==CONSTRUCTOR_ALTERNATES_ID)
        .then(||read_bounded(&path.join(CONSTRUCTOR_ALTERNATES_FILE),MAX_CONSTRUCTOR_ALTERNATES_FILE_BYTES)).transpose()?;
    let metadata14_bytes=manifest.coverage.iter().any(|id|id==METADATA14_ID)
        .then(||read_bounded(&path.join(METADATA14_FILE),MAX_METADATA14_FILE_BYTES)).transpose()?;
    let metadata12_bytes=manifest.coverage.iter().any(|id|id==METADATA12_ID)
        .then(||read_bounded(&path.join(METADATA12_FILE),MAX_METADATA12_FILE_BYTES)).transpose()?;
    let global_pair_flags_bytes=manifest.coverage.iter().any(|id|id==GLOBAL_PAIR_FLAGS_ID)
        .then(||read_bounded(&path.join(GLOBAL_PAIR_FLAGS_FILE),MAX_GLOBAL_PAIR_FLAGS_FILE_BYTES)).transpose()?;
    let evaluation_parameters_bytes=manifest.coverage.iter().any(|id|id==EVALUATION_PARAMETERS_ID)
        .then(||read_bounded(&path.join(EVALUATION_PARAMETERS_FILE),MAX_EVALUATION_PARAMETERS_FILE_BYTES)).transpose()?;
    let progression_rewards_bytes=manifest.coverage.iter().any(|id|id==PROGRESSION_REWARDS_ID)
        .then(||read_bounded(&path.join(PROGRESSION_REWARDS_FILE),MAX_PROGRESSION_REWARDS_FILE_BYTES)).transpose()?;
    let progression_gates_bytes=manifest.coverage.iter().any(|id|id==PROGRESSION_GATES_ID)
        .then(||read_bounded(&path.join(PROGRESSION_GATES_FILE),MAX_PROGRESSION_GATES_FILE_BYTES)).transpose()?;
    let progression_selection_gates_bytes=manifest.coverage.iter().any(|id|id==PROGRESSION_SELECTION_GATES_ID)
        .then(||read_bounded(&path.join(PROGRESSION_SELECTION_GATES_FILE),MAX_PROGRESSION_SELECTION_GATES_FILE_BYTES)).transpose()?;
    let aggregate_flag_keys_bytes=manifest.coverage.iter().any(|id|id==AGGREGATE_FLAG_KEYS_ID)
        .then(||read_bounded(&path.join(AGGREGATE_FLAG_KEYS_FILE),MAX_AGGREGATE_FLAG_KEYS_FILE_BYTES)).transpose()?;
    let trade_parameters_bytes=manifest.coverage.iter().any(|id|id==TRADE_PARAMETERS_ID)
        .then(||read_bounded(&path.join(TRADE_PARAMETERS_FILE),MAX_TRADE_PARAMETERS_FILE_BYTES)).transpose()?;
    let item_effect_parameters_bytes=manifest.coverage.iter().any(|id|id==ITEM_EFFECT_PARAMETERS_ID)
        .then(||read_bounded(&path.join(ITEM_EFFECT_PARAMETERS_FILE),MAX_ITEM_EFFECT_PARAMETERS_FILE_BYTES)).transpose()?;
    let audio_directory_bytes=manifest.coverage.iter().any(|id|id==AUDIO_DIRECTORY_ID)
        .then(||read_bounded(&path.join(AUDIO_DIRECTORY_FILE),MAX_AUDIO_DIRECTORY_FILE_BYTES)).transpose()?;
    let audio_tones_bytes=manifest.coverage.iter().any(|id|id==AUDIO_TONES_ID)
        .then(||read_bounded(&path.join(AUDIO_TONES_FILE),MAX_AUDIO_TONES_FILE_BYTES)).transpose()?;
    let audio_sequences_bytes=manifest.coverage.iter().any(|id|id==AUDIO_SEQUENCES_ID)
        .then(||read_bounded(&path.join(AUDIO_SEQUENCES_FILE),MAX_AUDIO_SEQUENCES_FILE_BYTES)).transpose()?;
    let audio_driver_bytes=manifest.coverage.iter().any(|id|id==AUDIO_DRIVER_ID)
        .then(||read_bounded(&path.join(AUDIO_DRIVER_FILE),MAX_AUDIO_DRIVER_FILE_BYTES)).transpose()?;
    let palette_effect_dispatch_bytes=manifest.coverage.iter().any(|id|id==PALETTE_EFFECT_DISPATCH_ID)
        .then(||read_bounded(&path.join(PALETTE_EFFECT_DISPATCH_FILE),MAX_PALETTE_EFFECT_DISPATCH_FILE_BYTES)).transpose()?;
    let palette_programs_bytes=manifest.coverage.iter().any(|id|id==PALETTE_PROGRAMS_ID)
        .then(||read_bounded(&path.join(PALETTE_PROGRAMS_FILE),MAX_PALETTE_PROGRAMS_FILE_BYTES)).transpose()?;
    let blend_programs_bytes=manifest.coverage.iter().any(|id|id==BLEND_PROGRAMS_ID)
        .then(||read_bounded(&path.join(BLEND_PROGRAMS_FILE),MAX_BLEND_PROGRAMS_FILE_BYTES)).transpose()?;
    let task_descriptors_bytes=manifest.coverage.iter().any(|id|id==TASK_DESCRIPTORS_ID)
        .then(||read_bounded(&path.join(TASK_DESCRIPTORS_FILE),MAX_TASK_DESCRIPTORS_FILE_BYTES)).transpose()?;
    let effect_event_directories_bytes=manifest.coverage.iter().any(|id|id==EFFECT_EVENT_DIRECTORIES_ID)
        .then(||read_bounded(&path.join(EFFECT_EVENT_DIRECTORIES_FILE),MAX_EFFECT_EVENT_DIRECTORIES_FILE_BYTES)).transpose()?;
    let script_commands_bytes=manifest.coverage.iter().any(|id|id==SCRIPT_COMMANDS_ID)
        .then(||read_bounded(&path.join(SCRIPT_COMMANDS_FILE),MAX_SCRIPT_COMMANDS_FILE_BYTES)).transpose()?;
    let script_archive_bytes=manifest.coverage.iter().any(|id|id==SCRIPT_ARCHIVE_ID)
        .then(||read_bounded(&path.join(SCRIPT_ARCHIVE_FILE),MAX_SCRIPT_ARCHIVE_FILE_BYTES)).transpose()?;
    let script_text_bytes=manifest.coverage.iter().any(|id|id==SCRIPT_TEXT_ID)
        .then(||read_bounded(&path.join(SCRIPT_TEXT_FILE),MAX_SCRIPT_TEXT_FILE_BYTES)).transpose()?;
    let script_coordinates_bytes=manifest.coverage.iter().any(|id|id==SCRIPT_COORDINATES_ID)
        .then(||read_bounded(&path.join(SCRIPT_COORDINATES_FILE),MAX_SCRIPT_COORDINATES_FILE_BYTES)).transpose()?;
    let ui_choice_lists_bytes=manifest.coverage.iter().any(|id|id==UI_CHOICE_LISTS_ID)
        .then(||read_bounded(&path.join(UI_CHOICE_LISTS_FILE),MAX_UI_CHOICE_LISTS_FILE_BYTES)).transpose()?;
    let unit_obj_initial_pose_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_INITIAL_POSE_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_INITIAL_POSE_FILE),MAX_UNIT_OBJ_INITIAL_POSE_FILE_BYTES)).transpose()?;
    let color_mode_palettes_bytes=manifest.coverage.iter().any(|id|id==COLOR_MODE_PALETTES_ID)
        .then(||read_bounded(&path.join(COLOR_MODE_PALETTES_FILE),MAX_COLOR_MODE_PALETTES_FILE_BYTES)).transpose()?;
    let unit_obj_equipment_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_EQUIPMENT_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_EQUIPMENT_FILE),MAX_UNIT_OBJ_EQUIPMENT_FILE_BYTES)).transpose()?;
    let unit_obj_normal_battle_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_NORMAL_BATTLE_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_NORMAL_BATTLE_FILE),MAX_UNIT_OBJ_NORMAL_BATTLE_FILE_BYTES)).transpose()?;
    let unit_obj_alternate_battle_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_ALTERNATE_BATTLE_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_ALTERNATE_BATTLE_FILE),MAX_UNIT_OBJ_ALTERNATE_BATTLE_FILE_BYTES)).transpose()?;
    let unit_obj_script_special_normal_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_FILE),MAX_UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_FILE_BYTES)).transpose()?;
    let unit_obj_script_special_alternate_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_FILE),MAX_UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_FILE_BYTES)).transpose()?;
    let unit_obj_script_override_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_SCRIPT_OVERRIDE_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_SCRIPT_OVERRIDE_FILE),MAX_UNIT_OBJ_SCRIPT_OVERRIDE_FILE_BYTES)).transpose()?;
    let unit_obj_script_registry_special_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_FILE),MAX_UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_FILE_BYTES)).transpose()?;
    let unit_obj_script_registry_generic_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_FILE),MAX_UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_FILE_BYTES)).transpose()?;
    let unit_obj_property_words_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_PROPERTY_WORDS_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_PROPERTY_WORDS_FILE),MAX_UNIT_OBJ_PROPERTY_WORDS_FILE_BYTES)).transpose()?;
    let unit_obj_byte_property_words_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_BYTE_PROPERTY_WORDS_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_BYTE_PROPERTY_WORDS_FILE),MAX_UNIT_OBJ_BYTE_PROPERTY_WORDS_FILE_BYTES)).transpose()?;
    let unit_obj_ffff_reader_fields_bytes=manifest.coverage.iter().any(|id|id==UNIT_OBJ_FFFF_READER_FIELDS_ID)
        .then(||read_bounded(&path.join(UNIT_OBJ_FFFF_READER_FIELDS_FILE),MAX_UNIT_OBJ_FFFF_READER_FIELDS_FILE_BYTES)).transpose()?;
    let slot_job_lookup_bytes=manifest.coverage.iter().any(|id|id==SLOT_JOB_LOOKUP_ID)
        .then(||read_bounded(&path.join(SLOT_JOB_LOOKUP_FILE),MAX_SLOT_JOB_LOOKUP_FILE_BYTES)).transpose()?;
    let observed_task_parameters_bytes=manifest.coverage.iter().any(|id|id==OBSERVED_TASK_PARAMETERS_ID)
        .then(||read_bounded(&path.join(OBSERVED_TASK_PARAMETERS_FILE),MAX_OBSERVED_TASK_PARAMETERS_FILE_BYTES)).transpose()?;
    let constructor_obj_animation_bytes=manifest.coverage.iter().any(|id|id==CONSTRUCTOR_OBJ_ANIMATION_ID)
        .then(||read_bounded(&path.join(CONSTRUCTOR_OBJ_ANIMATION_FILE),MAX_CONSTRUCTOR_OBJ_ANIMATION_FILE_BYTES)).transpose()?;
    let task_cycle_deltas_bytes=manifest.coverage.iter().any(|id|id==TASK_CYCLE_DELTAS_ID)
        .then(||read_bounded(&path.join(TASK_CYCLE_DELTAS_FILE),MAX_TASK_CYCLE_DELTAS_FILE_BYTES)).transpose()?;
    let ui_raw_transfers_bytes=manifest.coverage.iter().any(|id|id==UI_RAW_TRANSFERS_ID).then(||read_bounded(&path.join(UI_RAW_TRANSFERS_FILE),MAX_UI_RAW_TRANSFERS_FILE_BYTES)).transpose()?;
    let dynamic_raw_fragments_bytes=manifest.coverage.iter().any(|id|id==DYNAMIC_RAW_FRAGMENTS_ID).then(||read_bounded(&path.join(DYNAMIC_RAW_FRAGMENTS_FILE),MAX_DYNAMIC_RAW_FRAGMENTS_FILE_BYTES)).transpose()?;
    let conditional_four_byte_lookup_bytes=manifest.coverage.iter().any(|id|id==CONDITIONAL_FOUR_BYTE_LOOKUP_ID).then(||read_bounded(&path.join(CONDITIONAL_FOUR_BYTE_LOOKUP_FILE),MAX_CONDITIONAL_FOUR_BYTE_LOOKUP_FILE_BYTES)).transpose()?;
    let conditional_packed_lookup_bytes=manifest.coverage.iter().any(|id|id==CONDITIONAL_PACKED_LOOKUP_ID).then(||read_bounded(&path.join(CONDITIONAL_PACKED_LOOKUP_FILE),MAX_CONDITIONAL_PACKED_LOOKUP_FILE_BYTES)).transpose()?;
    let conditional_descriptor_banks_bytes=manifest.coverage.iter().any(|id|id==CONDITIONAL_DESCRIPTOR_BANKS_ID).then(||read_bounded(&path.join(CONDITIONAL_DESCRIPTOR_BANKS_FILE),MAX_CONDITIONAL_DESCRIPTOR_BANKS_FILE_BYTES)).transpose()?;
    let conditional_descriptor_bank_zero_bytes=manifest.coverage.iter().any(|id|id==CONDITIONAL_DESCRIPTOR_BANK_ZERO_ID).then(||read_bounded(&path.join(CONDITIONAL_DESCRIPTOR_BANK_ZERO_FILE),MAX_CONDITIONAL_DESCRIPTOR_BANK_ZERO_FILE_BYTES)).transpose()?;
    let conditional_property_masks_bytes=manifest.coverage.iter().any(|id|id==CONDITIONAL_PROPERTY_MASKS_ID).then(||read_bounded(&path.join(CONDITIONAL_PROPERTY_MASKS_FILE),MAX_CONDITIONAL_PROPERTY_MASKS_FILE_BYTES)).transpose()?;
    let compact_obj_animations_bytes=manifest.coverage.iter().any(|id|id==COMPACT_OBJ_ANIMATIONS_ID).then(||read_bounded(&path.join(COMPACT_OBJ_ANIMATIONS_FILE),MAX_COMPACT_OBJ_ANIMATIONS_FILE_BYTES)).transpose()?;
    let secondary_compact_obj_animations_bytes=manifest.coverage.iter().any(|id|id==SECONDARY_COMPACT_OBJ_ANIMATIONS_ID).then(||read_bounded(&path.join(SECONDARY_COMPACT_OBJ_ANIMATIONS_FILE),MAX_SECONDARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES)).transpose()?;
    let tertiary_compact_obj_animations_bytes=manifest.coverage.iter().any(|id|id==TERTIARY_COMPACT_OBJ_ANIMATIONS_ID).then(||read_bounded(&path.join(TERTIARY_COMPACT_OBJ_ANIMATIONS_FILE),MAX_TERTIARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES)).transpose()?;
    let quaternary_compact_obj_animations_bytes=manifest.coverage.iter().any(|id|id==QUATERNARY_COMPACT_OBJ_ANIMATIONS_ID).then(||read_bounded(&path.join(QUATERNARY_COMPACT_OBJ_ANIMATIONS_FILE),MAX_QUATERNARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES)).transpose()?;
    let quinary_compact_obj_animations_bytes=manifest.coverage.iter().any(|id|id==QUINARY_COMPACT_OBJ_ANIMATIONS_ID).then(||read_bounded(&path.join(QUINARY_COMPACT_OBJ_ANIMATIONS_FILE),MAX_QUINARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES)).transpose()?;
    let senary_compact_obj_animations_bytes=manifest.coverage.iter().any(|id|id==SENARY_COMPACT_OBJ_ANIMATIONS_ID).then(||read_bounded(&path.join(SENARY_COMPACT_OBJ_ANIMATIONS_FILE),MAX_SENARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES)).transpose()?;
    let septenary_compact_obj_animations_bytes=manifest.coverage.iter().any(|id|id==SEPTENARY_COMPACT_OBJ_ANIMATIONS_ID).then(||read_bounded(&path.join(SEPTENARY_COMPACT_OBJ_ANIMATIONS_FILE),MAX_SEPTENARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES)).transpose()?;
    let octonary_compact_obj_animations_bytes=manifest.coverage.iter().any(|id|id==OCTONARY_COMPACT_OBJ_ANIMATIONS_ID).then(||read_bounded(&path.join(OCTONARY_COMPACT_OBJ_ANIMATIONS_FILE),MAX_OCTONARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES)).transpose()?;
    let ui_context_templates_bytes=manifest.coverage.iter().any(|id|id==UI_CONTEXT_TEMPLATES_ID).then(||read_bounded(&path.join(UI_CONTEXT_TEMPLATES_FILE),MAX_UI_CONTEXT_TEMPLATES_FILE_BYTES)).transpose()?;
    let compact_obj_catalog_bytes=manifest.coverage.iter().any(|id|id==COMPACT_OBJ_CATALOG_ID).then(||read_bounded(&path.join(COMPACT_OBJ_CATALOG_FILE),MAX_COMPACT_OBJ_CATALOG_FILE_BYTES)).transpose()?;
    let layered_obj_animations_bytes=manifest.coverage.iter().any(|id|id==LAYERED_OBJ_ANIMATIONS_ID).then(||read_bounded(&path.join(LAYERED_OBJ_ANIMATIONS_FILE),MAX_LAYERED_OBJ_ANIMATIONS_FILE_BYTES)).transpose()?;
    let audio_extended_dispatch_bytes=manifest.coverage.iter().any(|id|id==AUDIO_EXTENDED_DISPATCH_ID).then(||read_bounded(&path.join(AUDIO_EXTENDED_DISPATCH_FILE),MAX_AUDIO_EXTENDED_DISPATCH_FILE_BYTES)).transpose()?;
    let conditional_item_parameters_bytes=manifest.coverage.iter().any(|id|id==CONDITIONAL_ITEM_PARAMETERS_ID).then(||read_bounded(&path.join(CONDITIONAL_ITEM_PARAMETERS_FILE),MAX_CONDITIONAL_ITEM_PARAMETERS_FILE_BYTES)).transpose()?;
    let range_lookup_bytes=manifest.coverage.iter().any(|id|id==RANGE_LOOKUP_ID).then(||read_bounded(&path.join(RANGE_LOOKUP_FILE),MAX_RANGE_LOOKUP_FILE_BYTES)).transpose()?;
    let tilemap_geometry_bytes=manifest.coverage.iter().any(|id|id==TILEMAP_GEOMETRY_ID).then(||read_bounded(&path.join(TILEMAP_GEOMETRY_FILE),MAX_TILEMAP_GEOMETRY_FILE_BYTES)).transpose()?;
    let script39_registry_poses_bytes=manifest.coverage.iter().any(|id|id==SCRIPT39_REGISTRY_POSES_ID).then(||read_bounded(&path.join(SCRIPT39_REGISTRY_POSES_FILE),MAX_SCRIPT39_REGISTRY_POSES_FILE_BYTES)).transpose()?;
    let script39_special_poses_bytes=manifest.coverage.iter().any(|id|id==SCRIPT39_SPECIAL_POSES_ID).then(||read_bounded(&path.join(SCRIPT39_SPECIAL_POSES_FILE),MAX_SCRIPT39_SPECIAL_POSES_FILE_BYTES)).transpose()?;
    let direct_indexed_graphics_bytes=manifest.coverage.iter().any(|id|id==DIRECT_INDEXED_GRAPHICS_ID).then(||read_bounded(&path.join(DIRECT_INDEXED_GRAPHICS_FILE),MAX_DIRECT_INDEXED_GRAPHICS_FILE_BYTES)).transpose()?;
    let direct_indexed_dictionary_bytes=manifest.coverage.iter().any(|id|id==DIRECT_INDEXED_DICTIONARY_ID).then(||read_bounded(&path.join(DIRECT_INDEXED_DICTIONARY_FILE),MAX_DIRECT_INDEXED_DICTIONARY_FILE_BYTES)).transpose()?;
    let context_callback_descriptor_bytes=manifest.coverage.iter().any(|id|id==CONTEXT_CALLBACK_DESCRIPTOR_ID).then(||read_bounded(&path.join(CONTEXT_CALLBACK_DESCRIPTOR_FILE),MAX_CONTEXT_CALLBACK_DESCRIPTOR_FILE_BYTES)).transpose()?;
    let conditional_language_pair_bytes=manifest.coverage.iter().any(|id|id==CONDITIONAL_LANGUAGE_PAIR_ID).then(||read_bounded(&path.join(CONDITIONAL_LANGUAGE_PAIR_FILE),MAX_CONDITIONAL_LANGUAGE_PAIR_FILE_BYTES)).transpose()?;
    let text_reader_registry_bytes=manifest.coverage.iter().any(|id|id==TEXT_READER_REGISTRY_ID).then(||read_bounded(&path.join(TEXT_READER_REGISTRY_FILE),MAX_TEXT_READER_REGISTRY_FILE_BYTES)).transpose()?;
    let conditional_substitution_words_bytes=manifest.coverage.iter().any(|id|id==CONDITIONAL_SUBSTITUTION_WORDS_ID).then(||read_bounded(&path.join(CONDITIONAL_SUBSTITUTION_WORDS_FILE),MAX_CONDITIONAL_SUBSTITUTION_WORDS_FILE_BYTES)).transpose()?;
    let display_control_tables_bytes=manifest.coverage.iter().any(|id|id==DISPLAY_CONTROL_TABLES_ID).then(||read_bounded(&path.join(DISPLAY_CONTROL_TABLES_FILE),MAX_DISPLAY_CONTROL_TABLES_FILE_BYTES)).transpose()?;
    let compact_primary_alias_bytes=manifest.coverage.iter().any(|id|id==COMPACT_PRIMARY_ALIAS_ID).then(||read_bounded(&path.join(COMPACT_PRIMARY_ALIAS_FILE),MAX_COMPACT_PRIMARY_ALIAS_FILE_BYTES)).transpose()?;
    let observed_lz_bytes=manifest.coverage.iter().any(|id|id==OBSERVED_LZ_ID).then(||read_bounded(&path.join(OBSERVED_LZ_FILE),MAX_OBSERVED_LZ_FILE_BYTES)).transpose()?;
    let constructor_template64_bytes=manifest.coverage.iter().any(|id|id==CONSTRUCTOR_TEMPLATE64_ID).then(||read_bounded(&path.join(CONSTRUCTOR_TEMPLATE64_FILE),MAX_CONSTRUCTOR_TEMPLATE64_FILE_BYTES)).transpose()?;
    let observed_tilemap_bytes=manifest.coverage.iter().any(|id|id==OBSERVED_TILEMAP_ID).then(||read_bounded(&path.join(OBSERVED_TILEMAP_FILE),MAX_OBSERVED_TILEMAP_FILE_BYTES)).transpose()?;
    let observed_tilemap_descriptor_bytes=manifest.coverage.iter().any(|id|id==OBSERVED_TILEMAP_DESCRIPTOR_ID).then(||read_bounded(&path.join(OBSERVED_TILEMAP_DESCRIPTOR_FILE),MAX_OBSERVED_TILEMAP_DESCRIPTOR_FILE_BYTES)).transpose()?;
    let observed_tilemap_row_bytes=manifest.coverage.iter().any(|id|id==OBSERVED_TILEMAP_ROW_ID).then(||read_bounded(&path.join(OBSERVED_TILEMAP_ROW_FILE),MAX_OBSERVED_TILEMAP_ROW_FILE_BYTES)).transpose()?;
    let dma_register_directories_bytes=manifest.coverage.iter().any(|id|id==DMA_REGISTER_DIRECTORIES_ID).then(||read_bounded(&path.join(DMA_REGISTER_DIRECTORIES_FILE),MAX_DMA_REGISTER_DIRECTORIES_FILE_BYTES)).transpose()?;
    let iwram_memory_helpers_bytes=manifest.coverage.iter().any(|id|id==IWRAM_MEMORY_HELPERS_ID).then(||read_bounded(&path.join(IWRAM_MEMORY_HELPERS_FILE),MAX_IWRAM_MEMORY_HELPERS_FILE_BYTES)).transpose()?;
    let adjacent_offset_tables_bytes=manifest.coverage.iter().any(|id|id==ADJACENT_OFFSET_TABLES_ID).then(||read_bounded(&path.join(ADJACENT_OFFSET_TABLES_FILE),MAX_ADJACENT_OFFSET_TABLES_FILE_BYTES)).transpose()?;
    let indexed_records16_bytes=manifest.coverage.iter().any(|id|id==INDEXED_RECORDS16_ID).then(||read_bounded(&path.join(INDEXED_RECORDS16_FILE),MAX_INDEXED_RECORDS16_FILE_BYTES)).transpose()?;
    let indexed_words_3959_bytes=manifest.coverage.iter().any(|id|id==INDEXED_WORDS_3959_ID).then(||read_bounded(&path.join(INDEXED_WORDS_3959_FILE),MAX_INDEXED_WORDS_3959_FILE_BYTES)).transpose()?;
    let thumb_switch_tables_bytes=manifest.coverage.iter().any(|id|id==THUMB_SWITCH_TABLES_ID).then(||read_bounded(&path.join(THUMB_SWITCH_TABLES_FILE),MAX_THUMB_SWITCH_TABLES_FILE_BYTES)).transpose()?;
    let thumb_pc_literals_bytes=manifest.coverage.iter().any(|id|id==THUMB_PC_LITERALS_ID).then(||read_bounded(&path.join(THUMB_PC_LITERALS_FILE),MAX_THUMB_PC_LITERALS_FILE_BYTES)).transpose()?;
    let copied_halfword_lookups_bytes=manifest.coverage.iter().any(|id|id==COPIED_HALFWORD_LOOKUPS_ID).then(||read_bounded(&path.join(COPIED_HALFWORD_LOOKUPS_FILE),MAX_COPIED_HALFWORD_LOOKUPS_FILE_BYTES)).transpose()?;
    let indexed_halfwords_39a5_bytes=manifest.coverage.iter().any(|id|id==INDEXED_HALFWORDS_39A5_ID).then(||read_bounded(&path.join(INDEXED_HALFWORDS_39A5_FILE),MAX_INDEXED_HALFWORDS_39A5_FILE_BYTES)).transpose()?;
    let script_byte_lookup_3ad_bytes=manifest.coverage.iter().any(|id|id==SCRIPT_BYTE_LOOKUP_3AD_ID).then(||read_bounded(&path.join(SCRIPT_BYTE_LOOKUP_3AD_FILE),MAX_SCRIPT_BYTE_LOOKUP_3AD_FILE_BYTES)).transpose()?;
    let soil_scene_records_bytes=manifest.coverage.iter().any(|id|id==SOIL_SCENE_RECORDS_ID).then(||read_bounded(&path.join(SOIL_SCENE_RECORDS_FILE),MAX_SOIL_SCENE_RECORDS_FILE_BYTES)).transpose()?;
    let soil_indirect_records_bytes=manifest.coverage.iter().any(|id|id==SOIL_INDIRECT_RECORDS_ID).then(||read_bounded(&path.join(SOIL_INDIRECT_RECORDS_FILE),MAX_SOIL_INDIRECT_RECORDS_FILE_BYTES)).transpose()?;
    let soil_indexed_bytes_bytes=manifest.coverage.iter().any(|id|id==SOIL_INDEXED_BYTES_ID).then(||read_bounded(&path.join(SOIL_INDEXED_BYTES_FILE),MAX_SOIL_INDEXED_BYTES_FILE_BYTES)).transpose()?;
    let soil_compact_record_bytes=manifest.coverage.iter().any(|id|id==SOIL_COMPACT_RECORD_ID).then(||read_bounded(&path.join(SOIL_COMPACT_RECORD_FILE),MAX_SOIL_COMPACT_RECORD_FILE_BYTES)).transpose()?;
    let soil_scoped_values_bytes=manifest.coverage.iter().any(|id|id==SOIL_SCOPED_VALUES_ID).then(||read_bounded(&path.join(SOIL_SCOPED_VALUES_FILE),MAX_SOIL_SCOPED_VALUES_FILE_BYTES)).transpose()?;
    let soil_remaining_rectangles_bytes=manifest.coverage.iter().any(|id|id==SOIL_REMAINING_RECTANGLES_ID).then(||read_bounded(&path.join(SOIL_REMAINING_RECTANGLES_FILE),MAX_SOIL_REMAINING_RECTANGLES_FILE_BYTES)).transpose()?;
    let firaga_copied_matrices_bytes=manifest.coverage.iter().any(|id|id==FIRAGA_COPIED_MATRICES_ID).then(||read_bounded(&path.join(FIRAGA_COPIED_MATRICES_FILE),MAX_FIRAGA_COPIED_MATRICES_FILE_BYTES)).transpose()?;
    let firaga_compact_cells_bytes=manifest.coverage.iter().any(|id|id==FIRAGA_COMPACT_CELLS_ID).then(||read_bounded(&path.join(FIRAGA_COMPACT_CELLS_FILE),MAX_FIRAGA_COMPACT_CELLS_FILE_BYTES)).transpose()?;
    let firaga_indexed_obj_bank_bytes=manifest.coverage.iter().any(|id|id==FIRAGA_INDEXED_OBJ_BANK_ID).then(||read_bounded(&path.join(FIRAGA_INDEXED_OBJ_BANK_FILE),MAX_FIRAGA_INDEXED_OBJ_BANK_FILE_BYTES)).transpose()?;
    let firaga_compact_obj_bank_bytes=manifest.coverage.iter().any(|id|id==FIRAGA_COMPACT_OBJ_BANK_ID).then(||read_bounded(&path.join(FIRAGA_COMPACT_OBJ_BANK_FILE),MAX_FIRAGA_COMPACT_OBJ_BANK_FILE_BYTES)).transpose()?;
    let firaga_adjacent_compact_obj_bank_bytes=manifest.coverage.iter().any(|id|id==FIRAGA_ADJACENT_COMPACT_OBJ_BANK_ID).then(||read_bounded(&path.join(FIRAGA_ADJACENT_COMPACT_OBJ_BANK_FILE),MAX_FIRAGA_ADJACENT_COMPACT_OBJ_BANK_FILE_BYTES)).transpose()?;
    let firaga_6c12c8_obj_bank_bytes=manifest.coverage.iter().any(|id|id==FIRAGA_6C12C8_OBJ_BANK_ID).then(||read_bounded(&path.join(FIRAGA_6C12C8_OBJ_BANK_FILE),MAX_FIRAGA_6C12C8_OBJ_BANK_FILE_BYTES)).transpose()?;
    let firaga_transfer_program_bytes=manifest.coverage.iter().any(|id|id==FIRAGA_TRANSFER_PROGRAM_ID).then(||read_bounded(&path.join(FIRAGA_TRANSFER_PROGRAM_FILE),MAX_FIRAGA_TRANSFER_PROGRAM_FILE_BYTES)).transpose()?;
    let firaga_palette_rows_bytes=manifest.coverage.iter().any(|id|id==FIRAGA_PALETTE_ROWS_ID).then(||read_bounded(&path.join(FIRAGA_PALETTE_ROWS_FILE),MAX_FIRAGA_PALETTE_ROWS_FILE_BYTES)).transpose()?;
    let firaga_stack_initialization_bytes=manifest.coverage.iter().any(|id|id==FIRAGA_STACK_INITIALIZATION_ID).then(||read_bounded(&path.join(FIRAGA_STACK_INITIALIZATION_FILE),MAX_FIRAGA_STACK_INITIALIZATION_FILE_BYTES)).transpose()?;
    let firaga_queued_transfer_bytes=manifest.coverage.iter().any(|id|id==FIRAGA_QUEUED_TRANSFER_ID).then(||read_bounded(&path.join(FIRAGA_QUEUED_TRANSFER_FILE),MAX_FIRAGA_QUEUED_TRANSFER_FILE_BYTES)).transpose()?;
    let white_flowers_signed_bytes_bytes=manifest.coverage.iter().any(|id|id==WHITE_FLOWERS_SIGNED_BYTES_ID).then(||read_bounded(&path.join(WHITE_FLOWERS_SIGNED_BYTES_FILE),MAX_WHITE_FLOWERS_SIGNED_BYTES_FILE_BYTES)).transpose()?;
    let white_flowers_isolated_values_bytes=manifest.coverage.iter().any(|id|id==WHITE_FLOWERS_ISOLATED_VALUES_ID).then(||read_bounded(&path.join(WHITE_FLOWERS_ISOLATED_VALUES_FILE),MAX_WHITE_FLOWERS_ISOLATED_VALUES_FILE_BYTES)).transpose()?;
    let tilemap_transfer_directory_bytes = manifest.coverage.iter()
        .any(|id| id == TILEMAP_TRANSFER_DIRECTORY_ID)
        .then(|| read_bounded(
            &path.join(TILEMAP_TRANSFER_DIRECTORY_FILE),
            MAX_TILEMAP_TRANSFER_DIRECTORY_FILE_BYTES,
        ))
        .transpose()?;
    let indexed_tilemap_controls_bytes = manifest.coverage.iter()
        .any(|id| id == INDEXED_TILEMAP_CONTROLS_ID)
        .then(|| read_bounded(
            &path.join(INDEXED_TILEMAP_CONTROLS_FILE),
            MAX_INDEXED_TILEMAP_CONTROLS_FILE_BYTES,
        ))
        .transpose()?;
    let tilemap_stream_bank_bytes = manifest.coverage.iter()
        .any(|id| id == TILEMAP_STREAM_BANK_ID)
        .then(|| read_bounded(
            &path.join(TILEMAP_STREAM_BANK_FILE),
            MAX_TILEMAP_STREAM_BANK_FILE_BYTES,
        ))
        .transpose()?;
    let tilemap_transfer_lz77_bytes = manifest.coverage.iter()
        .any(|id| id == TILEMAP_TRANSFER_LZ77_ID)
        .then(|| read_bounded(
            &path.join(TILEMAP_TRANSFER_LZ77_FILE),
            MAX_TILEMAP_TRANSFER_LZ77_FILE_BYTES,
        ))
        .transpose()?;
    let tilemap_type3_bytes = manifest.coverage.iter()
        .any(|id| id == TILEMAP_TYPE3_ID)
        .then(|| read_bounded(&path.join(TILEMAP_TYPE3_FILE), MAX_TILEMAP_TYPE3_FILE_BYTES))
        .transpose()?;
    let tilemap_type2_bytes = manifest.coverage.iter()
        .any(|id| id == TILEMAP_TYPE2_ID)
        .then(|| read_bounded(&path.join(TILEMAP_TYPE2_FILE), MAX_TILEMAP_TYPE2_FILE_BYTES))
        .transpose()?;
    let tilemap_direct_bytes = manifest.coverage.iter()
        .any(|id| id == TILEMAP_DIRECT_ID)
        .then(|| read_bounded(&path.join(TILEMAP_DIRECT_FILE), MAX_TILEMAP_DIRECT_FILE_BYTES))
        .transpose()?;
    let compact_cell_bank_bytes = manifest.coverage.iter()
        .any(|id| id == COMPACT_CELL_BANK_ID)
        .then(|| read_bounded(&path.join(COMPACT_CELL_BANK_FILE), MAX_COMPACT_CELL_BANK_FILE_BYTES))
        .transpose()?;
    let background_effect_graphics_bytes = manifest.coverage.iter()
        .any(|id| id == BACKGROUND_EFFECT_GRAPHICS_ID)
        .then(|| read_bounded(
            &path.join(BACKGROUND_EFFECT_GRAPHICS_FILE), MAX_BACKGROUND_EFFECT_GRAPHICS_FILE_BYTES,
        ))
        .transpose()?;
    let localized_obj_animation_banks_bytes = manifest.coverage.iter()
        .any(|id| id == LOCALIZED_OBJ_ANIMATION_BANKS_ID)
        .then(|| read_bounded(
            &path.join(LOCALIZED_OBJ_ANIMATION_BANKS_FILE), MAX_LOCALIZED_OBJ_ANIMATION_BANKS_FILE_BYTES,
        ))
        .transpose()?;
    let background_screen_banks_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == BACKGROUND_SCREEN_BANKS_ID)
        .then(|| {
            read_bounded(
                &path.join(BACKGROUND_SCREEN_BANKS_FILE),
                MAX_BACKGROUND_SCREEN_BANKS_FILE_BYTES,
            )
        })
        .transpose()?;
    let physical_audio_banks_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == PHYSICAL_AUDIO_BANKS_ID)
        .then(|| {
            read_bounded(
                &path.join(PHYSICAL_AUDIO_BANKS_FILE),
                MAX_PHYSICAL_AUDIO_BANKS_FILE_BYTES,
            )
        })
        .transpose()?;
    let physical_compact_obj_region_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == PHYSICAL_COMPACT_OBJ_REGION_ID)
        .then(|| {
            read_bounded(
                &path.join(PHYSICAL_COMPACT_OBJ_REGION_FILE),
                MAX_PHYSICAL_COMPACT_OBJ_REGION_FILE_BYTES,
            )
        })
        .transpose()?;
    let screen_update_table_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == SCREEN_UPDATE_TABLES_ID)
        .then(|| {
            read_bounded(
                &path.join(SCREEN_UPDATE_TABLES_FILE),
                MAX_SCREEN_UPDATE_TABLES_FILE_BYTES,
            )
        })
        .transpose()?;
    let counted_effect_table_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == COUNTED_EFFECT_TABLES_ID)
        .then(|| {
            read_bounded(
                &path.join(COUNTED_EFFECT_TABLES_FILE),
                MAX_COUNTED_EFFECT_TABLES_FILE_BYTES,
            )
        })
        .transpose()?;
    let grouped_selection_table_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == GROUPED_SELECTION_TABLES_ID)
        .then(|| {
            read_bounded(
                &path.join(GROUPED_SELECTION_TABLES_FILE),
                MAX_GROUPED_SELECTION_TABLES_FILE_BYTES,
            )
        })
        .transpose()?;
    let fixed_screen_map_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == FIXED_SCREEN_MAPS_ID)
        .then(|| {
            read_bounded(
                &path.join(FIXED_SCREEN_MAPS_FILE),
                MAX_FIXED_SCREEN_MAPS_FILE_BYTES,
            )
        })
        .transpose()?;
    let localized_layout_table_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == LOCALIZED_LAYOUT_TABLES_ID)
        .then(|| {
            read_bounded(
                &path.join(LOCALIZED_LAYOUT_TABLES_FILE),
                MAX_LOCALIZED_LAYOUT_TABLES_FILE_BYTES,
            )
        })
        .transpose()?;
    let direct_rectangle_directory_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == DIRECT_RECTANGLE_DIRECTORY_ID)
        .then(|| {
            read_bounded(
                &path.join(DIRECT_RECTANGLE_DIRECTORY_FILE),
                MAX_DIRECT_RECTANGLE_DIRECTORY_FILE_BYTES,
            )
        })
        .transpose()?;
    let indexed_ui_tilemaps_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == INDEXED_UI_TILEMAPS_ID)
        .then(|| {
            read_bounded(
                &path.join(INDEXED_UI_TILEMAPS_FILE),
                MAX_INDEXED_UI_TILEMAPS_FILE_BYTES,
            )
        })
        .transpose()?;
    let map_height_digits_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == MAP_HEIGHT_DIGITS_ID)
        .then(|| {
            read_bounded(
                &path.join(MAP_HEIGHT_DIGITS_FILE),
                MAX_MAP_HEIGHT_DIGITS_FILE_BYTES,
            )
        })
        .transpose()?;
    let queued_ui_maps_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == QUEUED_UI_MAPS_ID)
        .then(|| {
            read_bounded(
                &path.join(QUEUED_UI_MAPS_FILE),
                MAX_QUEUED_UI_MAPS_FILE_BYTES,
            )
        })
        .transpose()?;
    let physical_unit_obj_bank_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == PHYSICAL_UNIT_OBJ_BANK_ID)
        .then(|| {
            read_bounded(
                &path.join(PHYSICAL_UNIT_OBJ_BANK_FILE),
                MAX_PHYSICAL_UNIT_OBJ_BANK_FILE_BYTES,
            )
        })
        .transpose()?;
    let screen_palette_bank_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == SCREEN_PALETTE_BANK_ID)
        .then(|| {
            read_bounded(
                &path.join(SCREEN_PALETTE_BANK_FILE),
                MAX_SCREEN_PALETTE_BANK_FILE_BYTES,
            )
        })
        .transpose()?;
    let indexed_tile_attributes_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == INDEXED_TILE_ATTRIBUTES_ID)
        .then(|| {
            read_bounded(
                &path.join(INDEXED_TILE_ATTRIBUTES_FILE),
                MAX_INDEXED_TILE_ATTRIBUTES_FILE_BYTES,
            )
        })
        .transpose()?;
    let screen_curve_bank_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == SCREEN_CURVE_BANK_ID)
        .then(|| {
            read_bounded(
                &path.join(SCREEN_CURVE_BANK_FILE),
                MAX_SCREEN_CURVE_BANK_FILE_BYTES,
            )
        })
        .transpose()?;
    let full_screen_map_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == FULL_SCREEN_MAP_ID)
        .then(|| {
            read_bounded(
                &path.join(FULL_SCREEN_MAP_FILE),
                MAX_FULL_SCREEN_MAP_FILE_BYTES,
            )
        })
        .transpose()?;
    let save_crc32_table_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == SAVE_CRC32_TABLE_ID)
        .then(|| {
            read_bounded(
                &path.join(SAVE_CRC32_TABLE_FILE),
                MAX_SAVE_CRC32_TABLE_FILE_BYTES,
            )
        })
        .transpose()?;
    let screen_effect_motion_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == SCREEN_EFFECT_MOTION_ID)
        .then(|| {
            read_bounded(
                &path.join(SCREEN_EFFECT_MOTION_FILE),
                MAX_SCREEN_EFFECT_MOTION_FILE_BYTES,
            )
        })
        .transpose()?;
    let localized_inline_ui_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == LOCALIZED_INLINE_UI_ID)
        .then(|| {
            read_bounded(
                &path.join(LOCALIZED_INLINE_UI_FILE),
                MAX_LOCALIZED_INLINE_UI_FILE_BYTES,
            )
        })
        .transpose()?;
    let direct_rectangle_bank_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == DIRECT_RECTANGLE_BANK_ID)
        .then(|| {
            read_bounded(
                &path.join(DIRECT_RECTANGLE_BANK_FILE),
                MAX_DIRECT_RECTANGLE_BANK_FILE_BYTES,
            )
        })
        .transpose()?;
    let queued_matrix_sources_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == QUEUED_MATRIX_SOURCES_ID)
        .then(|| {
            read_bounded(
                &path.join(QUEUED_MATRIX_SOURCES_FILE),
                MAX_QUEUED_MATRIX_SOURCES_FILE_BYTES,
            )
        })
        .transpose()?;
    let menu_selection_banks_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == MENU_SELECTION_BANKS_ID)
        .then(|| {
            read_bounded(
                &path.join(MENU_SELECTION_BANKS_FILE),
                MAX_MENU_SELECTION_BANKS_FILE_BYTES,
            )
        })
        .transpose()?;
    let flash_and_division_tables_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == FLASH_AND_DIVISION_TABLES_ID)
        .then(|| {
            read_bounded(
                &path.join(FLASH_AND_DIVISION_TABLES_FILE),
                MAX_FLASH_AND_DIVISION_TABLES_FILE_BYTES,
            )
        })
        .transpose()?;
    let indexed_pair_membership_tables_bytes = manifest
        .coverage
        .iter()
        .any(|id| id == INDEXED_PAIR_MEMBERSHIP_TABLES_ID)
        .then(|| {
            read_bounded(
                &path.join(INDEXED_PAIR_MEMBERSHIP_TABLES_FILE),
                MAX_INDEXED_PAIR_MEMBERSHIP_TABLES_FILE_BYTES,
            )
        })
        .transpose()?;
    let indexed_graphics_bytes=manifest.coverage.iter().any(|id|id==INDEXED_GRAPHICS_ID).then(||read_bounded(&path.join(INDEXED_GRAPHICS_FILE),MAX_INDEXED_GRAPHICS_FILE_BYTES)).transpose()?;
    let world_records38_bytes=manifest.coverage.iter().any(|id|id==WORLD_RECORDS38_ID).then(||read_bounded(&path.join(WORLD_RECORDS38_FILE),MAX_WORLD_RECORDS38_FILE_BYTES)).transpose()?;
    let parameter_records27_bytes=manifest.coverage.iter().any(|id|id==PARAMETER_RECORDS27_ID).then(||read_bounded(&path.join(PARAMETER_RECORDS27_FILE),MAX_PARAMETER_RECORDS27_FILE_BYTES)).transpose()?;
    let event_records12_bytes=manifest.coverage.iter().any(|id|id==EVENT_RECORDS12_ID).then(||read_bounded(&path.join(EVENT_RECORDS12_FILE),MAX_EVENT_RECORDS12_FILE_BYTES)).transpose()?;
    let selection_byte_tables_bytes=manifest.coverage.iter().any(|id|id==SELECTION_BYTE_TABLES_ID).then(||read_bounded(&path.join(SELECTION_BYTE_TABLES_FILE),MAX_SELECTION_BYTE_TABLES_FILE_BYTES)).transpose()?;
    let mission_records70_bytes=manifest.coverage.iter().any(|id|id==MISSION_RECORDS70_ID).then(||read_bounded(&path.join(MISSION_RECORDS70_FILE),MAX_MISSION_RECORDS70_FILE_BYTES)).transpose()?;
    let conditional_records8_bytes=manifest.coverage.iter().any(|id|id==CONDITIONAL_RECORDS8_ID).then(||read_bounded(&path.join(CONDITIONAL_RECORDS8_FILE),MAX_CONDITIONAL_RECORDS8_FILE_BYTES)).transpose()?;
    let records4_bytes=manifest.coverage.iter().any(|id|id==RECORDS4_ID).then(||read_bounded(&path.join(RECORDS4_FILE),MAX_RECORDS4_FILE_BYTES)).transpose()?;
    let metadata28_bytes=manifest.coverage.iter().any(|id|id==METADATA28_ID).then(||read_bounded(&path.join(METADATA28_FILE),MAX_METADATA28_FILE_BYTES)).transpose()?;
    let encounter_coordinates_bytes=manifest.coverage.iter().any(|id|id==ENCOUNTER_COORDINATES_ID).then(||read_bounded(&path.join(ENCOUNTER_COORDINATES_FILE),MAX_ENCOUNTER_COORDINATES_FILE_BYTES)).transpose()?;
    let encounter_unit_templates_bytes=manifest.coverage.iter().any(|id|id==ENCOUNTER_UNIT_TEMPLATES_ID)
        .then(||read_bounded(&path.join(ENCOUNTER_UNIT_TEMPLATES_FILE),MAX_ENCOUNTER_UNIT_TEMPLATES_FILE_BYTES)).transpose()?;
    let encounter_headers_bytes=manifest.coverage.iter().any(|id|id==ENCOUNTER_HEADERS_ID)
        .then(||read_bounded(&path.join(ENCOUNTER_HEADERS_FILE),MAX_ENCOUNTER_HEADERS_FILE_BYTES)).transpose()?;
    let world_roads_bytes=manifest.coverage.iter().any(|id|id==WORLD_ROADS_ID)
        .then(||read_bounded(&path.join(WORLD_ROADS_FILE),MAX_WORLD_ROADS_FILE_BYTES)).transpose()?;
    let world_nodes_bytes=manifest.coverage.iter().any(|id|id==WORLD_NODES_ID)
        .then(||read_bounded(&path.join(WORLD_NODES_FILE),MAX_WORLD_NODES_FILE_BYTES)).transpose()?;
    let word_task_obj_animations_bytes=manifest.coverage.iter().any(|id|id==WORD_TASK_OBJ_ANIMATIONS_ID)
        .then(||read_bounded(&path.join(WORD_TASK_OBJ_ANIMATIONS_FILE),MAX_WORD_TASK_OBJ_ANIMATIONS_FILE_BYTES)).transpose()?;
    let map_raster_palettes_bytes=manifest.coverage.iter().any(|id|id==MAP_RASTER_PALETTES_ID)
        .then(||read_bounded(&path.join(MAP_RASTER_PALETTES_FILE),MAX_MAP_RASTER_PALETTES_FILE_BYTES)).transpose()?;
    let auxiliary_commands_bytes=manifest.coverage.iter().any(|id|id==AUXILIARY_COMMANDS_ID)
        .then(||read_bounded(&path.join(AUXILIARY_COMMANDS_FILE),MAX_AUXILIARY_COMMANDS_FILE_BYTES)).transpose()?;
    let auxiliary_archive_bytes=manifest.coverage.iter().any(|id|id==AUXILIARY_ARCHIVE_ID)
        .then(||read_bounded(&path.join(AUXILIARY_ARCHIVE_FILE),MAX_AUXILIARY_ARCHIVE_FILE_BYTES)).transpose()?;
    check_dataset_budget(
        manifest_bytes.len(),
        obj_bytes.len(),
        bg_bytes.len(),
        palette_bytes.len(),
        alternate_palette_bytes.len(),
        packet_program_bytes.len(),
        main_graphic_bytes.as_ref().map_or(0, Vec::len),
        transfer_bytes.as_ref().map_or(0, Vec::len),
        short_text_bytes.as_ref().map_or(0, Vec::len),
        text_catalog_bytes.as_ref().map_or(0, Vec::len),
        font_bank_bytes.as_ref().map_or(0, Vec::len),
        name_keyboard_bytes.as_ref().map_or(0, Vec::len),
        obj_list_bytes.as_ref().map_or(0, Vec::len),
        obj_animation_bytes.as_ref().map_or(0, Vec::len),
        obj_graphic_bytes.as_ref().map_or(0, Vec::len),
        ui_palette_bytes.as_ref().map_or(0, Vec::len),
        ui_graphic_bytes.as_ref().map_or(0, Vec::len),
        item_bytes.as_ref().map_or(0, Vec::len),
        item_link_bytes.as_ref().map_or(0, Vec::len),
        metadata16_bytes.as_ref().map_or(0, Vec::len),
        metadata52_bytes.as_ref().map_or(0, Vec::len),
        metadata4_bytes.as_ref().map_or(0, Vec::len),
        metadata2_bytes.as_ref().map_or(0, Vec::len),
        default48_bytes.as_ref().map_or(0, Vec::len),
        constructor_alternates_bytes.as_ref().map_or(0, Vec::len),
        metadata14_bytes.as_ref().map_or(0, Vec::len),
        metadata12_bytes.as_ref().map_or(0, Vec::len),
        global_pair_flags_bytes.as_ref().map_or(0, Vec::len),
        evaluation_parameters_bytes.as_ref().map_or(0, Vec::len),
        progression_rewards_bytes.as_ref().map_or(0, Vec::len),
        progression_gates_bytes.as_ref().map_or(0, Vec::len),
        progression_selection_gates_bytes.as_ref().map_or(0, Vec::len),
        aggregate_flag_keys_bytes.as_ref().map_or(0, Vec::len),
        trade_parameters_bytes.as_ref().map_or(0, Vec::len),
        item_effect_parameters_bytes.as_ref().map_or(0, Vec::len),
        audio_directory_bytes.as_ref().map_or(0, Vec::len),
        audio_tones_bytes.as_ref().map_or(0, Vec::len),
        audio_sequences_bytes.as_ref().map_or(0, Vec::len),
        audio_driver_bytes.as_ref().map_or(0, Vec::len),
        palette_effect_dispatch_bytes.as_ref().map_or(0, Vec::len),
        palette_programs_bytes.as_ref().map_or(0, Vec::len),
        blend_programs_bytes.as_ref().map_or(0, Vec::len),
        task_descriptors_bytes.as_ref().map_or(0, Vec::len),
        effect_event_directories_bytes.as_ref().map_or(0, Vec::len),
        script_commands_bytes.as_ref().map_or(0, Vec::len),
        script_archive_bytes.as_ref().map_or(0, Vec::len),
        script_text_bytes.as_ref().map_or(0, Vec::len),
        script_coordinates_bytes.as_ref().map_or(0, Vec::len),
        ui_choice_lists_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_initial_pose_bytes.as_ref().map_or(0, Vec::len),
        color_mode_palettes_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_equipment_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_normal_battle_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_alternate_battle_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_script_special_normal_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_script_special_alternate_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_script_override_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_script_registry_special_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_script_registry_generic_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_property_words_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_byte_property_words_bytes.as_ref().map_or(0, Vec::len),
        unit_obj_ffff_reader_fields_bytes.as_ref().map_or(0, Vec::len),
        slot_job_lookup_bytes.as_ref().map_or(0, Vec::len),
        observed_task_parameters_bytes.as_ref().map_or(0, Vec::len),
        constructor_obj_animation_bytes.as_ref().map_or(0, Vec::len),
        task_cycle_deltas_bytes.as_ref().map_or(0, Vec::len),
        word_task_obj_animations_bytes.as_ref().map_or(0, Vec::len),
        world_nodes_bytes.as_ref().map_or(0, Vec::len),
        world_roads_bytes.as_ref().map_or(0, Vec::len),
        encounter_headers_bytes.as_ref().map_or(0, Vec::len),
        encounter_unit_templates_bytes.as_ref().map_or(0, Vec::len),
        encounter_coordinates_bytes.as_ref().map_or(0, Vec::len),
        metadata28_bytes.as_ref().map_or(0, Vec::len),
        records4_bytes.as_ref().map_or(0, Vec::len),
        conditional_records8_bytes.as_ref().map_or(0, Vec::len),
        mission_records70_bytes.as_ref().map_or(0, Vec::len),
        selection_byte_tables_bytes.as_ref().map_or(0, Vec::len),
        event_records12_bytes.as_ref().map_or(0, Vec::len),
        parameter_records27_bytes.as_ref().map_or(0, Vec::len),
        world_records38_bytes.as_ref().map_or(0, Vec::len),
        indexed_graphics_bytes.as_ref().map_or(0, Vec::len),
        ui_raw_transfers_bytes.as_ref().map_or(0, Vec::len),
        dynamic_raw_fragments_bytes.as_ref().map_or(0, Vec::len),
        conditional_four_byte_lookup_bytes.as_ref().map_or(0, Vec::len),
        conditional_packed_lookup_bytes.as_ref().map_or(0, Vec::len),
        conditional_descriptor_banks_bytes.as_ref().map_or(0, Vec::len),
        conditional_descriptor_bank_zero_bytes.as_ref().map_or(0, Vec::len),
        conditional_property_masks_bytes.as_ref().map_or(0, Vec::len),
        compact_obj_animations_bytes.as_ref().map_or(0, Vec::len),
        secondary_compact_obj_animations_bytes.as_ref().map_or(0, Vec::len),
        tertiary_compact_obj_animations_bytes.as_ref().map_or(0, Vec::len),
        quaternary_compact_obj_animations_bytes.as_ref().map_or(0, Vec::len),
        quinary_compact_obj_animations_bytes.as_ref().map_or(0, Vec::len),
        senary_compact_obj_animations_bytes.as_ref().map_or(0, Vec::len),
        septenary_compact_obj_animations_bytes.as_ref().map_or(0, Vec::len),
        octonary_compact_obj_animations_bytes.as_ref().map_or(0, Vec::len),
        ui_context_templates_bytes.as_ref().map_or(0, Vec::len),
        compact_obj_catalog_bytes.as_ref().map_or(0, Vec::len),
        layered_obj_animations_bytes.as_ref().map_or(0, Vec::len),
        audio_extended_dispatch_bytes.as_ref().map_or(0, Vec::len),
        conditional_item_parameters_bytes.as_ref().map_or(0, Vec::len),
        range_lookup_bytes.as_ref().map_or(0, Vec::len),
        tilemap_geometry_bytes.as_ref().map_or(0, Vec::len),
        script39_registry_poses_bytes.as_ref().map_or(0, Vec::len),
        script39_special_poses_bytes.as_ref().map_or(0, Vec::len),
        direct_indexed_graphics_bytes.as_ref().map_or(0, Vec::len),
        direct_indexed_dictionary_bytes.as_ref().map_or(0, Vec::len),
        context_callback_descriptor_bytes.as_ref().map_or(0, Vec::len),
        conditional_language_pair_bytes.as_ref().map_or(0, Vec::len),
        text_reader_registry_bytes.as_ref().map_or(0, Vec::len),
        conditional_substitution_words_bytes.as_ref().map_or(0, Vec::len),
        display_control_tables_bytes.as_ref().map_or(0, Vec::len),
        compact_primary_alias_bytes.as_ref().map_or(0, Vec::len),
        observed_lz_bytes.as_ref().map_or(0, Vec::len),
        map_raster_palettes_bytes.as_ref().map_or(0, Vec::len),
        auxiliary_commands_bytes.as_ref().map_or(0, Vec::len),
        auxiliary_archive_bytes.as_ref().map_or(0, Vec::len),
        constructor_template64_bytes.as_ref().map_or(0, Vec::len),
        observed_tilemap_bytes.as_ref().map_or(0, Vec::len),
        observed_tilemap_descriptor_bytes.as_ref().map_or(0, Vec::len),
        observed_tilemap_row_bytes.as_ref().map_or(0, Vec::len),
        dma_register_directories_bytes.as_ref().map_or(0, Vec::len),
        iwram_memory_helpers_bytes.as_ref().map_or(0, Vec::len),
        adjacent_offset_tables_bytes.as_ref().map_or(0, Vec::len),
        indexed_records16_bytes.as_ref().map_or(0, Vec::len),
        indexed_words_3959_bytes.as_ref().map_or(0, Vec::len),
        thumb_switch_tables_bytes.as_ref().map_or(0, Vec::len),
        thumb_pc_literals_bytes.as_ref().map_or(0, Vec::len),
        copied_halfword_lookups_bytes.as_ref().map_or(0, Vec::len),
        indexed_halfwords_39a5_bytes.as_ref().map_or(0, Vec::len),
        script_byte_lookup_3ad_bytes.as_ref().map_or(0, Vec::len),
        soil_scene_records_bytes.as_ref().map_or(0, Vec::len),
        soil_indirect_records_bytes.as_ref().map_or(0, Vec::len),
        soil_indexed_bytes_bytes.as_ref().map_or(0, Vec::len),
        soil_compact_record_bytes.as_ref().map_or(0, Vec::len),
        soil_scoped_values_bytes.as_ref().map_or(0, Vec::len),
        soil_remaining_rectangles_bytes.as_ref().map_or(0, Vec::len),
        firaga_copied_matrices_bytes.as_ref().map_or(0, Vec::len),
        firaga_compact_cells_bytes.as_ref().map_or(0, Vec::len),
        firaga_indexed_obj_bank_bytes.as_ref().map_or(0, Vec::len),
        firaga_compact_obj_bank_bytes.as_ref().map_or(0, Vec::len),
        firaga_adjacent_compact_obj_bank_bytes.as_ref().map_or(0, Vec::len),
        firaga_6c12c8_obj_bank_bytes.as_ref().map_or(0, Vec::len),
        firaga_transfer_program_bytes.as_ref().map_or(0, Vec::len),
        firaga_palette_rows_bytes.as_ref().map_or(0, Vec::len),
        firaga_stack_initialization_bytes.as_ref().map_or(0, Vec::len),
        firaga_queued_transfer_bytes.as_ref().map_or(0, Vec::len),
        white_flowers_signed_bytes_bytes.as_ref().map_or(0, Vec::len),
        white_flowers_isolated_values_bytes.as_ref().map_or(0, Vec::len),
        tilemap_transfer_directory_bytes.as_ref().map_or(0, Vec::len),
        indexed_tilemap_controls_bytes.as_ref().map_or(0, Vec::len),
        tilemap_stream_bank_bytes.as_ref().map_or(0, Vec::len),
        tilemap_transfer_lz77_bytes.as_ref().map_or(0, Vec::len),
        tilemap_type3_bytes.as_ref().map_or(0, Vec::len),
        tilemap_type2_bytes.as_ref().map_or(0, Vec::len),
        tilemap_direct_bytes.as_ref().map_or(0, Vec::len),
        compact_cell_bank_bytes.as_ref().map_or(0, Vec::len),
        background_effect_graphics_bytes.as_ref().map_or(0, Vec::len),
        localized_obj_animation_banks_bytes.as_ref().map_or(0, Vec::len),
        background_screen_banks_bytes.as_ref().map_or(0, Vec::len),
        physical_audio_banks_bytes.as_ref().map_or(0, Vec::len),
        physical_compact_obj_region_bytes.as_ref().map_or(0, Vec::len),
        screen_update_table_bytes.as_ref().map_or(0, Vec::len),
        counted_effect_table_bytes.as_ref().map_or(0, Vec::len),
        grouped_selection_table_bytes.as_ref().map_or(0, Vec::len),
        fixed_screen_map_bytes.as_ref().map_or(0, Vec::len),
        localized_layout_table_bytes.as_ref().map_or(0, Vec::len),
        direct_rectangle_directory_bytes.as_ref().map_or(0, Vec::len),
        indexed_ui_tilemaps_bytes.as_ref().map_or(0, Vec::len),
        map_height_digits_bytes.as_ref().map_or(0, Vec::len),
        queued_ui_maps_bytes.as_ref().map_or(0, Vec::len),
        physical_unit_obj_bank_bytes.as_ref().map_or(0, Vec::len),
        screen_palette_bank_bytes.as_ref().map_or(0, Vec::len),
        indexed_tile_attributes_bytes.as_ref().map_or(0, Vec::len),
        screen_curve_bank_bytes.as_ref().map_or(0, Vec::len),
        full_screen_map_bytes.as_ref().map_or(0, Vec::len),
        save_crc32_table_bytes.as_ref().map_or(0, Vec::len),
        screen_effect_motion_bytes.as_ref().map_or(0, Vec::len),
        localized_inline_ui_bytes.as_ref().map_or(0, Vec::len),
        direct_rectangle_bank_bytes.as_ref().map_or(0, Vec::len),
        queued_matrix_sources_bytes.as_ref().map_or(0, Vec::len),
        menu_selection_banks_bytes.as_ref().map_or(0, Vec::len),
        flash_and_division_tables_bytes.as_ref().map_or(0, Vec::len),
        indexed_pair_membership_tables_bytes.as_ref().map_or(0, Vec::len),
    )?;
    let dimensions = parse(&obj_bytes, "OBJ dimensions")?;
    let background = parse_background(&bg_bytes)?;
    let palettes = parse_palettes(&palette_bytes)?;
    let alternate_palettes = parse_alternate_palettes(&alternate_palette_bytes)?;
    let packet_programs = parse_packet_programs(&packet_program_bytes)?;
    let main_graphics = main_graphic_bytes.as_deref().map(parse_main_graphics).transpose()?;
    let transfers = transfer_bytes.as_deref().map(parse_transfers).transpose()?;
    let short_texts = short_text_bytes.as_deref().map(parse_short_texts).transpose()?;
    let text_catalogs = text_catalog_bytes.as_deref().map(parse_text_catalogs).transpose()?;
    let font_bank = font_bank_bytes.as_deref().map(parse_font_bank).transpose()?;
    let name_keyboard = name_keyboard_bytes.as_deref().map(parse_name_keyboard).transpose()?;
    let obj_lists = obj_list_bytes.as_deref().map(parse_obj_lists).transpose()?;
    let obj_animations = obj_animation_bytes.as_deref().map(parse_obj_animations).transpose()?;
    let obj_graphics = obj_graphic_bytes.as_deref().map(parse_obj_graphics).transpose()?;
    let ui_palettes = ui_palette_bytes.as_deref().map(parse_ui_palettes).transpose()?;
    let ui_graphics = ui_graphic_bytes.as_deref().map(parse_ui_graphics).transpose()?;
    let items = item_bytes.as_deref().map(parse_items).transpose()?;
    let item_links=item_link_bytes.as_deref().map(parse_item_links).transpose()?;
    let metadata16=metadata16_bytes.as_deref().map(parse_metadata16).transpose()?;
    let metadata52=metadata52_bytes.as_deref().map(parse_metadata52).transpose()?;
    let metadata4=metadata4_bytes.as_deref().map(parse_metadata4).transpose()?;
    let metadata2=metadata2_bytes.as_deref().map(parse_metadata2).transpose()?;
    let default48=default48_bytes.as_deref().map(parse_default48).transpose()?;
    let constructor_alternates=constructor_alternates_bytes.as_deref().map(parse_constructor_alternates).transpose()?;
    let metadata14=metadata14_bytes.as_deref().map(parse_metadata14).transpose()?;
    let metadata12=metadata12_bytes.as_deref().map(parse_metadata12).transpose()?;
    let global_pair_flags=global_pair_flags_bytes.as_deref().map(parse_global_pair_flags).transpose()?;
    let evaluation_parameters=evaluation_parameters_bytes.as_deref().map(parse_evaluation_parameters).transpose()?;
    let progression_rewards=progression_rewards_bytes.as_deref().map(parse_progression_rewards).transpose()?;
    let progression_gates=progression_gates_bytes.as_deref().map(parse_progression_gates).transpose()?;
    let progression_selection_gates=progression_selection_gates_bytes.as_deref().map(parse_progression_selection_gates).transpose()?;
    let aggregate_flag_keys=aggregate_flag_keys_bytes.as_deref().map(parse_aggregate_flag_keys).transpose()?;
    let trade_parameters=trade_parameters_bytes.as_deref().map(parse_trade_parameters).transpose()?;
    let item_effect_parameters=item_effect_parameters_bytes.as_deref().map(parse_item_effect_parameters).transpose()?;
    let audio_directory=audio_directory_bytes.as_deref().map(parse_audio_directory).transpose()?;
    let audio_tones=audio_tones_bytes.as_deref().map(parse_audio_tones).transpose()?;
    let audio_sequences=audio_sequences_bytes.as_deref().map(parse_audio_sequences).transpose()?;
    let audio_driver=audio_driver_bytes.as_deref().map(parse_audio_driver).transpose()?;
    let palette_effect_dispatch=palette_effect_dispatch_bytes.as_deref().map(parse_palette_effect_dispatch).transpose()?;
    let palette_programs=palette_programs_bytes.as_deref().map(parse_palette_programs).transpose()?;
    let blend_programs=blend_programs_bytes.as_deref().map(parse_blend_programs).transpose()?;
    let task_descriptors=task_descriptors_bytes.as_deref().map(parse_task_descriptors).transpose()?;
    let effect_event_directories=effect_event_directories_bytes.as_deref().map(parse_effect_event_directories).transpose()?;
    let script_commands=script_commands_bytes.as_deref().map(parse_script_commands).transpose()?;
    let script_archive=script_archive_bytes.as_deref().map(parse_script_archive).transpose()?;
    let script_text=script_text_bytes.as_deref().map(parse_script_text).transpose()?;
    let script_coordinates=script_coordinates_bytes.as_deref().map(parse_script_coordinates).transpose()?;
    let ui_choice_lists=ui_choice_lists_bytes.as_deref().map(parse_ui_choice_lists).transpose()?;
    let unit_obj_initial_pose=unit_obj_initial_pose_bytes.as_deref().map(parse_unit_obj_initial_pose).transpose()?;
    let color_mode_palettes=color_mode_palettes_bytes.as_deref().map(parse_color_mode_palettes).transpose()?;
    let unit_obj_equipment=unit_obj_equipment_bytes.as_deref().map(parse_unit_obj_equipment).transpose()?;
    let unit_obj_normal_battle=unit_obj_normal_battle_bytes.as_deref().map(parse_unit_obj_normal_battle).transpose()?;
    let unit_obj_alternate_battle=unit_obj_alternate_battle_bytes.as_deref().map(parse_unit_obj_alternate_battle).transpose()?;
    let unit_obj_script_special_normal=unit_obj_script_special_normal_bytes.as_deref().map(parse_unit_obj_script_special_normal).transpose()?;
    let unit_obj_script_special_alternate=unit_obj_script_special_alternate_bytes.as_deref().map(parse_unit_obj_script_special_alternate).transpose()?;
    let unit_obj_script_override=unit_obj_script_override_bytes.as_deref().map(parse_unit_obj_script_override).transpose()?;
    let unit_obj_script_registry_special=unit_obj_script_registry_special_bytes.as_deref().map(parse_unit_obj_script_registry_special).transpose()?;
    let unit_obj_script_registry_generic=unit_obj_script_registry_generic_bytes.as_deref().map(parse_unit_obj_script_registry_generic).transpose()?;
    let unit_obj_property_words=unit_obj_property_words_bytes.as_deref().map(parse_unit_obj_property_words).transpose()?;
    let unit_obj_byte_property_words=unit_obj_byte_property_words_bytes.as_deref().map(parse_unit_obj_byte_property_words).transpose()?;
    let unit_obj_ffff_reader_fields=unit_obj_ffff_reader_fields_bytes.as_deref().map(parse_unit_obj_ffff_reader_fields).transpose()?;
    let slot_job_lookup=slot_job_lookup_bytes.as_deref().map(parse_slot_job_lookup).transpose()?;
    let observed_task_parameters=observed_task_parameters_bytes.as_deref().map(parse_observed_task_parameters).transpose()?;
    let constructor_obj_animation=constructor_obj_animation_bytes.as_deref().map(parse_constructor_obj_animation).transpose()?;
    let task_cycle_deltas=task_cycle_deltas_bytes.as_deref().map(parse_task_cycle_deltas).transpose()?;
    let ui_raw_transfers=ui_raw_transfers_bytes.as_deref().map(parse_ui_raw_transfers).transpose()?;
    let dynamic_raw_fragments=dynamic_raw_fragments_bytes.as_deref().map(parse_dynamic_raw_fragments).transpose()?;
    let conditional_four_byte_lookup=conditional_four_byte_lookup_bytes.as_deref().map(parse_conditional_four_byte_lookup).transpose()?;
    let conditional_packed_lookup=conditional_packed_lookup_bytes.as_deref().map(parse_conditional_packed_lookup).transpose()?;
    let conditional_descriptor_banks=conditional_descriptor_banks_bytes.as_deref().map(parse_conditional_descriptor_banks).transpose()?;
    let conditional_descriptor_bank_zero=conditional_descriptor_bank_zero_bytes.as_deref().map(parse_conditional_descriptor_bank_zero).transpose()?;
    let conditional_property_masks=conditional_property_masks_bytes.as_deref().map(parse_conditional_property_masks).transpose()?;
    let compact_obj_animations=compact_obj_animations_bytes.as_deref().map(parse_compact_obj_animations).transpose()?;
    let secondary_compact_obj_animations=secondary_compact_obj_animations_bytes.as_deref().map(parse_secondary_compact_obj_animations).transpose()?;
    let tertiary_compact_obj_animations=tertiary_compact_obj_animations_bytes.as_deref().map(parse_tertiary_compact_obj_animations).transpose()?;
    let quaternary_compact_obj_animations=quaternary_compact_obj_animations_bytes.as_deref().map(parse_quaternary_compact_obj_animations).transpose()?;
    let quinary_compact_obj_animations=quinary_compact_obj_animations_bytes.as_deref().map(parse_quinary_compact_obj_animations).transpose()?;
    let senary_compact_obj_animations=senary_compact_obj_animations_bytes.as_deref().map(parse_senary_compact_obj_animations).transpose()?;
    let septenary_compact_obj_animations=septenary_compact_obj_animations_bytes.as_deref().map(parse_septenary_compact_obj_animations).transpose()?;
    let octonary_compact_obj_animations=octonary_compact_obj_animations_bytes.as_deref().map(parse_octonary_compact_obj_animations).transpose()?;
    let ui_context_templates=ui_context_templates_bytes.as_deref().map(parse_ui_context_templates).transpose()?;
    let compact_obj_catalog=compact_obj_catalog_bytes.as_deref().map(parse_compact_obj_catalog).transpose()?;
    let layered_obj_animations=layered_obj_animations_bytes.as_deref().map(parse_layered_obj_animations).transpose()?;
    let audio_extended_dispatch=audio_extended_dispatch_bytes.as_deref().map(parse_audio_extended_dispatch).transpose()?;
    let conditional_item_parameters=conditional_item_parameters_bytes.as_deref().map(parse_conditional_item_parameters).transpose()?;
    let range_lookup=range_lookup_bytes.as_deref().map(parse_range_lookup).transpose()?;
    let tilemap_geometry=tilemap_geometry_bytes.as_deref().map(parse_tilemap_geometry).transpose()?;
    let script39_registry_poses=script39_registry_poses_bytes.as_deref().map(parse_script39_registry_poses).transpose()?;
    let script39_special_poses=script39_special_poses_bytes.as_deref().map(parse_script39_special_poses).transpose()?;
    let direct_indexed_graphics=direct_indexed_graphics_bytes.as_deref().map(parse_direct_indexed_graphics).transpose()?;
    let direct_indexed_dictionary=direct_indexed_dictionary_bytes.as_deref().map(parse_direct_indexed_dictionary).transpose()?;
    let context_callback_descriptor=context_callback_descriptor_bytes.as_deref().map(parse_context_callback_descriptor).transpose()?;
    let conditional_language_pair=conditional_language_pair_bytes.as_deref().map(parse_conditional_language_pair).transpose()?;
    let text_reader_registry=text_reader_registry_bytes.as_deref().map(parse_text_reader_registry).transpose()?;
    let conditional_substitution_words=conditional_substitution_words_bytes.as_deref().map(parse_conditional_substitution_words).transpose()?;
    let display_control_tables=display_control_tables_bytes.as_deref().map(parse_display_control_tables).transpose()?;
    let compact_primary_alias=compact_primary_alias_bytes.as_deref().map(parse_compact_primary_alias).transpose()?;
    let observed_lz=observed_lz_bytes.as_deref().map(parse_observed_lz).transpose()?;
    let constructor_template64=constructor_template64_bytes.as_deref().map(parse_constructor_template64).transpose()?;
    let observed_tilemap=observed_tilemap_bytes.as_deref().map(parse_observed_tilemap).transpose()?;
    let observed_tilemap_descriptor=observed_tilemap_descriptor_bytes.as_deref().map(parse_observed_tilemap_descriptor).transpose()?;
    let observed_tilemap_row=observed_tilemap_row_bytes.as_deref().map(parse_observed_tilemap_row).transpose()?;
    let dma_register_directories=dma_register_directories_bytes.as_deref().map(parse_dma_register_directories).transpose()?;
    let iwram_memory_helpers=iwram_memory_helpers_bytes.as_deref().map(parse_iwram_memory_helpers).transpose()?;
    let adjacent_offset_tables=adjacent_offset_tables_bytes.as_deref().map(parse_adjacent_offset_tables).transpose()?;
    let indexed_records16=indexed_records16_bytes.as_deref().map(parse_indexed_records16).transpose()?;
    let indexed_words_3959=indexed_words_3959_bytes.as_deref().map(parse_indexed_words_3959).transpose()?;
    let thumb_switch_tables=thumb_switch_tables_bytes.as_deref().map(parse_thumb_switch_tables).transpose()?;
    let thumb_pc_literals=thumb_pc_literals_bytes.as_deref().map(parse_thumb_pc_literals).transpose()?;
    let copied_halfword_lookups=copied_halfword_lookups_bytes.as_deref().map(parse_copied_halfword_lookups).transpose()?;
    let indexed_halfwords_39a5=indexed_halfwords_39a5_bytes.as_deref().map(parse_indexed_halfwords_39a5).transpose()?;
    let script_byte_lookup_3ad=script_byte_lookup_3ad_bytes.as_deref().map(parse_script_byte_lookup_3ad).transpose()?;
    let soil_scene_records=soil_scene_records_bytes.as_deref().map(parse_soil_scene_records).transpose()?;
    let soil_indirect_records=soil_indirect_records_bytes.as_deref().map(parse_soil_indirect_records).transpose()?;
    let soil_indexed_bytes=soil_indexed_bytes_bytes.as_deref().map(parse_soil_indexed_bytes).transpose()?;
    let soil_compact_record=soil_compact_record_bytes.as_deref().map(parse_soil_compact_record).transpose()?;
    let soil_scoped_values=soil_scoped_values_bytes.as_deref().map(parse_soil_scoped_values).transpose()?;
    let soil_remaining_rectangles=soil_remaining_rectangles_bytes.as_deref().map(parse_soil_remaining_rectangles).transpose()?;
    let firaga_copied_matrices=firaga_copied_matrices_bytes.as_deref().map(parse_firaga_copied_matrices).transpose()?;
    let firaga_compact_cells=firaga_compact_cells_bytes.as_deref().map(parse_firaga_compact_cells).transpose()?;
    let firaga_indexed_obj_bank=firaga_indexed_obj_bank_bytes.as_deref().map(parse_firaga_indexed_obj_bank).transpose()?;
    let firaga_compact_obj_bank=firaga_compact_obj_bank_bytes.as_deref().map(parse_firaga_compact_obj_bank).transpose()?;
    let firaga_adjacent_compact_obj_bank=firaga_adjacent_compact_obj_bank_bytes.as_deref().map(parse_firaga_adjacent_compact_obj_bank).transpose()?;
    let firaga_6c12c8_obj_bank=firaga_6c12c8_obj_bank_bytes.as_deref().map(parse_firaga_6c12c8_obj_bank).transpose()?;
    let firaga_transfer_program=firaga_transfer_program_bytes.as_deref().map(parse_firaga_transfer_program).transpose()?;
    let firaga_palette_rows=firaga_palette_rows_bytes.as_deref().map(parse_firaga_palette_rows).transpose()?;
    let firaga_stack_initialization=firaga_stack_initialization_bytes.as_deref().map(parse_firaga_stack_initialization).transpose()?;
    let firaga_queued_transfer=firaga_queued_transfer_bytes.as_deref().map(parse_firaga_queued_transfer).transpose()?;
    let white_flowers_signed_bytes=white_flowers_signed_bytes_bytes.as_deref().map(parse_white_flowers_signed_bytes).transpose()?;
    let white_flowers_isolated_values=white_flowers_isolated_values_bytes.as_deref().map(parse_white_flowers_isolated_values).transpose()?;
    let tilemap_transfer_directory = tilemap_transfer_directory_bytes.as_deref()
        .map(parse_tilemap_transfer_directory).transpose()?;
    let indexed_tilemap_controls = indexed_tilemap_controls_bytes.as_deref()
        .map(serde_json::from_slice).transpose()
        .map_err(|error| format!("Invalid indexed tilemap controls: {error}"))?;
    let indexed_graphics=indexed_graphics_bytes.as_deref().map(parse_indexed_graphics).transpose()?;
    let world_records38=world_records38_bytes.as_deref().map(parse_world_records38).transpose()?;
    let parameter_records27=parameter_records27_bytes.as_deref().map(parse_parameter_records27).transpose()?;
    let event_records12=event_records12_bytes.as_deref().map(parse_event_records12).transpose()?;
    let selection_byte_tables=selection_byte_tables_bytes.as_deref().map(parse_selection_byte_tables).transpose()?;
    let mission_records70=mission_records70_bytes.as_deref().map(parse_mission_records70).transpose()?;
    let conditional_records8=conditional_records8_bytes.as_deref().map(parse_conditional_records8).transpose()?;
    let records4=records4_bytes.as_deref().map(parse_records4).transpose()?;
    let metadata28=metadata28_bytes.as_deref().map(parse_metadata28).transpose()?;
    let encounter_coordinates=encounter_coordinates_bytes.as_deref().map(parse_encounter_coordinates).transpose()?;
    let encounter_unit_templates=encounter_unit_templates_bytes.as_deref().map(parse_encounter_unit_templates).transpose()?;
    let encounter_headers=encounter_headers_bytes.as_deref().map(parse_encounter_headers).transpose()?;
    let world_roads=world_roads_bytes.as_deref().map(parse_world_roads).transpose()?;
    let world_nodes=world_nodes_bytes.as_deref().map(parse_world_nodes).transpose()?;
    let word_task_obj_animations=word_task_obj_animations_bytes.as_deref().map(parse_word_task_obj_animations).transpose()?;
    let map_raster_palettes=map_raster_palettes_bytes.as_deref().map(parse_map_raster_palettes).transpose()?;
    let auxiliary_commands=auxiliary_commands_bytes.as_deref().map(parse_auxiliary_commands).transpose()?;
    let auxiliary_archive=auxiliary_archive_bytes.as_deref().map(parse_auxiliary_archive).transpose()?;
    Ok(Dataset {
        manifest,
        dimensions,
        obj_bytes,
        background,
        bg_bytes,
        palettes,
        palette_bytes,
        alternate_palettes,
        alternate_palette_bytes,
        packet_programs,
        packet_program_bytes,
        main_graphics,
        main_graphic_bytes,
        transfers,
        transfer_bytes,
        short_texts,
        short_text_bytes,
        font_bank,
        font_bank_bytes,
        name_keyboard,
        name_keyboard_bytes,
        obj_lists,
        obj_list_bytes,
        obj_animations,
        obj_animation_bytes,
        obj_graphics,
        obj_graphic_bytes,
        ui_palettes,
        ui_palette_bytes,
        ui_graphics,
        ui_graphic_bytes,
        items,
        item_bytes,
        item_links,
        item_link_bytes,
        metadata16,
        metadata52,
        metadata4,
        metadata2,
        default48,
        constructor_alternates,
        metadata14,
        metadata12,
        global_pair_flags,
        evaluation_parameters,
        progression_rewards,
        progression_gates,
        progression_selection_gates,
        aggregate_flag_keys,
        trade_parameters,
        item_effect_parameters,
        audio_directory,
        audio_tones,
        audio_sequences,
        audio_driver,
        palette_effect_dispatch,
        palette_programs,
        blend_programs,
        task_descriptors,
        effect_event_directories,
        script_commands,
        script_archive,
        script_text,
        script_coordinates,
        ui_choice_lists,
        unit_obj_initial_pose,
        color_mode_palettes,
        unit_obj_equipment,
        unit_obj_normal_battle,
        unit_obj_alternate_battle,
        unit_obj_script_special_normal,
        unit_obj_script_special_alternate,
        unit_obj_script_override,
        unit_obj_script_registry_special,
        unit_obj_script_registry_generic,
        unit_obj_property_words,
        unit_obj_byte_property_words,
        unit_obj_ffff_reader_fields,
        slot_job_lookup,
        observed_task_parameters,
        constructor_obj_animation,
        task_cycle_deltas,
        word_task_obj_animations,
        world_nodes,
        world_roads,
        encounter_headers,
        encounter_unit_templates,
        encounter_coordinates,
        metadata28,
        records4,
        conditional_records8,
        mission_records70,
        selection_byte_tables,
        event_records12,
        parameter_records27,
        world_records38,
        indexed_graphics,
        ui_raw_transfers,
        dynamic_raw_fragments,
        conditional_four_byte_lookup,
        conditional_packed_lookup,
        conditional_descriptor_banks,
        conditional_descriptor_bank_zero,
        conditional_property_masks,
        compact_obj_animations,
        secondary_compact_obj_animations,
        tertiary_compact_obj_animations,
        quaternary_compact_obj_animations,
        quinary_compact_obj_animations,
        senary_compact_obj_animations,
        septenary_compact_obj_animations,
        octonary_compact_obj_animations,
        ui_context_templates,
        compact_obj_catalog,
        layered_obj_animations,
        audio_extended_dispatch,
        conditional_item_parameters,
        range_lookup,
        tilemap_geometry,
        script39_registry_poses,
        script39_special_poses,
        direct_indexed_graphics,
        direct_indexed_dictionary,
        context_callback_descriptor,
        conditional_language_pair,
        text_reader_registry,
        conditional_substitution_words,
        display_control_tables,
        compact_primary_alias,
        observed_lz,
        constructor_template64,
        observed_tilemap,
        observed_tilemap_descriptor,
        observed_tilemap_row,
        dma_register_directories,
        iwram_memory_helpers,
        adjacent_offset_tables,
        indexed_records16,
        indexed_words_3959,
        thumb_switch_tables,
        thumb_pc_literals,
        copied_halfword_lookups,
        indexed_halfwords_39a5,
        script_byte_lookup_3ad,
        soil_scene_records,
        soil_indirect_records,
        soil_indexed_bytes,
        soil_compact_record,
        soil_scoped_values,
        soil_remaining_rectangles,
        firaga_copied_matrices,
        firaga_compact_cells,
        firaga_indexed_obj_bank,
        firaga_compact_obj_bank,
        firaga_adjacent_compact_obj_bank,
        firaga_6c12c8_obj_bank,
        firaga_transfer_program,
        firaga_palette_rows,
        firaga_stack_initialization,
        firaga_queued_transfer,
        white_flowers_signed_bytes,
        white_flowers_isolated_values,
        tilemap_transfer_directory,
        indexed_tilemap_controls,
        map_raster_palettes,
        auxiliary_commands,
        auxiliary_archive,
        metadata16_bytes,
        metadata52_bytes,
        metadata4_bytes,
        metadata2_bytes,
        default48_bytes,
        constructor_alternates_bytes,
        metadata14_bytes,
        metadata12_bytes,
        global_pair_flags_bytes,
        evaluation_parameters_bytes,
        progression_rewards_bytes,
        progression_gates_bytes,
        progression_selection_gates_bytes,
        aggregate_flag_keys_bytes,
        trade_parameters_bytes,
        item_effect_parameters_bytes,
        audio_directory_bytes,
        audio_tones_bytes,
        audio_sequences_bytes,
        audio_driver_bytes,
        palette_effect_dispatch_bytes,
        palette_programs_bytes,
        blend_programs_bytes,
        task_descriptors_bytes,
        effect_event_directories_bytes,
        script_commands_bytes,
        script_archive_bytes,
        script_text_bytes,
        script_coordinates_bytes,
        ui_choice_lists_bytes,
        unit_obj_initial_pose_bytes,
        color_mode_palettes_bytes,
        unit_obj_equipment_bytes,
        unit_obj_normal_battle_bytes,
        unit_obj_alternate_battle_bytes,
        unit_obj_script_special_normal_bytes,
        unit_obj_script_special_alternate_bytes,
        unit_obj_script_override_bytes,
        unit_obj_script_registry_special_bytes,
        unit_obj_script_registry_generic_bytes,
        unit_obj_property_words_bytes,
        unit_obj_byte_property_words_bytes,
        unit_obj_ffff_reader_fields_bytes,
        slot_job_lookup_bytes,
        observed_task_parameters_bytes,
        constructor_obj_animation_bytes,
        task_cycle_deltas_bytes,
        word_task_obj_animations_bytes,
        world_nodes_bytes,
        world_roads_bytes,
        encounter_headers_bytes,
        encounter_unit_templates_bytes,
        encounter_coordinates_bytes,
        metadata28_bytes,
        records4_bytes,
        conditional_records8_bytes,
        mission_records70_bytes,
        selection_byte_tables_bytes,
        event_records12_bytes,
        parameter_records27_bytes,
        world_records38_bytes,
        indexed_graphics_bytes,
        ui_raw_transfers_bytes,
        dynamic_raw_fragments_bytes,
        conditional_four_byte_lookup_bytes,
        conditional_packed_lookup_bytes,
        conditional_descriptor_banks_bytes,
        conditional_descriptor_bank_zero_bytes,
        conditional_property_masks_bytes,
        compact_obj_animations_bytes,
        secondary_compact_obj_animations_bytes,
        tertiary_compact_obj_animations_bytes,
        quaternary_compact_obj_animations_bytes,
        quinary_compact_obj_animations_bytes,
        senary_compact_obj_animations_bytes,
        septenary_compact_obj_animations_bytes,
        octonary_compact_obj_animations_bytes,
        ui_context_templates_bytes,
        compact_obj_catalog_bytes,
        layered_obj_animations_bytes,
        audio_extended_dispatch_bytes,
        conditional_item_parameters_bytes,
        range_lookup_bytes,
        tilemap_geometry_bytes,
        script39_registry_poses_bytes,
        script39_special_poses_bytes,
        direct_indexed_graphics_bytes,
        direct_indexed_dictionary_bytes,
        context_callback_descriptor_bytes,
        conditional_language_pair_bytes,
        text_reader_registry_bytes,
        conditional_substitution_words_bytes,
        display_control_tables_bytes,
        compact_primary_alias_bytes,
        observed_lz_bytes,
        constructor_template64_bytes,
        observed_tilemap_bytes,
        observed_tilemap_descriptor_bytes,
        observed_tilemap_row_bytes,
        dma_register_directories_bytes,
        iwram_memory_helpers_bytes,
        adjacent_offset_tables_bytes,
        indexed_records16_bytes,
        indexed_words_3959_bytes,
        thumb_switch_tables_bytes,
        thumb_pc_literals_bytes,
        copied_halfword_lookups_bytes,
        indexed_halfwords_39a5_bytes,
        script_byte_lookup_3ad_bytes,
        soil_scene_records_bytes,
        soil_indirect_records_bytes,
        soil_indexed_bytes_bytes,
        soil_compact_record_bytes,
        soil_scoped_values_bytes,
        soil_remaining_rectangles_bytes,
        firaga_copied_matrices_bytes,
        firaga_compact_cells_bytes,
        firaga_indexed_obj_bank_bytes,
        firaga_compact_obj_bank_bytes,
        firaga_adjacent_compact_obj_bank_bytes,
        firaga_6c12c8_obj_bank_bytes,
        firaga_transfer_program_bytes,
        firaga_palette_rows_bytes,
        firaga_stack_initialization_bytes,
        firaga_queued_transfer_bytes,
        white_flowers_signed_bytes_bytes,
        white_flowers_isolated_values_bytes,
        tilemap_transfer_directory_bytes,
        indexed_tilemap_controls_bytes,
        tilemap_stream_bank_bytes,
        tilemap_transfer_lz77_bytes,
        tilemap_type3_bytes,
        tilemap_type2_bytes,
        tilemap_direct_bytes,
        compact_cell_bank_bytes,
        background_effect_graphics_bytes,
        localized_obj_animation_banks_bytes,
        background_screen_banks_bytes,
        physical_audio_banks_bytes,
        physical_compact_obj_region_bytes,
        screen_update_table_bytes,
        counted_effect_table_bytes,
        grouped_selection_table_bytes,
        fixed_screen_map_bytes,
        localized_layout_table_bytes,
        direct_rectangle_directory_bytes,
        indexed_ui_tilemaps_bytes,
        map_height_digits_bytes,
        queued_ui_maps_bytes,
        physical_unit_obj_bank_bytes,
        screen_palette_bank_bytes,
        indexed_tile_attributes_bytes,
        screen_curve_bank_bytes,
        full_screen_map_bytes,
        save_crc32_table_bytes,
        screen_effect_motion_bytes,
        localized_inline_ui_bytes,
        direct_rectangle_bank_bytes,
        queued_matrix_sources_bytes,
        menu_selection_banks_bytes,
        flash_and_division_tables_bytes,
        indexed_pair_membership_tables_bytes,
        map_raster_palettes_bytes,
        auxiliary_commands_bytes,
        auxiliary_archive_bytes,
        text_catalogs,
        text_catalog_bytes,
    })
}

fn check_dataset_budget(
    manifest: usize,
    obj: usize,
    bg: usize,
    palettes: usize,
    alternate_palettes: usize,
    packet_programs: usize,
    main_graphics: usize,
    transfers: usize,
    short_texts: usize,
    text_catalogs: usize,
    font_bank: usize,
    name_keyboard: usize,
    obj_lists: usize,
    obj_animations: usize,
    obj_graphics: usize,
    ui_palettes: usize,
    ui_graphics: usize,
    items: usize,
    item_links: usize,
    metadata16: usize,
    metadata52: usize,
    metadata4: usize,
    metadata2: usize,
    default48: usize,
    constructor_alternates: usize,
    metadata14: usize,
    metadata12: usize,
    global_pair_flags: usize,
    evaluation_parameters: usize,
    progression_rewards: usize,
    progression_gates: usize,
    progression_selection_gates: usize,
    aggregate_flag_keys: usize,
    trade_parameters: usize,
    item_effect_parameters: usize,
    audio_directory: usize,
    audio_tones: usize,
    audio_sequences: usize,
    audio_driver: usize,
    palette_effect_dispatch: usize,
    palette_programs: usize,
    blend_programs: usize,
    task_descriptors: usize,
    effect_event_directories: usize,
    script_commands: usize,
    script_archive: usize,
    script_text: usize,
    script_coordinates: usize,
    ui_choice_lists: usize,
    unit_obj_initial_pose: usize,
    color_mode_palettes: usize,
    unit_obj_equipment: usize,
    unit_obj_normal_battle: usize,
    unit_obj_alternate_battle: usize,
    unit_obj_script_special_normal: usize,
    unit_obj_script_special_alternate: usize,
    unit_obj_script_override: usize,
    unit_obj_script_registry_special: usize,
    unit_obj_script_registry_generic: usize,
    unit_obj_property_words: usize,
    unit_obj_byte_property_words: usize,
    unit_obj_ffff_reader_fields: usize,
    slot_job_lookup: usize,
    observed_task_parameters: usize,
    constructor_obj_animation: usize,
    task_cycle_deltas: usize,
    word_task_obj_animations: usize,
    world_nodes: usize,
    world_roads: usize,
    encounter_headers: usize,
    encounter_unit_templates: usize,
    encounter_coordinates: usize,
    metadata28: usize,
    records4: usize,
    conditional_records8: usize,
    mission_records70: usize,
    selection_byte_tables: usize,
    event_records12: usize,
    parameter_records27: usize,
    world_records38: usize,
    indexed_graphics: usize,
    ui_raw_transfers: usize,
    dynamic_raw_fragments: usize,
    conditional_four_byte_lookup: usize,
    conditional_packed_lookup: usize,
    conditional_descriptor_banks: usize,
    conditional_descriptor_bank_zero: usize,
    conditional_property_masks: usize,
    compact_obj_animations: usize,
    secondary_compact_obj_animations: usize,
    tertiary_compact_obj_animations: usize,
    quaternary_compact_obj_animations: usize,
    quinary_compact_obj_animations: usize,
    senary_compact_obj_animations: usize,
    septenary_compact_obj_animations: usize,
    octonary_compact_obj_animations: usize,
    ui_context_templates: usize,
    compact_obj_catalog: usize,
    layered_obj_animations: usize,
    audio_extended_dispatch: usize,
    conditional_item_parameters: usize,
    range_lookup: usize,
    tilemap_geometry: usize,
    script39_registry_poses: usize,
    script39_special_poses: usize,
    direct_indexed_graphics: usize,
    direct_indexed_dictionary: usize,
    context_callback_descriptor: usize,
    conditional_language_pair: usize,
    text_reader_registry: usize,
    conditional_substitution_words: usize,
    display_control_tables: usize,
    compact_primary_alias: usize,
    observed_lz: usize,
    map_raster_palettes: usize,
    auxiliary_commands: usize,
    auxiliary_archive: usize,
    constructor_template64: usize,
    observed_tilemap: usize,
    observed_tilemap_descriptor: usize,
    observed_tilemap_row: usize,
    dma_register_directories: usize,
    iwram_memory_helpers: usize,
    adjacent_offset_tables: usize,
    indexed_records16: usize,
    indexed_words_3959: usize,
    thumb_switch_tables: usize,
    thumb_pc_literals: usize,
    copied_halfword_lookups: usize,
    indexed_halfwords_39a5: usize,
    script_byte_lookup_3ad: usize,
    soil_scene_records: usize,
    soil_indirect_records: usize,
    soil_indexed_bytes: usize,
    soil_compact_record: usize,
    soil_scoped_values: usize,
    soil_remaining_rectangles: usize,
    firaga_copied_matrices: usize,
    firaga_compact_cells: usize,
    firaga_indexed_obj_bank: usize,
    firaga_compact_obj_bank: usize,
    firaga_adjacent_compact_obj_bank: usize,
    firaga_6c12c8_obj_bank: usize,
    firaga_transfer_program: usize,
    firaga_palette_rows: usize,
    firaga_stack_initialization: usize,
    firaga_queued_transfer: usize,
    white_flowers_signed_bytes: usize,
    white_flowers_isolated_values: usize,
    tilemap_transfer_directory: usize,
    indexed_tilemap_controls: usize,
    tilemap_stream_bank: usize,
    tilemap_transfer_lz77: usize,
    tilemap_type3: usize,
    tilemap_type2: usize,
    tilemap_direct: usize,
    compact_cell_bank: usize,
    background_effect_graphics: usize,
    localized_obj_animation_banks: usize,
    background_screen_banks: usize,
    physical_audio_banks: usize,
    physical_compact_obj_region: usize,
    screen_update_tables: usize,
    counted_effect_tables: usize,
    grouped_selection_tables: usize,
    fixed_screen_maps: usize,
    localized_layout_tables: usize,
    direct_rectangle_directory: usize,
    indexed_ui_tilemaps: usize,
    map_height_digits: usize,
    queued_ui_maps: usize,
    physical_unit_obj_bank: usize,
    screen_palette_bank: usize,
    indexed_tile_attributes: usize,
    screen_curve_bank: usize,
    full_screen_map: usize,
    save_crc32_table: usize,
    screen_effect_motion: usize,
    localized_inline_ui: usize,
    direct_rectangle_bank: usize,
    queued_matrix_sources: usize,
    menu_selection_banks: usize,
    flash_and_division_tables: usize,
    indexed_pair_membership_tables: usize,
) -> Result<(), String> {
    if manifest as u64 > MAX_MANIFEST_FILE_BYTES
        || obj as u64 > MAX_FILE_BYTES
        || bg as u64 > MAX_BG_DESCRIPTORS_FILE_BYTES
        || palettes as u64 > MAX_BG_BASE_PALETTES_FILE_BYTES
        || alternate_palettes as u64 > MAX_BG_ALTERNATE_PALETTES_FILE_BYTES
        || packet_programs as u64 > MAX_BG_PACKET_PROGRAMS_FILE_BYTES
        || main_graphics as u64 > MAX_BG_MAIN_GRAPHICS_FILE_BYTES
        || transfers as u64 > MAX_BG_TRANSFER_PROGRAMS_FILE_BYTES
        || short_texts as u64 > MAX_SHORT_TEXTS_FILE_BYTES
        || font_bank as u64 > MAX_FONT_BANK_FILE_BYTES
        || name_keyboard as u64 > MAX_NAME_KEYBOARD_FILE_BYTES
        || obj_lists as u64 > MAX_OBJ_STATIC_LISTS_FILE_BYTES
        || obj_animations as u64 > MAX_OBJ_ANIMATION_BANKS_FILE_BYTES
        || obj_graphics as u64 > MAX_OBJ_CUSTOM_GRAPHICS_FILE_BYTES
        || ui_palettes as u64 > MAX_UI_RAW_PALETTES_FILE_BYTES
        || ui_graphics as u64 > MAX_UI_CUSTOM_GRAPHICS_FILE_BYTES
        || items as u64 > MAX_ITEM_RECORDS_FILE_BYTES
        || item_links as u64 > MAX_ITEM_LINKS_FILE_BYTES
        || metadata16 as u64 > MAX_METADATA16_FILE_BYTES
        || metadata52 as u64 > MAX_METADATA52_FILE_BYTES
        || metadata4 as u64 > MAX_METADATA4_FILE_BYTES
        || metadata2 as u64 > MAX_METADATA2_FILE_BYTES
        || default48 as u64 > MAX_DEFAULT48_FILE_BYTES
        || constructor_alternates as u64 > MAX_CONSTRUCTOR_ALTERNATES_FILE_BYTES
        || metadata14 as u64 > MAX_METADATA14_FILE_BYTES
        || metadata12 as u64 > MAX_METADATA12_FILE_BYTES
        || global_pair_flags as u64 > MAX_GLOBAL_PAIR_FLAGS_FILE_BYTES
        || evaluation_parameters as u64 > MAX_EVALUATION_PARAMETERS_FILE_BYTES
        || progression_rewards as u64 > MAX_PROGRESSION_REWARDS_FILE_BYTES
        || progression_gates as u64 > MAX_PROGRESSION_GATES_FILE_BYTES
        || progression_selection_gates as u64 > MAX_PROGRESSION_SELECTION_GATES_FILE_BYTES
        || aggregate_flag_keys as u64 > MAX_AGGREGATE_FLAG_KEYS_FILE_BYTES
        || trade_parameters as u64 > MAX_TRADE_PARAMETERS_FILE_BYTES
        || item_effect_parameters as u64 > MAX_ITEM_EFFECT_PARAMETERS_FILE_BYTES
        || audio_directory as u64 > MAX_AUDIO_DIRECTORY_FILE_BYTES
        || audio_tones as u64 > MAX_AUDIO_TONES_FILE_BYTES
        || audio_sequences as u64 > MAX_AUDIO_SEQUENCES_FILE_BYTES
        || audio_driver as u64 > MAX_AUDIO_DRIVER_FILE_BYTES
        || palette_effect_dispatch as u64 > MAX_PALETTE_EFFECT_DISPATCH_FILE_BYTES
        || palette_programs as u64 > MAX_PALETTE_PROGRAMS_FILE_BYTES
        || blend_programs as u64 > MAX_BLEND_PROGRAMS_FILE_BYTES
        || task_descriptors as u64 > MAX_TASK_DESCRIPTORS_FILE_BYTES
        || effect_event_directories as u64 > MAX_EFFECT_EVENT_DIRECTORIES_FILE_BYTES
        || script_commands as u64 > MAX_SCRIPT_COMMANDS_FILE_BYTES
        || script_archive as u64 > MAX_SCRIPT_ARCHIVE_FILE_BYTES
        || script_text as u64 > MAX_SCRIPT_TEXT_FILE_BYTES
        || script_coordinates as u64 > MAX_SCRIPT_COORDINATES_FILE_BYTES
        || ui_choice_lists as u64 > MAX_UI_CHOICE_LISTS_FILE_BYTES
        || unit_obj_initial_pose as u64 > MAX_UNIT_OBJ_INITIAL_POSE_FILE_BYTES
        || color_mode_palettes as u64 > MAX_COLOR_MODE_PALETTES_FILE_BYTES
        || unit_obj_equipment as u64 > MAX_UNIT_OBJ_EQUIPMENT_FILE_BYTES
        || unit_obj_normal_battle as u64 > MAX_UNIT_OBJ_NORMAL_BATTLE_FILE_BYTES
        || unit_obj_alternate_battle as u64 > MAX_UNIT_OBJ_ALTERNATE_BATTLE_FILE_BYTES
        || unit_obj_script_special_normal as u64 > MAX_UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_FILE_BYTES
        || unit_obj_script_special_alternate as u64 > MAX_UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_FILE_BYTES
        || unit_obj_script_override as u64 > MAX_UNIT_OBJ_SCRIPT_OVERRIDE_FILE_BYTES
        || unit_obj_script_registry_special as u64 > MAX_UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_FILE_BYTES
        || unit_obj_script_registry_generic as u64 > MAX_UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_FILE_BYTES
        || unit_obj_property_words as u64 > MAX_UNIT_OBJ_PROPERTY_WORDS_FILE_BYTES
        || unit_obj_byte_property_words as u64 > MAX_UNIT_OBJ_BYTE_PROPERTY_WORDS_FILE_BYTES
        || unit_obj_ffff_reader_fields as u64 > MAX_UNIT_OBJ_FFFF_READER_FIELDS_FILE_BYTES
        || slot_job_lookup as u64 > MAX_SLOT_JOB_LOOKUP_FILE_BYTES
        || observed_task_parameters as u64 > MAX_OBSERVED_TASK_PARAMETERS_FILE_BYTES
        || constructor_obj_animation as u64 > MAX_CONSTRUCTOR_OBJ_ANIMATION_FILE_BYTES
        || task_cycle_deltas as u64 > MAX_TASK_CYCLE_DELTAS_FILE_BYTES
        || word_task_obj_animations as u64 > MAX_WORD_TASK_OBJ_ANIMATIONS_FILE_BYTES
        || world_nodes as u64 > MAX_WORLD_NODES_FILE_BYTES
        || world_roads as u64 > MAX_WORLD_ROADS_FILE_BYTES
        || encounter_headers as u64 > MAX_ENCOUNTER_HEADERS_FILE_BYTES
        || encounter_unit_templates as u64 > MAX_ENCOUNTER_UNIT_TEMPLATES_FILE_BYTES
        || encounter_coordinates as u64 > MAX_ENCOUNTER_COORDINATES_FILE_BYTES
        || metadata28 as u64 > MAX_METADATA28_FILE_BYTES
        || records4 as u64 > MAX_RECORDS4_FILE_BYTES
        || conditional_records8 as u64 > MAX_CONDITIONAL_RECORDS8_FILE_BYTES
        || mission_records70 as u64 > MAX_MISSION_RECORDS70_FILE_BYTES
        || selection_byte_tables as u64 > MAX_SELECTION_BYTE_TABLES_FILE_BYTES
        || event_records12 as u64 > MAX_EVENT_RECORDS12_FILE_BYTES
        || parameter_records27 as u64 > MAX_PARAMETER_RECORDS27_FILE_BYTES
        || world_records38 as u64 > MAX_WORLD_RECORDS38_FILE_BYTES
        || indexed_graphics as u64 > MAX_INDEXED_GRAPHICS_FILE_BYTES
        || ui_raw_transfers as u64 > MAX_UI_RAW_TRANSFERS_FILE_BYTES
        || dynamic_raw_fragments as u64 > MAX_DYNAMIC_RAW_FRAGMENTS_FILE_BYTES
        || conditional_four_byte_lookup as u64 > MAX_CONDITIONAL_FOUR_BYTE_LOOKUP_FILE_BYTES
        || conditional_packed_lookup as u64 > MAX_CONDITIONAL_PACKED_LOOKUP_FILE_BYTES
        || conditional_descriptor_banks as u64 > MAX_CONDITIONAL_DESCRIPTOR_BANKS_FILE_BYTES
        || conditional_descriptor_bank_zero as u64 > MAX_CONDITIONAL_DESCRIPTOR_BANK_ZERO_FILE_BYTES
        || conditional_property_masks as u64 > MAX_CONDITIONAL_PROPERTY_MASKS_FILE_BYTES
        || compact_obj_animations as u64 > MAX_COMPACT_OBJ_ANIMATIONS_FILE_BYTES
        || secondary_compact_obj_animations as u64 > MAX_SECONDARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES
        || tertiary_compact_obj_animations as u64 > MAX_TERTIARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES
        || quaternary_compact_obj_animations as u64 > MAX_QUATERNARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES
        || quinary_compact_obj_animations as u64 > MAX_QUINARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES
        || senary_compact_obj_animations as u64 > MAX_SENARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES
        || septenary_compact_obj_animations as u64 > MAX_SEPTENARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES
        || octonary_compact_obj_animations as u64 > MAX_OCTONARY_COMPACT_OBJ_ANIMATIONS_FILE_BYTES
        || ui_context_templates as u64 > MAX_UI_CONTEXT_TEMPLATES_FILE_BYTES
        || compact_obj_catalog as u64 > MAX_COMPACT_OBJ_CATALOG_FILE_BYTES
        || layered_obj_animations as u64 > MAX_LAYERED_OBJ_ANIMATIONS_FILE_BYTES
        || audio_extended_dispatch as u64 > MAX_AUDIO_EXTENDED_DISPATCH_FILE_BYTES
        || conditional_item_parameters as u64 > MAX_CONDITIONAL_ITEM_PARAMETERS_FILE_BYTES
        || range_lookup as u64 > MAX_RANGE_LOOKUP_FILE_BYTES
        || tilemap_geometry as u64 > MAX_TILEMAP_GEOMETRY_FILE_BYTES
        || script39_registry_poses as u64 > MAX_SCRIPT39_REGISTRY_POSES_FILE_BYTES
        || script39_special_poses as u64 > MAX_SCRIPT39_SPECIAL_POSES_FILE_BYTES
        || direct_indexed_graphics as u64 > MAX_DIRECT_INDEXED_GRAPHICS_FILE_BYTES
        || direct_indexed_dictionary as u64 > MAX_DIRECT_INDEXED_DICTIONARY_FILE_BYTES
        || context_callback_descriptor as u64 > MAX_CONTEXT_CALLBACK_DESCRIPTOR_FILE_BYTES
        || conditional_language_pair as u64 > MAX_CONDITIONAL_LANGUAGE_PAIR_FILE_BYTES
        || text_reader_registry as u64 > MAX_TEXT_READER_REGISTRY_FILE_BYTES
        || conditional_substitution_words as u64 > MAX_CONDITIONAL_SUBSTITUTION_WORDS_FILE_BYTES
        || display_control_tables as u64 > MAX_DISPLAY_CONTROL_TABLES_FILE_BYTES
        || compact_primary_alias as u64 > MAX_COMPACT_PRIMARY_ALIAS_FILE_BYTES
        || observed_lz as u64 > MAX_OBSERVED_LZ_FILE_BYTES
        || constructor_template64 as u64 > MAX_CONSTRUCTOR_TEMPLATE64_FILE_BYTES
        || observed_tilemap as u64 > MAX_OBSERVED_TILEMAP_FILE_BYTES
        || observed_tilemap_descriptor as u64 > MAX_OBSERVED_TILEMAP_DESCRIPTOR_FILE_BYTES
        || observed_tilemap_row as u64 > MAX_OBSERVED_TILEMAP_ROW_FILE_BYTES
        || dma_register_directories as u64 > MAX_DMA_REGISTER_DIRECTORIES_FILE_BYTES
        || iwram_memory_helpers as u64 > MAX_IWRAM_MEMORY_HELPERS_FILE_BYTES
        || adjacent_offset_tables as u64 > MAX_ADJACENT_OFFSET_TABLES_FILE_BYTES
        || indexed_records16 as u64 > MAX_INDEXED_RECORDS16_FILE_BYTES
        || indexed_words_3959 as u64 > MAX_INDEXED_WORDS_3959_FILE_BYTES
        || thumb_switch_tables as u64 > MAX_THUMB_SWITCH_TABLES_FILE_BYTES
        || thumb_pc_literals as u64 > MAX_THUMB_PC_LITERALS_FILE_BYTES
        || copied_halfword_lookups as u64 > MAX_COPIED_HALFWORD_LOOKUPS_FILE_BYTES
        || indexed_halfwords_39a5 as u64 > MAX_INDEXED_HALFWORDS_39A5_FILE_BYTES
        || script_byte_lookup_3ad as u64 > MAX_SCRIPT_BYTE_LOOKUP_3AD_FILE_BYTES
        || soil_scene_records as u64 > MAX_SOIL_SCENE_RECORDS_FILE_BYTES
        || soil_indirect_records as u64 > MAX_SOIL_INDIRECT_RECORDS_FILE_BYTES
        || soil_indexed_bytes as u64 > MAX_SOIL_INDEXED_BYTES_FILE_BYTES
        || soil_compact_record as u64 > MAX_SOIL_COMPACT_RECORD_FILE_BYTES
        || soil_scoped_values as u64 > MAX_SOIL_SCOPED_VALUES_FILE_BYTES
        || soil_remaining_rectangles as u64 > MAX_SOIL_REMAINING_RECTANGLES_FILE_BYTES
        || firaga_copied_matrices as u64 > MAX_FIRAGA_COPIED_MATRICES_FILE_BYTES
        || firaga_compact_cells as u64 > MAX_FIRAGA_COMPACT_CELLS_FILE_BYTES
        || firaga_indexed_obj_bank as u64 > MAX_FIRAGA_INDEXED_OBJ_BANK_FILE_BYTES
        || firaga_compact_obj_bank as u64 > MAX_FIRAGA_COMPACT_OBJ_BANK_FILE_BYTES
        || firaga_adjacent_compact_obj_bank as u64 > MAX_FIRAGA_ADJACENT_COMPACT_OBJ_BANK_FILE_BYTES
        || firaga_6c12c8_obj_bank as u64 > MAX_FIRAGA_6C12C8_OBJ_BANK_FILE_BYTES
        || firaga_transfer_program as u64 > MAX_FIRAGA_TRANSFER_PROGRAM_FILE_BYTES
        || firaga_palette_rows as u64 > MAX_FIRAGA_PALETTE_ROWS_FILE_BYTES
        || firaga_stack_initialization as u64 > MAX_FIRAGA_STACK_INITIALIZATION_FILE_BYTES
        || firaga_queued_transfer as u64 > MAX_FIRAGA_QUEUED_TRANSFER_FILE_BYTES
        || white_flowers_signed_bytes as u64 > MAX_WHITE_FLOWERS_SIGNED_BYTES_FILE_BYTES
        || white_flowers_isolated_values as u64 > MAX_WHITE_FLOWERS_ISOLATED_VALUES_FILE_BYTES
        || tilemap_transfer_directory as u64 > MAX_TILEMAP_TRANSFER_DIRECTORY_FILE_BYTES
        || indexed_tilemap_controls as u64 > MAX_INDEXED_TILEMAP_CONTROLS_FILE_BYTES
        || tilemap_stream_bank as u64 > MAX_TILEMAP_STREAM_BANK_FILE_BYTES
        || tilemap_transfer_lz77 as u64 > MAX_TILEMAP_TRANSFER_LZ77_FILE_BYTES
        || tilemap_type3 as u64 > MAX_TILEMAP_TYPE3_FILE_BYTES
        || tilemap_type2 as u64 > MAX_TILEMAP_TYPE2_FILE_BYTES
        || tilemap_direct as u64 > MAX_TILEMAP_DIRECT_FILE_BYTES
        || compact_cell_bank as u64 > MAX_COMPACT_CELL_BANK_FILE_BYTES
        || background_effect_graphics as u64 > MAX_BACKGROUND_EFFECT_GRAPHICS_FILE_BYTES
        || localized_obj_animation_banks as u64 > MAX_LOCALIZED_OBJ_ANIMATION_BANKS_FILE_BYTES
        || background_screen_banks as u64 > MAX_BACKGROUND_SCREEN_BANKS_FILE_BYTES
        || physical_audio_banks as u64 > MAX_PHYSICAL_AUDIO_BANKS_FILE_BYTES
        || physical_compact_obj_region as u64 > MAX_PHYSICAL_COMPACT_OBJ_REGION_FILE_BYTES
        || screen_update_tables as u64 > MAX_SCREEN_UPDATE_TABLES_FILE_BYTES
        || counted_effect_tables as u64 > MAX_COUNTED_EFFECT_TABLES_FILE_BYTES
        || grouped_selection_tables as u64 > MAX_GROUPED_SELECTION_TABLES_FILE_BYTES
        || fixed_screen_maps as u64 > MAX_FIXED_SCREEN_MAPS_FILE_BYTES
        || localized_layout_tables as u64 > MAX_LOCALIZED_LAYOUT_TABLES_FILE_BYTES
        || direct_rectangle_directory as u64 > MAX_DIRECT_RECTANGLE_DIRECTORY_FILE_BYTES
        || indexed_ui_tilemaps as u64 > MAX_INDEXED_UI_TILEMAPS_FILE_BYTES
        || map_height_digits as u64 > MAX_MAP_HEIGHT_DIGITS_FILE_BYTES
        || queued_ui_maps as u64 > MAX_QUEUED_UI_MAPS_FILE_BYTES
        || physical_unit_obj_bank as u64 > MAX_PHYSICAL_UNIT_OBJ_BANK_FILE_BYTES
        || screen_palette_bank as u64 > MAX_SCREEN_PALETTE_BANK_FILE_BYTES
        || indexed_tile_attributes as u64 > MAX_INDEXED_TILE_ATTRIBUTES_FILE_BYTES
        || screen_curve_bank as u64 > MAX_SCREEN_CURVE_BANK_FILE_BYTES
        || full_screen_map as u64 > MAX_FULL_SCREEN_MAP_FILE_BYTES
        || save_crc32_table as u64 > MAX_SAVE_CRC32_TABLE_FILE_BYTES
        || screen_effect_motion as u64 > MAX_SCREEN_EFFECT_MOTION_FILE_BYTES
        || localized_inline_ui as u64 > MAX_LOCALIZED_INLINE_UI_FILE_BYTES
        || direct_rectangle_bank as u64 > MAX_DIRECT_RECTANGLE_BANK_FILE_BYTES
        || queued_matrix_sources as u64 > MAX_QUEUED_MATRIX_SOURCES_FILE_BYTES
        || menu_selection_banks as u64 > MAX_MENU_SELECTION_BANKS_FILE_BYTES
        || flash_and_division_tables as u64 > MAX_FLASH_AND_DIVISION_TABLES_FILE_BYTES
        || indexed_pair_membership_tables as u64 > MAX_INDEXED_PAIR_MEMBERSHIP_TABLES_FILE_BYTES
        || map_raster_palettes as u64 > MAX_MAP_RASTER_PALETTES_FILE_BYTES
        || auxiliary_commands as u64 > MAX_AUXILIARY_COMMANDS_FILE_BYTES
        || auxiliary_archive as u64 > MAX_AUXILIARY_ARCHIVE_FILE_BYTES
        || text_catalogs as u64 > MAX_TEXT_CATALOGS_FILE_BYTES
    {
        return Err("Resource file exceeds its size budget".into());
    }
    if manifest
        .saturating_add(obj)
        .saturating_add(bg)
        .saturating_add(palettes)
        .saturating_add(alternate_palettes)
        .saturating_add(packet_programs)
        .saturating_add(main_graphics)
        .saturating_add(transfers)
        .saturating_add(short_texts)
        .saturating_add(font_bank)
        .saturating_add(name_keyboard)
        .saturating_add(obj_lists)
        .saturating_add(obj_animations)
        .saturating_add(obj_graphics)
        .saturating_add(ui_palettes)
        .saturating_add(ui_graphics)
        .saturating_add(items)
        .saturating_add(item_links)
        .saturating_add(metadata16)
        .saturating_add(metadata52)
        .saturating_add(metadata4)
        .saturating_add(metadata2)
        .saturating_add(default48)
        .saturating_add(constructor_alternates)
        .saturating_add(metadata14)
        .saturating_add(metadata12)
        .saturating_add(global_pair_flags)
        .saturating_add(evaluation_parameters)
        .saturating_add(progression_rewards)
        .saturating_add(progression_gates)
        .saturating_add(progression_selection_gates)
        .saturating_add(aggregate_flag_keys)
        .saturating_add(trade_parameters)
        .saturating_add(item_effect_parameters)
        .saturating_add(audio_directory)
        .saturating_add(audio_tones)
        .saturating_add(audio_sequences)
        .saturating_add(audio_driver)
        .saturating_add(palette_effect_dispatch)
        .saturating_add(palette_programs)
        .saturating_add(blend_programs)
        .saturating_add(task_descriptors)
        .saturating_add(effect_event_directories)
        .saturating_add(script_commands)
        .saturating_add(script_archive)
        .saturating_add(script_text)
        .saturating_add(script_coordinates)
        .saturating_add(ui_choice_lists)
        .saturating_add(unit_obj_initial_pose)
        .saturating_add(color_mode_palettes)
        .saturating_add(unit_obj_equipment)
        .saturating_add(unit_obj_normal_battle)
        .saturating_add(unit_obj_alternate_battle)
        .saturating_add(unit_obj_script_special_normal)
        .saturating_add(unit_obj_script_special_alternate)
        .saturating_add(unit_obj_script_override)
        .saturating_add(unit_obj_script_registry_special)
        .saturating_add(unit_obj_script_registry_generic)
        .saturating_add(unit_obj_property_words)
        .saturating_add(unit_obj_byte_property_words)
        .saturating_add(unit_obj_ffff_reader_fields)
        .saturating_add(slot_job_lookup)
        .saturating_add(observed_task_parameters)
        .saturating_add(constructor_obj_animation)
        .saturating_add(task_cycle_deltas)
        .saturating_add(word_task_obj_animations)
        .saturating_add(world_nodes)
        .saturating_add(world_roads)
        .saturating_add(encounter_headers)
        .saturating_add(encounter_unit_templates)
        .saturating_add(encounter_coordinates)
        .saturating_add(metadata28)
        .saturating_add(records4)
        .saturating_add(conditional_records8)
        .saturating_add(mission_records70)
        .saturating_add(selection_byte_tables)
        .saturating_add(event_records12)
        .saturating_add(parameter_records27)
        .saturating_add(world_records38)
        .saturating_add(indexed_graphics)
        .saturating_add(ui_raw_transfers)
        .saturating_add(dynamic_raw_fragments)
        .saturating_add(conditional_four_byte_lookup)
        .saturating_add(conditional_packed_lookup)
        .saturating_add(conditional_descriptor_banks)
        .saturating_add(conditional_descriptor_bank_zero)
        .saturating_add(conditional_property_masks)
        .saturating_add(compact_obj_animations)
        .saturating_add(secondary_compact_obj_animations)
        .saturating_add(tertiary_compact_obj_animations)
        .saturating_add(quaternary_compact_obj_animations)
        .saturating_add(quinary_compact_obj_animations)
        .saturating_add(senary_compact_obj_animations)
        .saturating_add(septenary_compact_obj_animations)
        .saturating_add(octonary_compact_obj_animations)
        .saturating_add(ui_context_templates)
        .saturating_add(compact_obj_catalog)
        .saturating_add(layered_obj_animations)
        .saturating_add(audio_extended_dispatch)
        .saturating_add(conditional_item_parameters)
        .saturating_add(range_lookup)
        .saturating_add(tilemap_geometry)
        .saturating_add(script39_registry_poses)
        .saturating_add(script39_special_poses)
        .saturating_add(direct_indexed_graphics)
        .saturating_add(direct_indexed_dictionary)
        .saturating_add(context_callback_descriptor)
        .saturating_add(conditional_language_pair)
        .saturating_add(text_reader_registry)
        .saturating_add(conditional_substitution_words)
        .saturating_add(display_control_tables)
        .saturating_add(compact_primary_alias)
        .saturating_add(observed_lz)
        .saturating_add(constructor_template64)
        .saturating_add(observed_tilemap)
        .saturating_add(observed_tilemap_descriptor)
        .saturating_add(observed_tilemap_row)
        .saturating_add(dma_register_directories)
        .saturating_add(iwram_memory_helpers)
        .saturating_add(adjacent_offset_tables)
        .saturating_add(indexed_records16)
        .saturating_add(indexed_words_3959)
        .saturating_add(thumb_switch_tables)
        .saturating_add(thumb_pc_literals)
        .saturating_add(copied_halfword_lookups)
        .saturating_add(indexed_halfwords_39a5)
        .saturating_add(script_byte_lookup_3ad)
        .saturating_add(soil_scene_records)
        .saturating_add(soil_indirect_records)
        .saturating_add(soil_indexed_bytes)
        .saturating_add(soil_compact_record)
        .saturating_add(soil_scoped_values)
        .saturating_add(soil_remaining_rectangles)
        .saturating_add(firaga_copied_matrices)
        .saturating_add(firaga_compact_cells)
        .saturating_add(firaga_indexed_obj_bank)
        .saturating_add(firaga_compact_obj_bank)
        .saturating_add(firaga_adjacent_compact_obj_bank)
        .saturating_add(firaga_6c12c8_obj_bank)
        .saturating_add(firaga_transfer_program)
        .saturating_add(firaga_palette_rows)
        .saturating_add(firaga_stack_initialization)
        .saturating_add(firaga_queued_transfer)
        .saturating_add(white_flowers_signed_bytes)
        .saturating_add(white_flowers_isolated_values)
        .saturating_add(tilemap_transfer_directory)
        .saturating_add(indexed_tilemap_controls)
        .saturating_add(tilemap_stream_bank)
        .saturating_add(tilemap_transfer_lz77)
        .saturating_add(tilemap_type3)
        .saturating_add(tilemap_type2)
        .saturating_add(tilemap_direct)
        .saturating_add(compact_cell_bank)
        .saturating_add(background_effect_graphics)
        .saturating_add(localized_obj_animation_banks)
        .saturating_add(background_screen_banks)
        .saturating_add(physical_audio_banks)
        .saturating_add(physical_compact_obj_region)
        .saturating_add(screen_update_tables)
        .saturating_add(counted_effect_tables)
        .saturating_add(grouped_selection_tables)
        .saturating_add(fixed_screen_maps)
        .saturating_add(localized_layout_tables)
        .saturating_add(direct_rectangle_directory)
        .saturating_add(indexed_ui_tilemaps)
        .saturating_add(map_height_digits)
        .saturating_add(queued_ui_maps)
        .saturating_add(physical_unit_obj_bank)
        .saturating_add(screen_palette_bank)
        .saturating_add(indexed_tile_attributes)
        .saturating_add(screen_curve_bank)
        .saturating_add(full_screen_map)
        .saturating_add(save_crc32_table)
        .saturating_add(screen_effect_motion)
        .saturating_add(localized_inline_ui)
        .saturating_add(direct_rectangle_bank)
        .saturating_add(queued_matrix_sources)
        .saturating_add(menu_selection_banks)
        .saturating_add(flash_and_division_tables)
        .saturating_add(indexed_pair_membership_tables)
        .saturating_add(map_raster_palettes)
        .saturating_add(auxiliary_commands)
        .saturating_add(auxiliary_archive)
        .saturating_add(text_catalogs)
        > MAX_DATASET_BYTES
    {
        return Err("Resource dataset exceeds its total size budget".into());
    }
    Ok(())
}

pub fn attach_from_directory(machine: &mut gba_core::Machine, path: &Path) -> Result<(), String> {
    let dataset = read_dataset(path)?;
    attach_dataset(machine, &dataset)
}

fn attach_dataset(machine: &mut gba_core::Machine, dataset: &Dataset) -> Result<(), String> {
    let resources =
        gba_core::rom_data::RuntimeResources::from_base_files(&machine.bus.rom, dataset.files())?;
    let obj_resident = resources.obj_resident_bytes() + 2 * std::mem::size_of::<usize>();
    let bg_resident = resources.background_resident_bytes();
    let palette_resident = resources.palette_resident_bytes();
    let resident = resources.resident_bytes() + 2 * std::mem::size_of::<usize>();
    machine.bus.set_rom_resources(Some(resources.clone()))?;
    eprintln!("ROM_DATA runtime=decoded resource={} source={} dataset={} file={} resident_bytes={obj_resident} total_resident_bytes={resident}",
        resources.resource_id(), resources.source_sha256(), resources.dataset_sha256(), resources.file_sha256());
    eprintln!(
        "ROM_DATA runtime=decoded resource={BG_DESCRIPTORS_ID} source={} dataset={} file={} records={} resident_bytes={bg_resident}",
        resources.source_sha256(),resources.dataset_sha256(),
        resources.background_file_sha256().unwrap(),dataset.background.entries.len()
    );
    eprintln!("ROM_DATA runtime=decoded resource={BG_BASE_PALETTES_ID} source={} dataset={} file={} records={} resident_bytes={palette_resident}", resources.source_sha256(), resources.dataset_sha256(), resources.palette_file_sha256().unwrap(), dataset.palettes.entries.len());
    eprintln!("ROM_DATA runtime=decoded resource={BG_ALTERNATE_PALETTES_ID} source={} dataset={} file={} catalogs=2 keys=157", resources.source_sha256(), resources.dataset_sha256(), resources.alternate_palette_file_sha256().unwrap());
    let packet_mode = if resources.packet_file_sha256().is_some() { "decoded" } else { "verified-only" };
    eprintln!("ROM_DATA runtime={packet_mode} resource={BG_PACKET_PROGRAMS_ID} source={} dataset={} file={} programs={}",
        resources.source_sha256(), resources.dataset_sha256(), dataset.manifest.resources[4].sha256,
        dataset.packet_programs.paired.programs.len() + dataset.packet_programs.halfwords.programs.len() + dataset.packet_programs.auxiliary.programs.len());
    if let Some(graphics) = &dataset.main_graphics {
        eprintln!("ROM_DATA runtime=decoded resource={BG_MAIN_GRAPHICS_ID} source={} dataset={} file={} graphics={}",
            resources.source_sha256(), resources.dataset_sha256(), dataset.manifest.resources[5].sha256,
            graphics.graphics.len());
    }
    if let Some(data)= &dataset.metadata16 {
        eprintln!("ROM_DATA runtime=decoded resource={METADATA16_ID} file={} records={}",dataset.manifest.resources[18].sha256,data.records.len());
    }
    if let Some(data)= &dataset.metadata52 {
        eprintln!("ROM_DATA runtime=decoded resource={METADATA52_ID} file={} records={}",dataset.manifest.resources[19].sha256,data.records.len());
    }
    if let Some(data)= &dataset.metadata4 {
        eprintln!("ROM_DATA runtime=decoded resource={METADATA4_ID} file={} records={}",dataset.manifest.resources[20].sha256,data.records.len());
    }
    if let Some(data)= &dataset.metadata2 {
        eprintln!("ROM_DATA runtime=decoded resource={METADATA2_ID} file={} records={}",dataset.manifest.resources[21].sha256,data.records.len());
    }
    if let Some(_data)= &dataset.default48 {
        eprintln!("ROM_DATA runtime=decoded resource={DEFAULT48_ID} file={} templates={}",dataset.manifest.resources[22].sha256,1);
    }
    if let Some(data)= &dataset.constructor_alternates {
        eprintln!("ROM_DATA runtime=decoded resource={CONSTRUCTOR_ALTERNATES_ID} file={} records={}",dataset.manifest.resources[23].sha256,data.records.len());
    }
    if let Some(data)= &dataset.metadata14 {
        eprintln!("ROM_DATA runtime=decoded resource={METADATA14_ID} file={} records={}",dataset.manifest.resources[24].sha256,data.records.len());
    }
    if let Some(data)= &dataset.metadata12 {
        eprintln!("ROM_DATA runtime=decoded resource={METADATA12_ID} file={} records={}",dataset.manifest.resources[25].sha256,data.banks.iter().map(|b|b.records.len()).sum::<usize>());
    }
    if let Some(data)= &dataset.global_pair_flags {
        eprintln!("ROM_DATA runtime=decoded resource={GLOBAL_PAIR_FLAGS_ID} file={} pairs={}",dataset.manifest.resources[26].sha256,data.groups.len()*4);
    }
    if let Some(data)= &dataset.evaluation_parameters {
        eprintln!("ROM_DATA runtime=decoded resource={EVALUATION_PARAMETERS_ID} file={} terms={} bonuses={} thresholds={}",dataset.manifest.resources[27].sha256,data.terms.len(),data.bonuses.len(),data.thresholds.len());
    }
    if let Some(data)= &dataset.progression_rewards {
        eprintln!("ROM_DATA runtime=decoded resource={PROGRESSION_REWARDS_ID} file={} records={}",dataset.manifest.resources[28].sha256,data.records.len());
    }
    if let Some(data)= &dataset.progression_gates {
        eprintln!("ROM_DATA runtime=decoded resource={PROGRESSION_GATES_ID} file={} records={}",dataset.manifest.resources[29].sha256,data.records.len());
    }
    if let Some(data)= &dataset.progression_selection_gates {
        eprintln!("ROM_DATA runtime=decoded resource={PROGRESSION_SELECTION_GATES_ID} file={} records={}",dataset.manifest.resources[30].sha256,data.records.len());
    }
    if let Some(data)= &dataset.aggregate_flag_keys {
        eprintln!("ROM_DATA runtime=decoded resource={AGGREGATE_FLAG_KEYS_ID} file={} records={}",dataset.manifest.resources[31].sha256,data.entries.len());
    }
    if let Some(data)= &dataset.trade_parameters {
        eprintln!("ROM_DATA runtime=decoded resource={TRADE_PARAMETERS_ID} file={} records={}",dataset.manifest.resources[32].sha256,data.records.len());
    }
    if let Some(data)= &dataset.item_effect_parameters {
        eprintln!("ROM_DATA runtime=decoded resource={ITEM_EFFECT_PARAMETERS_ID} file={} records={}",dataset.manifest.resources[33].sha256,data.records.len());
    }
    if let Some(data)= &dataset.audio_directory {
        eprintln!("ROM_DATA runtime=decoded resource={AUDIO_DIRECTORY_ID} file={} records={}",dataset.manifest.resources[34].sha256,data.songs.len());
    }
    if let Some(data)= &dataset.audio_tones {
        eprintln!("ROM_DATA runtime=decoded resource={AUDIO_TONES_ID} file={} records={}",dataset.manifest.resources[35].sha256,data.tones.len());
    }
    if let Some(data)= &dataset.audio_sequences {
        eprintln!("ROM_DATA runtime=decoded resource={AUDIO_SEQUENCES_ID} file={} records={}",dataset.manifest.resources[36].sha256,data.instructions.len());
    }
    if let Some(data)= &dataset.audio_driver {
        eprintln!("ROM_DATA runtime=decoded resource={AUDIO_DRIVER_ID} file={} records={}",dataset.manifest.resources[37].sha256,(0..7).map(|id|data.table(id).unwrap().1).sum::<usize>());
    }
    if let Some(data)= &dataset.palette_effect_dispatch {
        eprintln!("ROM_DATA runtime=decoded resource={PALETTE_EFFECT_DISPATCH_ID} file={} records={}",dataset.manifest.resources[38].sha256,data.slots.len());
    }
    if let Some(data)= &dataset.palette_programs {
        eprintln!("ROM_DATA runtime=decoded resource={PALETTE_PROGRAMS_ID} file={} records={}",dataset.manifest.resources[39].sha256,data.programs.len());
    }
    if let Some(data)= &dataset.blend_programs {
        eprintln!("ROM_DATA runtime=decoded resource={BLEND_PROGRAMS_ID} file={} records={}",dataset.manifest.resources[40].sha256,data.programs.len());
    }
    if let Some(data)= &dataset.task_descriptors {
        eprintln!("ROM_DATA runtime=decoded resource={TASK_DESCRIPTORS_ID} file={} records={}",dataset.manifest.resources[41].sha256,data.tables().iter().map(|t|t.entries.len()).sum::<usize>());
    }
    if let Some(data)= &dataset.effect_event_directories {
        eprintln!("ROM_DATA runtime=decoded resource={EFFECT_EVENT_DIRECTORIES_ID} file={} records={}",dataset.manifest.resources[42].sha256,data.events.len()+data.selectors.len());
    }
    if let Some(data)= &dataset.script_commands {
        eprintln!("ROM_DATA runtime=decoded resource={SCRIPT_COMMANDS_ID} file={} records={}",dataset.manifest.resources[43].sha256,data.commands.len());
    }
    if let Some(data)= &dataset.script_archive {
        eprintln!("ROM_DATA runtime=decoded resource={SCRIPT_ARCHIVE_ID} file={} records={}",dataset.manifest.resources[44].sha256,data.programs.iter().map(|p|p.instructions.len()).sum::<usize>()+data.keys.len());
    }
    if let Some(data)= &dataset.script_text {
        eprintln!("ROM_DATA runtime=decoded resource={SCRIPT_TEXT_ID} file={} records={}",dataset.manifest.resources[45].sha256,data.languages.iter().flat_map(|l|&l.banks).map(|b|b.programs.len()).sum::<usize>());
    }
    if let Some(data)= &dataset.script_coordinates {
        eprintln!("ROM_DATA runtime=decoded resource={SCRIPT_COORDINATES_ID} file={} records={}",dataset.manifest.resources[46].sha256,data.paths.len());
    }
    if let Some(data)= &dataset.ui_choice_lists {
        eprintln!("ROM_DATA runtime=decoded resource={UI_CHOICE_LISTS_ID} file={} records={}",dataset.manifest.resources[50].sha256,data.lists.len());
    }
    if let Some(data)= &dataset.unit_obj_initial_pose {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_INITIAL_POSE_ID} file={} records={}",dataset.manifest.resources[51].sha256,data.bindings.len());
    }
    if let Some(data)= &dataset.color_mode_palettes {
        eprintln!("ROM_DATA runtime=decoded resource={COLOR_MODE_PALETTES_ID} file={} records={}",dataset.manifest.resources[52].sha256,data.spans.len());
    }
    if let Some(data)= &dataset.unit_obj_equipment {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_EQUIPMENT_ID} file={} records={}",dataset.manifest.resources[53].sha256,data.bindings.len());
    }
    if let Some(data)= &dataset.unit_obj_normal_battle {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_NORMAL_BATTLE_ID} file={} records={}",dataset.manifest.resources[54].sha256,data.bindings.len());
    }
    if let Some(data)= &dataset.unit_obj_alternate_battle {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_ALTERNATE_BATTLE_ID} file={} records={}",dataset.manifest.resources[55].sha256,data.bindings.len());
    }
    if let Some(data)= &dataset.unit_obj_script_special_normal {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_ID} file={} records={}",dataset.manifest.resources[56].sha256,data.bindings.len());
    }
    if let Some(data)= &dataset.unit_obj_script_special_alternate {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_ID} file={} records={}",dataset.manifest.resources[57].sha256,data.bindings.len());
    }
    if let Some(data)= &dataset.unit_obj_script_override {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_SCRIPT_OVERRIDE_ID} file={} records={}",dataset.manifest.resources[58].sha256,data.bindings.len());
    }
    if let Some(data)= &dataset.unit_obj_script_registry_special {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_ID} file={} records={}",dataset.manifest.resources[59].sha256,data.bindings.len());
    }
    if let Some(data)= &dataset.unit_obj_script_registry_generic {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_ID} file={} records={}",dataset.manifest.resources[60].sha256,data.bindings.len());
    }
    if let Some(data)= &dataset.unit_obj_property_words {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_PROPERTY_WORDS_ID} file={} records={}",dataset.manifest.resources[61].sha256,data.words.len());
    }
    if let Some(data)= &dataset.unit_obj_byte_property_words {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_BYTE_PROPERTY_WORDS_ID} file={} records={}",dataset.manifest.resources[62].sha256,data.words.len());
    }
    if let Some(data)= &dataset.unit_obj_ffff_reader_fields {
        eprintln!("ROM_DATA runtime=decoded resource={UNIT_OBJ_FFFF_READER_FIELDS_ID} file={} fields=2 producers={}",dataset.manifest.resources[63].sha256,data.producers.len());
    }
    if let Some(data)= &dataset.slot_job_lookup {
        eprintln!("ROM_DATA runtime=decoded resource={SLOT_JOB_LOOKUP_ID} file={} entries={}",dataset.manifest.resources[64].sha256,data.entries.len());
    }
    if let Some(data)= &dataset.observed_task_parameters {
        eprintln!("ROM_DATA runtime=decoded resource={OBSERVED_TASK_PARAMETERS_ID} file={} phase_rows={} correction_rows={}",dataset.manifest.resources[65].sha256,data.phase_thresholds.entries.len(),data.vertical_corrections.entries.len());
    }
    if let Some(data)= &dataset.constructor_obj_animation {
        eprintln!("ROM_DATA runtime=decoded resource={CONSTRUCTOR_OBJ_ANIMATION_ID} file={} phases={}",dataset.manifest.resources[66].sha256,data.frames.len());
    }
    if let Some(data)= &dataset.task_cycle_deltas {
        eprintln!("ROM_DATA runtime=decoded resource={TASK_CYCLE_DELTAS_ID} file={} phases={}",dataset.manifest.resources[67].sha256,data.entries.len());
    }
    if let Some(data)=&dataset.ui_raw_transfers {eprintln!("ROM_DATA runtime=decoded resource={UI_RAW_TRANSFERS_ID} file={} views={}",dataset.manifest.resources[83].sha256,data.banks.len());}
    if let Some(data)=&dataset.dynamic_raw_fragments {eprintln!("ROM_DATA runtime=decoded resource={DYNAMIC_RAW_FRAGMENTS_ID} file={} rows={} banks={}",dataset.manifest.resources[84].sha256,data.rows.len(),data.banks.len());}
    if let Some(data)=&dataset.conditional_four_byte_lookup {eprintln!("ROM_DATA runtime=decoded resource={CONDITIONAL_FOUR_BYTE_LOOKUP_ID} file={} rows={}",dataset.manifest.resources[85].sha256,data.records.len());}
    if let Some(data)=&dataset.conditional_packed_lookup {eprintln!("ROM_DATA runtime=decoded resource={CONDITIONAL_PACKED_LOOKUP_ID} file={} rows={}",dataset.manifest.resources[86].sha256,data.records.len());}
    if let Some(data)=&dataset.conditional_descriptor_banks {eprintln!("ROM_DATA runtime=decoded resource={CONDITIONAL_DESCRIPTOR_BANKS_ID} file={} rows={}",dataset.manifest.resources[87].sha256,data.banks.len());}
    if let Some(data)=&dataset.conditional_descriptor_bank_zero {eprintln!("ROM_DATA runtime=decoded resource={CONDITIONAL_DESCRIPTOR_BANK_ZERO_ID} file={} rows={}",dataset.manifest.resources[88].sha256,data.records.len());}
    if let Some(data)=&dataset.conditional_property_masks {eprintln!("ROM_DATA runtime=decoded resource={CONDITIONAL_PROPERTY_MASKS_ID} file={} rows={}",dataset.manifest.resources[89].sha256,data.words.len());}
    if let Some(data)=&dataset.compact_obj_animations {eprintln!("ROM_DATA runtime=decoded resource={COMPACT_OBJ_ANIMATIONS_ID} file={} lists={} sequences={}",dataset.manifest.resources[90].sha256,data.lists.len(),data.sequences.len());}
    if let Some(data)=&dataset.secondary_compact_obj_animations {eprintln!("ROM_DATA runtime=decoded resource={SECONDARY_COMPACT_OBJ_ANIMATIONS_ID} file={} lists={} sequences={}",dataset.manifest.resources[91].sha256,data.lists.len(),data.sequences.len());}
    if let Some(data)=&dataset.tertiary_compact_obj_animations {eprintln!("ROM_DATA runtime=decoded resource={TERTIARY_COMPACT_OBJ_ANIMATIONS_ID} file={} lists={} sequences={}",dataset.manifest.resources[92].sha256,data.lists.len(),data.sequences.len());}
    if let Some(data)=&dataset.quaternary_compact_obj_animations {eprintln!("ROM_DATA runtime=decoded resource={QUATERNARY_COMPACT_OBJ_ANIMATIONS_ID} file={} lists={} sequences={}",dataset.manifest.resources[93].sha256,data.lists.len(),data.sequences.len());}
    if let Some(data)=&dataset.quinary_compact_obj_animations {eprintln!("ROM_DATA runtime=decoded resource={QUINARY_COMPACT_OBJ_ANIMATIONS_ID} file={} lists={} sequences={}",dataset.manifest.resources[94].sha256,data.lists.len(),data.sequences.len());}
    if let Some(data)=&dataset.senary_compact_obj_animations {eprintln!("ROM_DATA runtime=decoded resource={SENARY_COMPACT_OBJ_ANIMATIONS_ID} file={} lists={} sequences={}",dataset.manifest.resources[95].sha256,data.lists.len(),data.sequences.len());}
    if let Some(data)=&dataset.septenary_compact_obj_animations {eprintln!("ROM_DATA runtime=decoded resource={SEPTENARY_COMPACT_OBJ_ANIMATIONS_ID} file={} lists={} sequences={}",dataset.manifest.resources[96].sha256,data.lists.len(),data.sequences.len());}
    if let Some(data)=&dataset.octonary_compact_obj_animations {eprintln!("ROM_DATA runtime=decoded resource={OCTONARY_COMPACT_OBJ_ANIMATIONS_ID} file={} lists={} sequences={}",dataset.manifest.resources[97].sha256,data.lists.len(),data.sequences.len());}
    if let Some(data)=&dataset.ui_context_templates {eprintln!("ROM_DATA runtime=decoded resource={UI_CONTEXT_TEMPLATES_ID} file={} records={}",dataset.manifest.resources[98].sha256,data.records.len());}
    if let Some(data)=&dataset.compact_obj_catalog {eprintln!("ROM_DATA runtime=decoded resource={COMPACT_OBJ_CATALOG_ID} file={} banks={}",dataset.manifest.resources[99].sha256,data.banks.len());}
    if let Some(data)=&dataset.layered_obj_animations {eprintln!("ROM_DATA runtime=decoded resource={LAYERED_OBJ_ANIMATIONS_ID} file={} banks={}",dataset.manifest.resources[100].sha256,data.banks.len());}
    if let Some(data)=&dataset.audio_extended_dispatch {eprintln!("ROM_DATA runtime=decoded resource={AUDIO_EXTENDED_DISPATCH_ID} file={} slots={}",dataset.manifest.resources[101].sha256,data.entries.len());}
    if let Some(data)=&dataset.conditional_item_parameters {eprintln!("ROM_DATA runtime=decoded resource={CONDITIONAL_ITEM_PARAMETERS_ID} file={} records={}",dataset.manifest.resources[102].sha256,data.records.len());}
    if let Some(data)=&dataset.range_lookup {eprintln!("ROM_DATA runtime=decoded resource={RANGE_LOOKUP_ID} file={} records={}",dataset.manifest.resources[103].sha256,data.records.len());}
    if let Some(_data)=&dataset.tilemap_geometry {eprintln!("ROM_DATA runtime=decoded resource={TILEMAP_GEOMETRY_ID} file={} groups={}",dataset.manifest.resources[104].sha256,6);}
    if let Some(data)=&dataset.script39_registry_poses {eprintln!("ROM_DATA runtime=decoded resource={SCRIPT39_REGISTRY_POSES_ID} file={} index_cells={}",dataset.manifest.resources[105].sha256,data.cells.len());}
    if let Some(data)=&dataset.script39_special_poses {eprintln!("ROM_DATA runtime=decoded resource={SCRIPT39_SPECIAL_POSES_ID} file={} index_cells={}",dataset.manifest.resources[106].sha256,data.cells.len());}
    if let Some(data)=&dataset.direct_indexed_graphics {eprintln!("ROM_DATA runtime=decoded resource={DIRECT_INDEXED_GRAPHICS_ID} file={} programs={}",dataset.manifest.resources[107].sha256,data.archive.programs.len());}
    if let Some(data)=&dataset.direct_indexed_dictionary {eprintln!("ROM_DATA runtime=decoded resource={DIRECT_INDEXED_DICTIONARY_ID} file={} programs={}",dataset.manifest.resources[108].sha256,data.archive.programs.len());}
    if let Some(data)=&dataset.context_callback_descriptor {eprintln!("ROM_DATA runtime=decoded resource={CONTEXT_CALLBACK_DESCRIPTOR_ID} file={} callback={:08x}",dataset.manifest.resources[109].sha256,data.callback_thumb_pointer);}
    if let Some(data)=&dataset.conditional_language_pair {eprintln!("ROM_DATA runtime=decoded resource={CONDITIONAL_LANGUAGE_PAIR_ID} file={} bytes={}",dataset.manifest.resources[110].sha256,data.opaque_bytes.len());}
    if let Some(data)=&dataset.text_reader_registry {eprintln!("ROM_DATA runtime=decoded resource={TEXT_READER_REGISTRY_ID} file={} callbacks={}",dataset.manifest.resources[111].sha256,data.callbacks.len());}
    if let Some(data)=&dataset.conditional_substitution_words {eprintln!("ROM_DATA runtime=decoded resource={CONDITIONAL_SUBSTITUTION_WORDS_ID} file={} words={}",dataset.manifest.resources[112].sha256,data.words.len());}
    if dataset.display_control_tables.is_some() {eprintln!("ROM_DATA runtime=decoded resource={DISPLAY_CONTROL_TABLES_ID} file={} halfwords=8 pointers=4",dataset.manifest.resources[113].sha256);}
    if dataset.compact_primary_alias.is_some() {eprintln!("ROM_DATA runtime=decoded resource={COMPACT_PRIMARY_ALIAS_ID} file={} selectors=1 positions=1",dataset.manifest.resources[114].sha256);}
    if let Some(data)=&dataset.observed_lz {eprintln!("ROM_DATA runtime=decoded resource={OBSERVED_LZ_ID} file={} blocks={}",dataset.manifest.resources[115].sha256,data.streams().count());}
    if dataset.constructor_template64.is_some() {eprintln!("ROM_DATA runtime=decoded resource={CONSTRUCTOR_TEMPLATE64_ID} file={} words=16",dataset.manifest.resources[116].sha256);}
    if dataset.observed_tilemap.is_some() {eprintln!("ROM_DATA runtime=decoded resource={OBSERVED_TILEMAP_ID} file={} runs=24 cells=256 rectangles=2 roots=2",dataset.manifest.resources[117].sha256);}
    if dataset.observed_tilemap_descriptor.is_some() {eprintln!("ROM_DATA runtime=decoded resource={OBSERVED_TILEMAP_DESCRIPTOR_ID} file={} descriptors=8 lz_wrappers=7",dataset.manifest.resources[118].sha256);}
    if dataset.observed_tilemap_row.is_some() {eprintln!("ROM_DATA runtime=decoded resource={OBSERVED_TILEMAP_ROW_ID} file={} rows=9",dataset.manifest.resources[119].sha256);}
    if dataset.dma_register_directories.is_some() {eprintln!("ROM_DATA runtime=decoded resource={DMA_REGISTER_DIRECTORIES_ID} file={} directories=2",dataset.manifest.resources[120].sha256);}
    if dataset.iwram_memory_helpers.is_some() {eprintln!("ROM_DATA runtime=decoded resource={IWRAM_MEMORY_HELPERS_ID} file={} helpers=3",dataset.manifest.resources[121].sha256);}
    if let Some(data) = &dataset.adjacent_offset_tables {
        let tables = gba_core::rom_data::adjacent_offset_tables::TABLE_COUNT
            + usize::from(data.direction_offsets.is_some()) * gba_core::rom_data::adjacent_offset_tables::DIRECTION_OFFSETS.len()
            + usize::from(data.five_byte_list_directions.is_some());
        eprintln!("ROM_DATA runtime=decoded resource={ADJACENT_OFFSET_TABLES_ID} file={} tables={tables}", dataset.manifest.resources[122].sha256);
    }
    if let Some(data)=&dataset.indexed_records16 {eprintln!("ROM_DATA runtime=decoded resource={INDEXED_RECORDS16_ID} file={} records={}",dataset.manifest.resources[123].sha256,data.records.len());}
    if let Some(data)=&dataset.indexed_words_3959 {eprintln!("ROM_DATA runtime=decoded resource={INDEXED_WORDS_3959_ID} file={} records={} soil_e3838_records={}",dataset.manifest.resources[124].sha256,data.records.len(),data.soil_e3838_records.len());}
    if let Some(data)=&dataset.thumb_switch_tables {eprintln!("ROM_DATA runtime=decoded resource={THUMB_SWITCH_TABLES_ID} file={} tables={} additional={}",dataset.manifest.resources[125].sha256,data.tables.len(),data.additional_tables.len());}
    if let Some(data)=&dataset.thumb_pc_literals {eprintln!("ROM_DATA runtime=decoded resource={THUMB_PC_LITERALS_ID} file={} literals={} additional={} observed={} home_anchored={} home_observed={} red_spring_observed={} red_spring_anchored={} post_indexed_observed={} post_indexed_anchored={} bank_observed={} blue_screw_observed={} soil_evidence_observed={} soil_146_observed={}",dataset.manifest.resources[126].sha256,data.literals.len(),data.additional.len(),data.observed.len(),data.home_anchored.len(),data.home_observed.len(),data.red_spring_observed.len(),data.red_spring_anchored.len(),data.post_indexed_observed.len(),data.post_indexed_anchored.len(),data.bank_observed.len(),data.blue_screw_observed.len(),data.soil_evidence_observed.len(),data.soil_146_observed.len());}
    if let Some(data)=&dataset.copied_halfword_lookups {eprintln!("ROM_DATA runtime=decoded resource={COPIED_HALFWORD_LOOKUPS_ID} file={} tables={}",dataset.manifest.resources[127].sha256,data.tables.len());}
    if let Some(data)=&dataset.indexed_halfwords_39a5 {eprintln!("ROM_DATA runtime=decoded resource={INDEXED_HALFWORDS_39A5_ID} file={} values={}",dataset.manifest.resources[128].sha256,data.values.len());}
    if let Some(data)=&dataset.script_byte_lookup_3ad {eprintln!("ROM_DATA runtime=decoded resource={SCRIPT_BYTE_LOOKUP_3AD_ID} file={} values={}",dataset.manifest.resources[129].sha256,data.values.len());}
    if let Some(data)=&dataset.soil_scene_records {eprintln!("ROM_DATA runtime=decoded resource={SOIL_SCENE_RECORDS_ID} file={} ranges={} sequence={}",dataset.manifest.resources[130].sha256,data.ranges.len(),data.sequence.len());}
    if let Some(data)=&dataset.soil_indirect_records {eprintln!("ROM_DATA runtime=decoded resource={SOIL_INDIRECT_RECORDS_ID} file={} records={}",dataset.manifest.resources[131].sha256,data.records.len());}
    if let Some(data)=&dataset.soil_indexed_bytes {eprintln!("ROM_DATA runtime=decoded resource={SOIL_INDEXED_BYTES_ID} file={} values={}",dataset.manifest.resources[132].sha256,data.values.len());}
    if let Some(data)=&dataset.soil_compact_record {eprintln!("ROM_DATA runtime=decoded resource={SOIL_COMPACT_RECORD_ID} file={} record_offset={}",dataset.manifest.resources[133].sha256,data.record_offset);}
    if let Some(_data)=&dataset.soil_scoped_values {eprintln!("ROM_DATA runtime=decoded resource={SOIL_SCOPED_VALUES_ID} file={} values={}",dataset.manifest.resources[134].sha256,gba_core::rom_data::soil_scoped_values::SPANS.len());}
    if let Some(data)=&dataset.soil_remaining_rectangles {eprintln!("ROM_DATA runtime=decoded resource={SOIL_REMAINING_RECTANGLES_ID} file={} rectangles={}",dataset.manifest.resources[135].sha256,data.rectangles.len());}
    if let Some(data)=&dataset.firaga_copied_matrices {eprintln!("ROM_DATA runtime=decoded resource={FIRAGA_COPIED_MATRICES_ID} file={} matrices={}",dataset.manifest.resources[136].sha256,data.matrices.len());}
    if let Some(data)=&dataset.firaga_compact_cells {eprintln!("ROM_DATA runtime=decoded resource={FIRAGA_COMPACT_CELLS_ID} file={} frames={}",dataset.manifest.resources[137].sha256,data.frames.len());}
    if let Some(data)=&dataset.firaga_indexed_obj_bank {eprintln!("ROM_DATA runtime=decoded resource={FIRAGA_INDEXED_OBJ_BANK_ID} file={} frames={}",dataset.manifest.resources[138].sha256,data.sequence.frames.len());}
    if let Some(data)=&dataset.firaga_compact_obj_bank {eprintln!("ROM_DATA runtime=decoded resource={FIRAGA_COMPACT_OBJ_BANK_ID} file={} frames={}",dataset.manifest.resources[139].sha256,data.frames.len());}
    if let Some(data)=&dataset.firaga_adjacent_compact_obj_bank {eprintln!("ROM_DATA runtime=decoded resource={FIRAGA_ADJACENT_COMPACT_OBJ_BANK_ID} file={} frames={}",dataset.manifest.resources[140].sha256,data.frames.len());}
    if let Some(data)=&dataset.firaga_6c12c8_obj_bank {eprintln!("ROM_DATA runtime=decoded resource={FIRAGA_6C12C8_OBJ_BANK_ID} file={} frames={}",dataset.manifest.resources[141].sha256,data.frames.len());}
    if let Some(data)=&dataset.firaga_transfer_program {eprintln!("ROM_DATA runtime=decoded resource={FIRAGA_TRANSFER_PROGRAM_ID} file={} records={}",dataset.manifest.resources[142].sha256,data.records.len());}
    if let Some(data)=&dataset.firaga_palette_rows {eprintln!("ROM_DATA runtime=decoded resource={FIRAGA_PALETTE_ROWS_ID} file={} rows={}",dataset.manifest.resources[143].sha256,data.rows.len());}
    if let Some(data)=&dataset.firaga_stack_initialization {eprintln!("ROM_DATA runtime=decoded resource={FIRAGA_STACK_INITIALIZATION_ID} file={} groups={}",dataset.manifest.resources[144].sha256,data.word_pairs.len()+2);}
    if let Some(data)=&dataset.firaga_queued_transfer {eprintln!("ROM_DATA runtime=decoded resource={FIRAGA_QUEUED_TRANSFER_ID} file={} halfwords={}",dataset.manifest.resources[145].sha256,data.halfwords.len());}
    if let Some(data)=&dataset.white_flowers_signed_bytes {eprintln!("ROM_DATA runtime=decoded resource={WHITE_FLOWERS_SIGNED_BYTES_ID} file={} values={}",dataset.manifest.resources[146].sha256,data.values.len());}
    if let Some(data)=&dataset.white_flowers_isolated_values {eprintln!("ROM_DATA runtime=decoded resource={WHITE_FLOWERS_ISOLATED_VALUES_ID} file={} row_values={}",dataset.manifest.resources[147].sha256,data.row.len());}
    if let Some(data) = &dataset.tilemap_transfer_directory {
        eprintln!(
            "ROM_DATA runtime=decoded resource={TILEMAP_TRANSFER_DIRECTORY_ID} slots={} rows={} descriptors={}",
            data.slots.len(), data.rows.len(), data.descriptors.len(),
        );
    }
    if let Some(data) = &dataset.indexed_tilemap_controls {
        eprintln!(
            "ROM_DATA runtime=decoded resource={INDEXED_TILEMAP_CONTROLS_ID} slots={}",
            data.slots.len(),
        );
    }
    if let Some(bytes) = &dataset.tilemap_stream_bank_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={TILEMAP_STREAM_BANK_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.tilemap_transfer_lz77_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={TILEMAP_TRANSFER_LZ77_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.tilemap_type3_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={TILEMAP_TYPE3_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.tilemap_type2_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={TILEMAP_TYPE2_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.tilemap_direct_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={TILEMAP_DIRECT_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.compact_cell_bank_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={COMPACT_CELL_BANK_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.background_effect_graphics_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={BACKGROUND_EFFECT_GRAPHICS_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.localized_obj_animation_banks_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={LOCALIZED_OBJ_ANIMATION_BANKS_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.background_screen_banks_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={BACKGROUND_SCREEN_BANKS_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.physical_audio_banks_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={PHYSICAL_AUDIO_BANKS_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.physical_compact_obj_region_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={PHYSICAL_COMPACT_OBJ_REGION_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.screen_update_table_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={SCREEN_UPDATE_TABLES_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.counted_effect_table_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={COUNTED_EFFECT_TABLES_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.grouped_selection_table_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={GROUPED_SELECTION_TABLES_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.fixed_screen_map_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={FIXED_SCREEN_MAPS_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.localized_layout_table_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={LOCALIZED_LAYOUT_TABLES_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.direct_rectangle_directory_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={DIRECT_RECTANGLE_DIRECTORY_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.indexed_ui_tilemaps_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={INDEXED_UI_TILEMAPS_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.map_height_digits_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={MAP_HEIGHT_DIGITS_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.queued_ui_maps_bytes {
        eprintln!(
            "ROM_DATA runtime=encoded resource={QUEUED_UI_MAPS_ID} source_bytes={}",
            bytes.len(),
        );
    }
    if let Some(bytes) = &dataset.physical_unit_obj_bank_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={PHYSICAL_UNIT_OBJ_BANK_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.screen_palette_bank_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={SCREEN_PALETTE_BANK_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.indexed_tile_attributes_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={INDEXED_TILE_ATTRIBUTES_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.screen_curve_bank_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={SCREEN_CURVE_BANK_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.full_screen_map_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={FULL_SCREEN_MAP_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.save_crc32_table_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={SAVE_CRC32_TABLE_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.screen_effect_motion_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={SCREEN_EFFECT_MOTION_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.localized_inline_ui_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={LOCALIZED_INLINE_UI_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.direct_rectangle_bank_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={DIRECT_RECTANGLE_BANK_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.queued_matrix_sources_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={QUEUED_MATRIX_SOURCES_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.menu_selection_banks_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={MENU_SELECTION_BANKS_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.flash_and_division_tables_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={FLASH_AND_DIVISION_TABLES_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(bytes) = &dataset.indexed_pair_membership_tables_bytes {
        println!(
            "ROM_DATA runtime=encoded resource={INDEXED_PAIR_MEMBERSHIP_TABLES_ID} source_bytes={}",
            bytes.len()
        );
    }
    if let Some(data)=&dataset.indexed_graphics {eprintln!("ROM_DATA runtime=decoded resource={INDEXED_GRAPHICS_ID} file={} archives={}",dataset.manifest.resources[82].sha256,data.archives.len());}
    if let Some(data)=&dataset.world_records38 {eprintln!("ROM_DATA runtime=decoded resource={WORLD_RECORDS38_ID} file={} records={}",dataset.manifest.resources[81].sha256,data.records.len());}
    if let Some(data)=&dataset.parameter_records27 {eprintln!("ROM_DATA runtime=decoded resource={PARAMETER_RECORDS27_ID} file={} records={}",dataset.manifest.resources[80].sha256,data.records.len());}
    if let Some(data)=&dataset.event_records12 {eprintln!("ROM_DATA runtime=decoded resource={EVENT_RECORDS12_ID} file={} records={}",dataset.manifest.resources[79].sha256,data.records.len());}
    if let Some(data)=&dataset.selection_byte_tables {eprintln!("ROM_DATA runtime=decoded resource={SELECTION_BYTE_TABLES_ID} file={} thresholds={} weights={}",dataset.manifest.resources[78].sha256,data.thresholds.len(),data.weights.len());}
    if let Some(data)=&dataset.mission_records70 {eprintln!("ROM_DATA runtime=decoded resource={MISSION_RECORDS70_ID} file={} records={}",dataset.manifest.resources[77].sha256,data.records.len());}
    if let Some(data)=&dataset.conditional_records8 {eprintln!("ROM_DATA runtime=decoded resource={CONDITIONAL_RECORDS8_ID} file={} records={}",dataset.manifest.resources[76].sha256,data.records.len());}
    if let Some(data)=&dataset.records4 {eprintln!("ROM_DATA runtime=decoded resource={RECORDS4_ID} file={} records={}",dataset.manifest.resources[75].sha256,data.records.len());}
    if let Some(data)=&dataset.metadata28 {eprintln!("ROM_DATA runtime=decoded resource={METADATA28_ID} file={} records={}",dataset.manifest.resources[74].sha256,data.records.len());}
    if let Some(data)=&dataset.encounter_coordinates {eprintln!("ROM_DATA runtime=decoded resource={ENCOUNTER_COORDINATES_ID} file={} lists={}",dataset.manifest.resources[73].sha256,data.lists.len());}
    if let Some(data)= &dataset.encounter_unit_templates {
        eprintln!("ROM_DATA runtime=decoded resource={ENCOUNTER_UNIT_TEMPLATES_ID} file={} records={}",dataset.manifest.resources[72].sha256,data.records.len());
    }
    if let Some(data)= &dataset.encounter_headers {
        eprintln!("ROM_DATA runtime=decoded resource={ENCOUNTER_HEADERS_ID} file={} headers={}",dataset.manifest.resources[71].sha256,data.headers.len());
    }
    if let Some(data)= &dataset.world_roads {
        eprintln!("ROM_DATA runtime=decoded resource={WORLD_ROADS_ID} file={} paths={}",dataset.manifest.resources[70].sha256,data.paths.len());
    }
    if let Some(data)= &dataset.world_nodes {
        eprintln!("ROM_DATA runtime=decoded resource={WORLD_NODES_ID} file={} nodes={}",dataset.manifest.resources[69].sha256,data.nodes.len());
    }
    if let Some(data)= &dataset.word_task_obj_animations {
        eprintln!("ROM_DATA runtime=decoded resource={WORD_TASK_OBJ_ANIMATIONS_ID} file={} banks={} lists={} frames={}",dataset.manifest.resources[68].sha256,data.banks.len(),data.banks.iter().map(|b|b.lists.len()).sum::<usize>(),data.banks.iter().flat_map(|b|&b.sequences).map(|s|s.frames.len()).sum::<usize>());
    }
    if let Some(data)= &dataset.map_raster_palettes {
        eprintln!("ROM_DATA runtime=decoded resource={MAP_RASTER_PALETTES_ID} file={} records={}",dataset.manifest.resources[49].sha256,data.programs.len());
    }
    if let Some(data)= &dataset.auxiliary_commands {
        eprintln!("ROM_DATA runtime=decoded resource={AUXILIARY_COMMANDS_ID} file={} records={}",dataset.manifest.resources[47].sha256,data.commands.len());
    }
    if let Some(data)= &dataset.auxiliary_archive {
        eprintln!("ROM_DATA runtime=decoded resource={AUXILIARY_ARCHIVE_ID} file={} records={}",dataset.manifest.resources[48].sha256,data.banks.iter().flat_map(|b|&b.programs).map(|p|p.instructions.len()).sum::<usize>());
    }
    if let Some(links)= &dataset.item_links {
        eprintln!("ROM_DATA runtime=decoded resource={ITEM_LINKS_ID} file={} records={}",dataset.manifest.resources[17].sha256,links.records.len());
    }
    if let Some(items) = &dataset.items {
        eprintln!("ROM_DATA runtime=decoded resource={ITEM_RECORDS_ID} file={} records={}",dataset.manifest.resources[16].sha256,items.records.len());
    }
    if let Some(graphics) = &dataset.ui_graphics {
        eprintln!("ROM_DATA runtime=decoded resource={UI_CUSTOM_GRAPHICS_ID} file={} banks={}", dataset.manifest.resources[15].sha256, graphics.banks.len());
    }
    if let Some(palettes) = &dataset.ui_palettes {
        eprintln!("ROM_DATA runtime=decoded resource={UI_RAW_PALETTES_ID} file={} banks={}", dataset.manifest.resources[14].sha256, palettes.banks.len());
    }
    if let Some(graphics) = &dataset.obj_graphics {
        eprintln!("ROM_DATA runtime=decoded resource={OBJ_CUSTOM_GRAPHICS_ID} file={} banks={} selector_tables={}", dataset.manifest.resources[13].sha256, graphics.banks.len(), graphics.pointer_tables.len());
    }
    if let Some(banks) = &dataset.obj_animations {
        eprintln!("ROM_DATA runtime=decoded resource={OBJ_ANIMATION_BANKS_ID} file={} banks={}", dataset.manifest.resources[12].sha256, banks.banks.len());
    }
    if let Some(lists) = &dataset.obj_lists {
        eprintln!("ROM_DATA runtime=decoded resource={OBJ_STATIC_LISTS_ID} file={} lists={}", dataset.manifest.resources[11].sha256, lists.lists.len());
    }
    if let (Some(font), Some(keyboard)) = (&dataset.font_bank, &dataset.name_keyboard) {
        eprintln!("ROM_DATA runtime=decoded resource={FONT_BANK_ID} file={} glyphs={}", dataset.manifest.resources[9].sha256, font.glyphs.len());
        eprintln!("ROM_DATA runtime=decoded resource={NAME_KEYBOARD_ID} file={} pages={}", dataset.manifest.resources[10].sha256, keyboard.programs.len());
    }
    if let Some(texts) = &dataset.text_catalogs {
        eprintln!("ROM_DATA runtime=decoded resource={TEXT_CATALOGS_ID} source={} dataset={} file={} pointer_catalogs={} archive_catalogs={} glyphs={}",
            resources.source_sha256(), resources.dataset_sha256(), dataset.manifest.resources[8].sha256,
            texts.pointer_catalogs.len(), texts.archive_catalogs.len(), texts.glyphs.len());
    }
    if let Some(texts) = &dataset.short_texts {
        let mode = if resources.text_file_sha256().is_some() { "decoded" } else { "verified-only" };
        eprintln!("ROM_DATA runtime={mode} resource={SHORT_TEXTS_ID} source={} dataset={} file={} languages={} strings={} glyphs={}",
            resources.source_sha256(), resources.dataset_sha256(), dataset.manifest.resources[7].sha256,
            texts.languages.len(), texts.strings.len(), texts.glyphs.len());
    }
    if let Some(transfers) = &dataset.transfers {
        eprintln!("ROM_DATA runtime=decoded resource={BG_TRANSFER_PROGRAMS_ID} source={} dataset={} file={} controls={} tiles={}",
            resources.source_sha256(), resources.dataset_sha256(), dataset.manifest.resources[6].sha256,
            transfers.controls.len(), transfers.tiles.len());
    }
    Ok(())
}

pub fn prepare_and_attach(machine: &mut gba_core::Machine, status: bool) -> Result<(), String> {
    let prepared = prepare_startup(&machine.bus.rom, status)?;
    attach_from_directory(machine, &prepared.directory)
}

pub fn report_usage(machine: &gba_core::Machine) {
    if let Some(resources) = machine.bus.rom_resources() {
        let stats = resources.stats();
        eprintln!("ROM_DATA_USE resource={} dataset={} bus_reads={} host_rom_reads={} host_ram_reads={} dynamic_ram_reads={} validation_reads={} bus_source_mask={}",
            resources.resource_id(), resources.dataset_sha256(), stats.bus_reads, stats.host_rom_reads,
            stats.host_ram_reads, stats.dynamic_ram_reads, stats.validation_reads, stats.bus_source_mask);
        eprintln!("ROM_DATA_USE resource=graphics.obj-dimensions-derived dataset={} bus_reads={} source_bytes={} tables={} rows={:?}",
            resources.dataset_sha256(), stats.derived_bus_reads, stats.derived_source_bytes, stats.derived_table_mask, stats.derived_rows_mask);
        if let Some(bg) = resources.background_stats() {
            eprintln!("ROM_DATA_USE resource={BG_DESCRIPTORS_ID} dataset={} bus_reads={} projected_bytes={}",
                resources.dataset_sha256(),bg.bus_reads,bg.projected_bytes);
        }
        if let Some(palette) = resources.palette_stats() {
            eprintln!("ROM_DATA_USE resource={BG_BASE_PALETTES_ID} dataset={} bus_reads={} source_bytes={} lz77_calls={} decoded_bytes={}", resources.dataset_sha256(), palette.bus_reads, palette.source_bytes, palette.lz77_calls, palette.decoded_bytes);
        }
        if let Some(alternate) = resources.alternate_palette_stats() {
            eprintln!("ROM_DATA_USE resource={BG_ALTERNATE_PALETTES_ID} dataset={} bus_reads={} source_bytes={} table_bytes={} decoded_literal_bytes={}", resources.dataset_sha256(), alternate.bus_reads, alternate.source_bytes, alternate.table_bytes, alternate.decoded_literal_bytes);
        }
        if let Some(packet) = resources.packet_stats() {
            eprintln!("ROM_DATA_USE resource={BG_PACKET_PROGRAMS_ID} dataset={} bus_reads={} source_bytes={} typed_value_bytes={} lz77_calls={} decoded_body_bytes={} typed_hle_bytes={}", resources.dataset_sha256(), packet.bus_reads, packet.source_bytes, packet.typed_value_bytes, packet.lz77_calls, packet.decoded_body_bytes, packet.typed_hle_bytes);
        }
        if let Some(graphics) = resources.graphics_stats() {
            eprintln!("ROM_DATA_USE resource={BG_MAIN_GRAPHICS_ID} dataset={} bus_reads={} source_bytes={} decoded_literal_bytes={}",
                resources.dataset_sha256(), graphics.bus_reads, graphics.source_bytes, graphics.decoded_literal_bytes);
        }
        if let Some(i)=resources.metadata16_stats() {
            eprintln!("ROM_DATA_USE resource={METADATA16_ID} dataset={} bus_reads={} source_bytes={} alias_bytes={} display_bytes={} flag_bytes={} value_bytes={} opaque_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.alias_bytes,i.display_bytes,i.flag_bytes,i.value_bytes,i.opaque_bytes);
        }
        if let Some(i)=resources.metadata52_stats() {
            eprintln!("ROM_DATA_USE resource={METADATA52_ID} dataset={} bus_reads={} source_bytes={} header_bytes={} routing_bytes={} packed_bytes={} tail_bytes={} opaque_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.header_bytes,i.routing_bytes,i.packed_bytes,i.tail_bytes,i.opaque_bytes);
        }
        if let Some(i)=resources.metadata4_stats() {
            eprintln!("ROM_DATA_USE resource={METADATA4_ID} dataset={} bus_reads={} source_bytes={} selector_bytes={} value_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.selector_bytes,i.value_bytes);
        }
        if let Some(i)=resources.conditional_descriptor_bank_zero_stats() {
            eprintln!("ROM_DATA_USE resource={CONDITIONAL_DESCRIPTOR_BANK_ZERO_ID} dataset={} bus_reads={} source_bytes={} pointer_bytes={} field0_bytes={} field2_bytes={} field4_bytes={} kind_bytes={} byte7_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.pointer_bytes,i.field0_bytes,i.field2_bytes,i.field4_bytes,i.kind_bytes,i.byte7_bytes);
        }
        if let Some(i)=resources.conditional_property_masks_stats() {
            eprintln!("ROM_DATA_USE resource={CONDITIONAL_PROPERTY_MASKS_ID} dataset={} bus_reads={} source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);
        }
        if let Some(i)=resources.compact_obj_animations_stats() {
            eprintln!("ROM_DATA_USE resource={COMPACT_OBJ_ANIMATIONS_ID} dataset={} bus_reads={} source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);
        }
        if let Some(i)=resources.secondary_compact_obj_animations_stats() {
            eprintln!("ROM_DATA_USE resource={SECONDARY_COMPACT_OBJ_ANIMATIONS_ID} dataset={} bus_reads={} source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);
        }
        if let Some(i)=resources.tertiary_compact_obj_animations_stats() {
            eprintln!("ROM_DATA_USE resource={TERTIARY_COMPACT_OBJ_ANIMATIONS_ID} dataset={} bus_reads={} source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);
        }
        if let Some(i)=resources.quaternary_compact_obj_animations_stats() {
            eprintln!("ROM_DATA_USE resource={QUATERNARY_COMPACT_OBJ_ANIMATIONS_ID} dataset={} bus_reads={} source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);
        }
        if let Some(i)=resources.quinary_compact_obj_animations_stats() {
            eprintln!("ROM_DATA_USE resource={QUINARY_COMPACT_OBJ_ANIMATIONS_ID} dataset={} bus_reads={} source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);
        }
        if let Some(i)=resources.senary_compact_obj_animations_stats() {
            eprintln!("ROM_DATA_USE resource={SENARY_COMPACT_OBJ_ANIMATIONS_ID} dataset={} bus_reads={} source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);
        }
        if let Some(i)=resources.septenary_compact_obj_animations_stats() {
            eprintln!("ROM_DATA_USE resource={SEPTENARY_COMPACT_OBJ_ANIMATIONS_ID} dataset={} bus_reads={} source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);
        }
        if let Some(i)=resources.octonary_compact_obj_animations_stats() {
            eprintln!("ROM_DATA_USE resource={OCTONARY_COMPACT_OBJ_ANIMATIONS_ID} dataset={} bus_reads={} source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);
        }
        if let Some(i)=resources.ui_context_templates_stats() {
            eprintln!("ROM_DATA_USE resource={UI_CONTEXT_TEMPLATES_ID} dataset={} bus_reads={} source_bytes={} coordinate_bytes={} count_bytes={} flag_bytes={} opaque_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.coordinate_bytes,i.count_bytes,i.flag_bytes,i.opaque_bytes);
        }
        if let Some(i)=resources.compact_obj_catalog_stats() {
            eprintln!("ROM_DATA_USE resource={COMPACT_OBJ_CATALOG_ID} dataset={} bus_reads={} source_bytes={} host_reads={} red_spring_record_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.host_reads,i.red_spring_record_bytes);
        }
        if let Some(i)=resources.conditional_item_parameters_stats() {
            eprintln!("ROM_DATA_USE resource={CONDITIONAL_ITEM_PARAMETERS_ID} dataset={} bus_reads={} source_bytes={} byte00={} byte01={} value02_bytes={} record_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.byte00,i.byte01,i.value02_bytes,i.record_mask);
        }
        if let Some(stats) = resources.range_lookup_stats() {
            eprintln!(
                "ROM_DATA_USE resource={RANGE_LOOKUP_ID} dataset={} bus_reads={} source_bytes={} records_used={} text_id_bytes={}",
                resources.dataset_sha256(), stats.bus_reads, stats.source_bytes, stats.records_used,
                stats.text_id_bytes
            );
        }
        if let Some(i)=resources.tilemap_geometry_stats() {eprintln!("ROM_DATA_USE resource={TILEMAP_GEOMETRY_ID} dataset={} bus_reads={} source_bytes={} groups_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.groups_used);}
        if let Some(i)=resources.script39_registry_pose_stats() {eprintln!("ROM_DATA_USE resource={SCRIPT39_REGISTRY_POSES_ID} dataset={} bus_reads={} source_bytes={} index_bytes={} sequence_bytes={} pixel_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.index_bytes,i.sequence_bytes,i.pixel_bytes);}
        if let Some(i)=resources.script39_special_pose_stats() {eprintln!("ROM_DATA_USE resource={SCRIPT39_SPECIAL_POSES_ID} dataset={} bus_reads={} source_bytes={} index_bytes={} sequence_bytes={} object_bytes={} pixel_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.index_bytes,i.sequence_bytes,i.object_bytes,i.pixel_bytes);}
        if let Some(i)=resources.direct_indexed_graphics_stats() {eprintln!("ROM_DATA_USE resource={DIRECT_INDEXED_GRAPHICS_ID} dataset={} bus_reads={} source_bytes={} literal_bytes={} header_bytes={} index_bytes={} token_bytes={} decoded_payload_bytes={} dictionary_header_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.literal_bytes,i.header_bytes,i.index_bytes,i.token_bytes,i.decoded_payload_bytes,i.dictionary_header_bytes);}
        if let Some(i)=resources.direct_indexed_dictionary_stats() {eprintln!("ROM_DATA_USE resource={DIRECT_INDEXED_DICTIONARY_ID} dataset={} bus_reads={} source_bytes={} literal_pointer_bytes={} header_bytes={} index_bytes={} token_bytes={} payload_bytes={} dictionary_header_bytes={} dictionary_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.literal_pointer_bytes,i.header_bytes,i.index_bytes,i.token_bytes,i.payload_bytes,i.dictionary_header_bytes,i.dictionary_bytes);}
        if let Some(i)=resources.context_callback_descriptor_stats() {eprintln!("ROM_DATA_USE resource={CONTEXT_CALLBACK_DESCRIPTOR_ID} dataset={} bus_reads={} source_bytes={} constructor_literal_bytes={} callback_bytes={} delay_bytes={} flags_bytes={} opaque_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.constructor_literal_bytes,i.callback_bytes,i.delay_bytes,i.flags_bytes,i.opaque_bytes);}
        if let Some(i)=resources.conditional_language_pair_stats() {eprintln!("ROM_DATA_USE resource={CONDITIONAL_LANGUAGE_PAIR_ID} dataset={} bus_reads={} source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);}
        if let Some(i)=resources.text_reader_registry_stats() {eprintln!("ROM_DATA_USE resource={TEXT_READER_REGISTRY_ID} dataset={} bus_reads={} source_bytes={} literal_bytes={} callback_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.literal_bytes,i.callback_bytes);}
        if let Some(i)=resources.conditional_substitution_words_stats() {eprintln!("ROM_DATA_USE resource={CONDITIONAL_SUBSTITUTION_WORDS_ID} dataset={} bus_reads={} source_bytes={} literal_bytes={} word_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.literal_bytes,i.word_bytes);}
        if let Some(i)=resources.display_control_tables_stats() {eprintln!("ROM_DATA_USE resource={DISPLAY_CONTROL_TABLES_ID} dataset={} bus_reads={} source_bytes={} halfword_bytes={} pointer_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.halfword_bytes,i.pointer_bytes);}
        if let Some(i)=resources.compact_primary_alias_stats() {eprintln!("ROM_DATA_USE resource={COMPACT_PRIMARY_ALIAS_ID} dataset={} bus_reads={} source_bytes={} selector_bytes={} position_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.selector_bytes,i.position_bytes);}
        if let Some(i)=resources.observed_lz_stats() {eprintln!("ROM_DATA_USE resource={OBSERVED_LZ_ID} dataset={} bus_reads={} source_bytes={} hle_calls={} soil_source_bytes={:?} soil_hle_calls={:?} firaga_source_bytes={:?} firaga_hle_calls={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.hle_calls,i.soil_source_bytes_by_block,i.soil_hle_calls_by_block,i.firaga_source_bytes_by_block,i.firaga_hle_calls_by_block);}
        if let Some(i)=resources.constructor_template64_stats() {eprintln!("ROM_DATA_USE resource={CONSTRUCTOR_TEMPLATE64_ID} dataset={} bus_reads={} source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);}
        if let Some(i)=resources.observed_tilemap_stats() {eprintln!("ROM_DATA_USE resource={OBSERVED_TILEMAP_ID} dataset={} bus_reads={} source_bytes={} rectangle_bytes={:?} root_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.rectangle_bytes,i.root_bytes);}
        if let Some(bytes) = resources.tilemap_stream_bank_bytes_read() {
            eprintln!(
                "ROM_DATA_USE bank=tilemap-streams dataset={} bound_source_bytes={bytes} indexed_control_bytes={}",
                resources.dataset_sha256(),
                resources.tilemap_indexed_control_bytes_read().unwrap_or_default(),
            );
        }
        if let Some(i)=resources.observed_tilemap_descriptor_stats() {eprintln!("ROM_DATA_USE resource={OBSERVED_TILEMAP_DESCRIPTOR_ID} dataset={} bus_reads={} source_bytes={} descriptor_bytes={} wrapper_bytes={} transfer_descriptor_bytes={} transfer_wrapper_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.descriptor_bytes,i.wrapper_bytes,i.transfer_descriptor_bytes,i.transfer_wrapper_bytes);}
        if let Some(i)=resources.observed_tilemap_row_stats() {eprintln!("ROM_DATA_USE resource={OBSERVED_TILEMAP_ROW_ID} dataset={} bus_reads={} source_bytes={} transfer_source_bytes={} list_source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.transfer_source_bytes,i.list_source_bytes);}
        if let Some(i)=resources.dma_register_directories_stats() {eprintln!("ROM_DATA_USE resource={DMA_REGISTER_DIRECTORIES_ID} dataset={} bus_reads={} directory_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.directory_bytes);}
        if let Some(i)=resources.iwram_memory_helpers_stats() {eprintln!("ROM_DATA_USE resource={IWRAM_MEMORY_HELPERS_ID} dataset={} bus_reads={} helper_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.helper_bytes);}
        if let Some(i) = resources.adjacent_offset_tables_stats() {
            let directions = if i.direction_bytes != [0, 0] {
                format!(" direction_bytes={:?}", i.direction_bytes)
            } else {
                String::new()
            };
            let list_directions = if i.five_byte_list_direction_bytes != 0 {
                format!(" five_byte_list_direction_bytes={}", i.five_byte_list_direction_bytes)
            } else {
                String::new()
            };
            eprintln!("ROM_DATA_USE resource={ADJACENT_OFFSET_TABLES_ID} dataset={} bus_reads={} table_bytes={:?}{directions}{list_directions}", resources.dataset_sha256(), i.bus_reads, i.table_bytes);
        }
        if let Some(i)=resources.indexed_records16_stats() {eprintln!("ROM_DATA_USE resource={INDEXED_RECORDS16_ID} dataset={} bus_reads={} source_bytes={} fields_mask={} record_mask={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.fields_mask,i.record_mask);}
        if let Some(i)=resources.indexed_words_3959_stats() {eprintln!("ROM_DATA_USE resource={INDEXED_WORDS_3959_ID} dataset={} bus_reads={} source_bytes={} fields_mask={} record_mask={:?} soil_e3838_source_bytes={} soil_e3838_record_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.fields_mask,i.record_mask,i.soil_e3838_source_bytes,i.soil_e3838_record_mask);}
        if let Some(i)=resources.thumb_switch_tables_stats() {eprintln!("ROM_DATA_USE resource={THUMB_SWITCH_TABLES_ID} dataset={} bus_reads={} source_bytes={} roots_mask={} destinations_mask={} additional_source_bytes={} additional_destinations_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.roots_mask,i.destinations_mask,i.additional_source_bytes,i.additional_destinations_mask);}
        if let Some(i)=resources.thumb_pc_literals_stats() {eprintln!("ROM_DATA_USE resource={THUMB_PC_LITERALS_ID} dataset={} bus_reads={} source_bytes={} literals_mask={:?} additional_source_bytes={} additional_mask={:?} observed_source_bytes={} observed_mask={:?} home_anchored_bytes={} home_anchored_mask={} home_observed_bytes={} home_observed_mask={} red_spring_observed_bytes={} red_spring_observed_mask={:?} red_spring_anchored_bytes={} red_spring_anchored_mask={} post_indexed_observed_bytes={} post_indexed_observed_mask={} post_indexed_anchored_bytes={} post_indexed_anchored_mask={} bank_observed_bytes={} bank_observed_mask={:?} blue_screw_observed_bytes={} blue_screw_observed_mask={} soil_evidence_observed_bytes={} soil_evidence_observed_mask={:?} soil_146_observed_bytes={} soil_146_observed_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.literals_mask,i.additional_source_bytes,i.additional_mask,i.observed_source_bytes,i.observed_mask,i.home_anchored_bytes,i.home_anchored_mask,i.home_observed_bytes,i.home_observed_mask,i.red_spring_observed_bytes,i.red_spring_observed_mask,i.red_spring_anchored_bytes,i.red_spring_anchored_mask,i.post_indexed_observed_bytes,i.post_indexed_observed_mask,i.post_indexed_anchored_bytes,i.post_indexed_anchored_mask,i.bank_observed_bytes,i.bank_observed_mask,i.blue_screw_observed_bytes,i.blue_screw_observed_mask,i.soil_evidence_observed_bytes,i.soil_evidence_observed_mask,i.soil_146_observed_bytes,i.soil_146_observed_mask);}
        if let Some(i)=resources.copied_halfword_lookups_stats() {eprintln!("ROM_DATA_USE resource={COPIED_HALFWORD_LOOKUPS_ID} dataset={} bus_reads={} table_bytes={} root_bytes={} tables={} roots={} soil_source_mask={}",resources.dataset_sha256(),i.bus_reads,i.table_bytes,i.root_bytes,i.table_mask,i.root_mask,i.soil_source_mask);}
        if let Some(i)=resources.indexed_halfwords_39a5_stats() {eprintln!("ROM_DATA_USE resource={INDEXED_HALFWORDS_39A5_ID} dataset={} bus_reads={} source_bytes={} values_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.values_mask);}
        if let Some(i)=resources.script_byte_lookup_3ad_stats() {eprintln!("ROM_DATA_USE resource={SCRIPT_BYTE_LOOKUP_3AD_ID} dataset={} bus_reads={} table_bytes={} root_bytes={} values_mask={}",resources.dataset_sha256(),i.bus_reads,i.table_bytes,i.root_bytes,i.values_mask);}
        if let Some(i)=resources.soil_scene_records_stats() {eprintln!("ROM_DATA_USE resource={SOIL_SCENE_RECORDS_ID} dataset={} bus_reads={} range_bytes={} sequence_bytes={} range_mask={} sequence_mask={}",resources.dataset_sha256(),i.bus_reads,i.range_bytes,i.sequence_bytes,i.range_mask,i.sequence_mask);}
        if let Some(i)=resources.soil_indirect_records_stats() {eprintln!("ROM_DATA_USE resource={SOIL_INDIRECT_RECORDS_ID} dataset={} bus_reads={} source_bytes={} record_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.record_mask);}
        if let Some(i)=resources.soil_indexed_bytes_stats() {eprintln!("ROM_DATA_USE resource={SOIL_INDEXED_BYTES_ID} dataset={} bus_reads={} source_bytes={} values_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.values_mask);}
        if let Some(i)=resources.soil_compact_record_stats() {eprintln!("ROM_DATA_USE resource={SOIL_COMPACT_RECORD_ID} dataset={} bus_reads={} record_bytes={} pointer_bytes={}",resources.dataset_sha256(),i.bus_reads,i.record_bytes,i.pointer_bytes);}
        if let Some(i)=resources.soil_scoped_values_stats() {eprintln!("ROM_DATA_USE resource={SOIL_SCOPED_VALUES_ID} dataset={} bus_reads={} source_bytes={} values_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.values_mask);}
        if let Some(i)=resources.soil_remaining_rectangles_stats() {eprintln!("ROM_DATA_USE resource={SOIL_REMAINING_RECTANGLES_ID} dataset={} bus_reads={} literal_bytes={} rectangle_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.literal_bytes,i.rectangle_bytes);}
        if let Some(i)=resources.firaga_copied_matrices_stats() {eprintln!("ROM_DATA_USE resource={FIRAGA_COPIED_MATRICES_ID} dataset={} bus_reads={} literal_bytes={:?} matrix_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.literal_bytes,i.matrix_bytes);}
        if let Some(i)=resources.firaga_compact_cells_stats() {eprintln!("ROM_DATA_USE resource={FIRAGA_COMPACT_CELLS_ID} dataset={} bus_reads={} source_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);}
        if let Some(i)=resources.firaga_indexed_obj_bank_stats() {eprintln!("ROM_DATA_USE resource={FIRAGA_INDEXED_OBJ_BANK_ID} dataset={} bus_reads={} source_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);}
        if let Some(i)=resources.firaga_compact_obj_bank_stats() {eprintln!("ROM_DATA_USE resource={FIRAGA_COMPACT_OBJ_BANK_ID} dataset={} bus_reads={} source_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);}
        if let Some(i)=resources.firaga_adjacent_compact_obj_bank_stats() {eprintln!("ROM_DATA_USE resource={FIRAGA_ADJACENT_COMPACT_OBJ_BANK_ID} dataset={} bus_reads={} source_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);}
        if let Some(i)=resources.firaga_6c12c8_obj_bank_stats() {eprintln!("ROM_DATA_USE resource={FIRAGA_6C12C8_OBJ_BANK_ID} dataset={} bus_reads={} source_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);}
        if let Some(i)=resources.firaga_transfer_program_stats() {eprintln!("ROM_DATA_USE resource={FIRAGA_TRANSFER_PROGRAM_ID} dataset={} bus_reads={} source_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);}
        if let Some(i)=resources.firaga_palette_rows_stats() {eprintln!("ROM_DATA_USE resource={FIRAGA_PALETTE_ROWS_ID} dataset={} bus_reads={} source_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);}
        if let Some(i)=resources.firaga_stack_initialization_stats() {eprintln!("ROM_DATA_USE resource={FIRAGA_STACK_INITIALIZATION_ID} dataset={} bus_reads={} source_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);}
        if let Some(i)=resources.firaga_queued_transfer_stats() {eprintln!("ROM_DATA_USE resource={FIRAGA_QUEUED_TRANSFER_ID} dataset={} bus_reads={} source_bytes={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes);}
        if let Some(i)=resources.white_flowers_signed_bytes_stats() {eprintln!("ROM_DATA_USE resource={WHITE_FLOWERS_SIGNED_BYTES_ID} dataset={} bus_reads={} source_bytes={} values_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.values_mask);}
        if let Some(i)=resources.white_flowers_isolated_values_stats() {eprintln!("ROM_DATA_USE resource={WHITE_FLOWERS_ISOLATED_VALUES_ID} dataset={} bus_reads={} row_bytes={} byte_bytes={} row_mask={}",resources.dataset_sha256(),i.bus_reads,i.row_source_bytes,i.byte_source_bytes,i.row_values_mask);}
        if let Some(i) = resources.tilemap_transfer_directory_stats() {
            eprintln!(
                "ROM_DATA_USE resource={TILEMAP_TRANSFER_DIRECTORY_ID} dataset={} bus_reads={} pointer_bytes={} count_bytes={} row_bytes={} descriptor_bytes={} wrapper_bytes={} bound_lz77_bus_bytes={} bound_lz77_calls={} bound_lz77_input_bytes={}",
                resources.dataset_sha256(), i.bus_reads, i.pointer_bytes, i.count_bytes,
                i.row_bytes, i.descriptor_bytes, i.wrapper_bytes,
                i.bound_lz77_bus_bytes, i.bound_lz77_calls, i.bound_lz77_input_bytes,
            );
        }
        if let Some(i)=resources.audio_extended_dispatch_stats() {
            eprintln!("ROM_DATA_USE resource={AUDIO_EXTENDED_DISPATCH_ID} dataset={} bus_reads={} source_bytes={} selector_mask={} host_reads={} host_source_bytes={}", resources.dataset_sha256(), i.bus_reads, i.source_bytes, i.selector_mask, i.host_reads, i.host_source_bytes);
        }
        if let Some(i) = resources.layered_obj_animations_stats() {
            let reads = i.fields.bus_reads + i.descriptor_reads + i.coordinate_reads
                + i.timeline_reads + i.event_reads + i.language_position_reads
                + i.title_position_reads + i.title_main_position_reads
                + i.title_opening_coordinate_reads + i.title_color_mode_position_reads
                + i.activation_reads + i.target_coordinate_reads + i.additional_geometry_reads;
            let bytes = i.fields.source_bytes + i.descriptor_bytes + i.coordinate_bytes
                + i.timeline_table_bytes + i.timeline_source_bytes + i.event_bytes
                + i.language_position_a_bytes + i.language_position_b_bytes
                + i.title_position_bytes + i.title_main_position_bytes
                + i.title_opening_coordinate_bytes + i.title_color_mode_position_bytes
                + i.activation_tick_bytes + i.activation_gate_bytes + i.target_coordinate_bytes
                + i.additional_geometry_bytes;
            eprintln!(
                "ROM_DATA_USE resource={LAYERED_OBJ_ANIMATIONS_ID} dataset={} bus_reads={reads} source_bytes={bytes} \
                 descriptor_bytes={} coordinate_bytes={} timeline_table_bytes={} timeline_source_bytes={} \
                 event_bytes={} host_reads={} language_position_a_bytes={} language_position_b_bytes={} \
                 activation_tick_bytes={} activation_gate_bytes={} target_coordinate_bytes={} \
                 additional_geometry_bytes={} title_position_bytes={} title_main_position_bytes={} \
                 title_opening_coordinate_bytes={} title_color_mode_position_bytes={}",
                resources.dataset_sha256(), i.descriptor_bytes, i.coordinate_bytes,
                i.timeline_table_bytes, i.timeline_source_bytes, i.event_bytes, i.fields.host_reads,
                i.language_position_a_bytes, i.language_position_b_bytes, i.activation_tick_bytes,
                i.activation_gate_bytes, i.target_coordinate_bytes, i.additional_geometry_bytes,
                i.title_position_bytes, i.title_main_position_bytes, i.title_opening_coordinate_bytes,
                i.title_color_mode_position_bytes,
            );
        }
        if let Some(i)=resources.conditional_descriptor_banks_stats() {
            eprintln!("ROM_DATA_USE resource={CONDITIONAL_DESCRIPTOR_BANKS_ID} dataset={} bus_reads={} source_bytes={} pointer_bytes={} field0_bytes={} field2_bytes={} field4_bytes={} kind_bytes={} byte7_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.pointer_bytes,i.field0_bytes,i.field2_bytes,i.field4_bytes,i.kind_bytes,i.byte7_bytes);
        }
        if let Some(i)=resources.conditional_packed_lookup_stats() {
            eprintln!("ROM_DATA_USE resource={CONDITIONAL_PACKED_LOOKUP_ID} dataset={} bus_reads={} source_bytes={} byte0_bytes={} packed1_bytes={} packed2_bytes={} byte3_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.byte0_bytes,i.packed1_bytes,i.packed2_bytes,i.byte3_bytes);
        }
        if let Some(i)=resources.conditional_four_byte_lookup_stats() {
            eprintln!("ROM_DATA_USE resource={CONDITIONAL_FOUR_BYTE_LOOKUP_ID} dataset={} bus_reads={} source_bytes={} first_field_bytes={} second_field_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.first_field_bytes,i.second_field_bytes);
        }
        if let Some(i)=resources.metadata2_stats() {
            eprintln!("ROM_DATA_USE resource={METADATA2_ID} dataset={} bus_reads={} source_bytes={} key_bytes={} value_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.key_bytes,i.value_bytes);
        }
        if let Some(i)=resources.default48_stats() {
            eprintln!("ROM_DATA_USE resource={DEFAULT48_ID} dataset={} bus_reads={} source_bytes={} header_bytes={} argument_bytes={} halfword_bytes={} flag_bytes={} tail_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.header_bytes,i.argument_bytes,i.halfword_bytes,i.flag_bytes,i.tail_bytes);
        }
        if let Some(i)=resources.constructor_alternates_stats() {
            eprintln!("ROM_DATA_USE resource={CONSTRUCTOR_ALTERNATES_ID} dataset={} bus_reads={} source_bytes={} pointer_bytes={} record_mask={} header_bytes={} argument_bytes={} halfword_bytes={} flag_bytes={} tail_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.pointer_bytes,i.record_mask,i.header_bytes,i.argument_bytes,i.halfword_bytes,i.flag_bytes,i.tail_bytes);
        }
        if let Some(i)=resources.metadata14_stats() {
            eprintln!("ROM_DATA_USE resource={METADATA14_ID} dataset={} bus_reads={} source_bytes={} records_used={} byte_fields={} halfword_bytes={} packed_bytes={} tail_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.records_used(),i.byte_fields,i.halfword_bytes,i.packed_bytes,i.tail_bytes);
        }
        if let Some(i)=resources.metadata12_stats() {
            eprintln!("ROM_DATA_USE resource={METADATA12_ID} dataset={} bus_reads={} source_bytes={} records_used={} primary_bytes={} secondary_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.records_used(),i.primary_bytes,i.secondary_bytes);
        }
        if let Some(i)=resources.global_pair_flags_stats() {
            eprintln!("ROM_DATA_USE resource={GLOBAL_PAIR_FLAGS_ID} dataset={} bus_reads={} source_bytes={} bytes_used={} byte_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.bytes_used(),i.byte_mask);
        }
        if let Some(i)=resources.evaluation_parameters_stats() {
            eprintln!("ROM_DATA_USE resource={EVALUATION_PARAMETERS_ID} dataset={} bus_reads={} source_bytes={} divisor_bytes={} weight_bytes={} bonus_bytes={} score_opaque_bytes={} threshold_bytes={} threshold_opaque_bytes={} threshold_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.divisor_bytes,i.weight_bytes,i.bonus_bytes,i.score_opaque_bytes,i.threshold_bytes,i.threshold_opaque_bytes,i.threshold_mask);
        }
        if let Some(i)=resources.progression_rewards_stats() {
            eprintln!("ROM_DATA_USE resource={PROGRESSION_REWARDS_ID} dataset={} bus_reads={} source_bytes={} delta_bytes={} discount_bytes={} opaque_bytes={} record_mask_lo={} record_mask_hi={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.delta_bytes,i.discount_bytes,i.opaque_bytes,i.record_mask[0],i.record_mask[1]);
        }
        if let Some(i)=resources.progression_gates_stats() {
            eprintln!("ROM_DATA_USE resource={PROGRESSION_GATES_ID} dataset={} bus_reads={} source_bytes={} requirement_bytes={} return_bytes={} output_bytes={} unused_bytes={} record_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.requirement_bytes,i.return_bytes,i.output_bytes,i.unused_bytes,i.record_mask);
        }
        if let Some(i)=resources.progression_selection_gates_stats() {
            eprintln!("ROM_DATA_USE resource={PROGRESSION_SELECTION_GATES_ID} dataset={} bus_reads={} source_bytes={} selector_bytes={} minimum01_bytes={} minimum02_bytes={} minimum04_bytes={} any_minima_bytes={} flag_bytes={} record_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.selector_bytes,i.minimum01_bytes,i.minimum02_bytes,i.minimum04_bytes,i.any_minima_bytes,i.flag_bytes,i.record_mask);
        }
        if let Some(i)=resources.aggregate_flag_keys_stats() {
            eprintln!("ROM_DATA_USE resource={AGGREGATE_FLAG_KEYS_ID} dataset={} bus_reads={} source_bytes={} key_bytes={} terminator_bytes={} entry_mask={:?}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.key_bytes,i.terminator_bytes,i.entry_mask);
        }
        if let Some(i)=resources.trade_parameters_stats() {
            eprintln!("ROM_DATA_USE resource={TRADE_PARAMETERS_ID} dataset={} bus_reads={} source_bytes={} opaque_bytes={} markup_low_bytes={} shared41_bytes={} discount_bytes={} record_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.opaque_bytes,i.markup_low_bytes,i.shared41_bytes,i.discount_bytes,i.record_mask);
        }
        if let Some(i)=resources.item_effect_parameters_stats() {
            eprintln!("ROM_DATA_USE resource={ITEM_EFFECT_PARAMETERS_ID} dataset={} bus_reads={} source_bytes={} coefficient_bytes={} shared05_bytes={} shared06_bytes={} record_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.coefficient_bytes,i.shared05_bytes,i.shared06_bytes,i.record_mask);
        }
        if let Some(i)=resources.audio_directory_stats() {
            eprintln!("ROM_DATA_USE resource={AUDIO_DIRECTORY_ID} dataset={} bus_reads={} source_bytes={} player_bytes={} directory_bytes={} header_bytes={} track_pointer_bytes={} player_mask={} songs_read={} headers_read={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.player_bytes,i.directory_bytes,i.header_bytes,i.track_pointer_bytes,i.player_mask,i.song_masks.iter().map(|v|v.count_ones()).sum::<u32>(),i.header_masks.iter().map(|v|v.count_ones()).sum::<u32>());
        }
        if let Some(i)=resources.audio_tones_stats() {
            eprintln!("ROM_DATA_USE resource={AUDIO_TONES_ID} dataset={} bus_reads={} source_bytes={} tone_bytes={} keymap_bytes={} wave_header_bytes={} pcm_bytes={} endpoint_bytes={} cgb_bytes={} host_reads={} host_source_bytes={} host_wave_header_bytes={} host_pcm_bytes={} host_endpoint_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.tone_bytes,i.keymap_bytes,i.wave_header_bytes,i.pcm_bytes,i.endpoint_bytes,i.cgb_bytes,i.host_reads,i.host_source_bytes,i.host_wave_header_bytes,i.host_pcm_bytes,i.host_endpoint_bytes);
        }
        if let Some(i)=resources.audio_sequences_stats() {
            eprintln!("ROM_DATA_USE resource={AUDIO_SEQUENCES_ID} dataset={} bus_reads={} source_bytes={} opcode_bytes={} operand_bytes={} clock_bytes={} command_bytes={} extended_bytes={} instructions_used={} clock_mask={} command_mask={} extended_mask={} host_reads={} host_source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.opcode_bytes,i.operand_bytes,i.clock_bytes,i.command_bytes,i.extended_bytes,i.instructions_used,i.clock_mask,i.command_mask,i.extended_mask,i.host_reads,i.host_source_bytes);
        }
        if let Some(i)=resources.audio_driver_stats() {
            eprintln!("ROM_DATA_USE resource={AUDIO_DRIVER_ID} dataset={} bus_reads={} source_bytes={} pcm_key_bytes={} pcm_base_bytes={} sample_count_bytes={} cgb_key_bytes={} cgb_base_bytes={} noise_bytes={} volume_bytes={} entries_used={:?} host_reads={} host_source_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.table_bytes[0],i.table_bytes[1],i.table_bytes[2],i.table_bytes[3],i.table_bytes[4],i.table_bytes[5],i.table_bytes[6],i.entries_used,i.host_reads,i.host_source_bytes);
        }
        if let Some(i)=resources.palette_effect_dispatch_stats() {
            eprintln!("ROM_DATA_USE resource={PALETTE_EFFECT_DISPATCH_ID} dataset={} bus_reads={} source_bytes={} callback_bytes={} null_bytes={} slot_mask={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.callback_bytes,i.null_bytes,i.slot_mask);
        }
        if let Some(i)=resources.palette_programs_stats() {
            eprintln!("ROM_DATA_USE resource={PALETTE_PROGRAMS_ID} dataset={} bus_reads={} source_bytes={} header_bytes={} command_bytes={} parameter_bytes={} producer_bytes={} programs_used={} producer_tables_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.header_bytes,i.command_bytes,i.parameter_bytes,i.producer_bytes,i.programs_used,i.producer_tables_used);
        }
        if let Some(i)=resources.blend_programs_stats() {
            eprintln!("ROM_DATA_USE resource={BLEND_PROGRAMS_ID} dataset={} bus_reads={} source_bytes={} header_bytes={} command_bytes={} producer_bytes={} programs_used={} producer_tables_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.header_bytes,i.command_bytes,i.producer_bytes,i.programs_used,i.producer_tables_used);
        }
        if let Some(i)=resources.task_descriptors_stats() {
            eprintln!("ROM_DATA_USE resource={TASK_DESCRIPTORS_ID} dataset={} bus_reads={} source_bytes={} callback_bytes={} context_size_bytes={} metadata_bytes={} records_used={} catalogs_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.callback_bytes,i.context_size_bytes,i.metadata_bytes,i.records_used,i.catalogs_used);
        }
        if let Some(i)=resources.effect_event_directories_stats() {
            eprintln!("ROM_DATA_USE resource={EFFECT_EVENT_DIRECTORIES_ID} dataset={} bus_reads={} source_bytes={} event_bytes={} selector_bytes={} dispatch_bytes={} event_records_used={} selectors_used={} dispatch_tables_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.event_bytes,i.selector_bytes,i.dispatch_bytes,i.event_records_used,i.selectors_used,i.dispatch_tables_used);
        }
        if let Some(i)=resources.script_commands_stats() {
            eprintln!("ROM_DATA_USE resource={SCRIPT_COMMANDS_ID} dataset={} bus_reads={} source_bytes={} advance_bytes={} callback_bytes={} commands_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.advance_bytes,i.callback_bytes,i.commands_used);
        }
        if let Some(i)=resources.script_archive_stats() {
            eprintln!("ROM_DATA_USE resource={SCRIPT_ARCHIVE_ID} dataset={} bus_reads={} source_bytes={} index_bytes={} opcode_bytes={} parameter_bytes={} key_bytes={} padding_bytes={} banks_used={} programs_used={} key_records_used={} padding_spans_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.index_bytes,i.opcode_bytes,i.parameter_bytes,i.key_bytes,i.padding_bytes,i.banks_used,i.programs_used,i.key_records_used,i.padding_spans_used);
        }
        if let Some(i)=resources.script_text_stats() {
            eprintln!("ROM_DATA_USE resource={SCRIPT_TEXT_ID} dataset={} bus_reads={} source_bytes={} top_index_bytes={} variant_index_bytes={} bank_index_bytes={} header_bytes={} encoded_control_bytes={} glyph_bytes={} command_bytes={} operand_bytes={} terminator_bytes={} decoded_tail_bytes={} alignment_bytes={} decoded_program_bytes={} languages_used={} banks_used={} programs_used={} variant_records_used={} alignment_spans_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.top_index_bytes,i.variant_index_bytes,i.bank_index_bytes,i.header_bytes,i.encoded_control_bytes,i.glyph_bytes,i.command_bytes,i.operand_bytes,i.terminator_bytes,i.decoded_tail_bytes,i.alignment_bytes,i.decoded_program_bytes,i.languages_used,i.banks_used,i.programs_used,i.variant_records_used,i.alignment_spans_used);
        }
        if let Some(i)=resources.script_coordinates_stats() {
            eprintln!("ROM_DATA_USE resource={SCRIPT_COORDINATES_ID} dataset={} bus_reads={} source_bytes={} index_bytes={} count_bytes={} coordinate_bytes={} alignment_bytes={} paths_used={} alignment_spans_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.index_bytes,i.count_bytes,i.coordinate_bytes,i.alignment_bytes,i.paths_used,i.alignment_spans_used);
        }
        if let Some(i)=resources.ui_choice_lists_stats() {
            eprintln!("ROM_DATA_USE resource={UI_CHOICE_LISTS_ID} dataset={} bus_reads={} source_bytes={} identifier_bytes={} coordinate_bytes={} opaque_bytes={} navigation_bytes={} lists_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.identifier_bytes,i.coordinate_bytes,i.opaque_bytes,i.navigation_bytes,i.lists_used);
        }
        if let Some(i)=resources.unit_obj_initial_pose_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_INITIAL_POSE_ID} dataset={} bus_reads={} source_bytes={} directory_bytes={} index_bytes={} sequence_header_bytes={} frame_bytes={} object_bytes={} pixel_bytes={} sequences_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.directory_bytes,i.index_bytes,i.sequence_header_bytes,i.frame_bytes,i.object_bytes,i.pixel_bytes,i.sequences_used);
        }
        if let Some(i)=resources.color_mode_palettes_stats() {
            eprintln!("ROM_DATA_USE resource={COLOR_MODE_PALETTES_ID} dataset={} bus_reads={} source_bytes={} unit_base_bytes={} companion_bytes={} supplemental_bytes={} shared_color_bytes={} special_unit_bytes={} selector_bytes={} fragments_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.unit_base_bytes,i.companion_bytes,i.supplemental_bytes,i.shared_color_bytes,i.special_unit_bytes,i.selector_bytes,i.fragments_used);
        }
        if let Some(i)=resources.unit_obj_equipment_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_EQUIPMENT_ID} dataset={} bus_reads={} source_bytes={} directory_bytes={} index_bytes={} sequence_header_bytes={} frame_bytes={} object_bytes={} pixel_bytes={} sequences_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.directory_bytes,i.index_bytes,i.sequence_header_bytes,i.frame_bytes,i.object_bytes,i.pixel_bytes,i.sequences_used);
        }
        if let Some(i)=resources.unit_obj_normal_battle_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_NORMAL_BATTLE_ID} dataset={} bus_reads={} source_bytes={} directory_bytes={} index_bytes={} sequence_header_bytes={} frame_bytes={} object_bytes={} pixel_bytes={} sequences_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.directory_bytes,i.index_bytes,i.sequence_header_bytes,i.frame_bytes,i.object_bytes,i.pixel_bytes,i.sequences_used);
        }
        if let Some(i)=resources.unit_obj_alternate_battle_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_ALTERNATE_BATTLE_ID} dataset={} bus_reads={} source_bytes={} directory_bytes={} index_bytes={} sequence_header_bytes={} frame_bytes={} object_bytes={} pixel_bytes={} sequences_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.directory_bytes,i.index_bytes,i.sequence_header_bytes,i.frame_bytes,i.object_bytes,i.pixel_bytes,i.sequences_used);
        }
        if let Some(i)=resources.unit_obj_script_special_normal_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_ID} dataset={} bus_reads={} source_bytes={} directory_bytes={} index_bytes={} sequence_header_bytes={} frame_bytes={} object_bytes={} pixel_bytes={} sequences_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.directory_bytes,i.index_bytes,i.sequence_header_bytes,i.frame_bytes,i.object_bytes,i.pixel_bytes,i.sequences_used);
        }
        if let Some(i)=resources.unit_obj_script_special_alternate_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_ID} dataset={} bus_reads={} source_bytes={} directory_bytes={} index_bytes={} sequence_header_bytes={} frame_bytes={} object_bytes={} pixel_bytes={} sequences_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.directory_bytes,i.index_bytes,i.sequence_header_bytes,i.frame_bytes,i.object_bytes,i.pixel_bytes,i.sequences_used);
        }
        if let Some(i)=resources.unit_obj_script_override_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_SCRIPT_OVERRIDE_ID} dataset={} bus_reads={} source_bytes={} directory_bytes={} index_bytes={} sequence_header_bytes={} frame_bytes={} object_bytes={} pixel_bytes={} sequences_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.directory_bytes,i.index_bytes,i.sequence_header_bytes,i.frame_bytes,i.object_bytes,i.pixel_bytes,i.sequences_used);
        }
        if let Some(i)=resources.unit_obj_script_registry_special_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_ID} dataset={} bus_reads={} source_bytes={} directory_bytes={} index_bytes={} sequence_header_bytes={} frame_bytes={} object_bytes={} pixel_bytes={} sequences_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.directory_bytes,i.index_bytes,i.sequence_header_bytes,i.frame_bytes,i.object_bytes,i.pixel_bytes,i.sequences_used);
        }
        if let Some(i)=resources.unit_obj_script_registry_generic_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_ID} dataset={} bus_reads={} source_bytes={} directory_bytes={} index_bytes={} sequence_header_bytes={} frame_bytes={} object_bytes={} pixel_bytes={} sequences_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.directory_bytes,i.index_bytes,i.sequence_header_bytes,i.frame_bytes,i.object_bytes,i.pixel_bytes,i.sequences_used);
        }
        if let Some(i)=resources.unit_obj_property_words_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_PROPERTY_WORDS_ID} dataset={} bus_reads={} source_bytes={} words_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.words_used);
        }
        if let Some(i)=resources.unit_obj_byte_property_words_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_BYTE_PROPERTY_WORDS_ID} dataset={} bus_reads={} source_bytes={} words_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.words_used);
        }
        if let Some(i)=resources.unit_obj_ffff_reader_fields_stats() {
            eprintln!("ROM_DATA_USE resource={UNIT_OBJ_FFFF_READER_FIELDS_ID} dataset={} bus_reads={} source_bytes={} property_bytes={} directory_bytes={} fields_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.property_bytes,i.directory_bytes,i.fields_used);
        }
        if let Some(i)=resources.slot_job_lookup_stats() {
            eprintln!("ROM_DATA_USE resource={SLOT_JOB_LOOKUP_ID} dataset={} bus_reads={} source_bytes={} slots_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.slots_used);
        }
        if let Some(i)=resources.observed_task_parameters_stats() {
            eprintln!("ROM_DATA_USE resource={OBSERVED_TASK_PARAMETERS_ID} dataset={} bus_reads={} source_bytes={} phase_threshold_bytes={} vertical_correction_bytes={} phases_used={} corrections_used={} battle_phase_threshold_bytes={} battle_draw_sequence_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.phase_threshold_bytes,i.vertical_correction_bytes,i.phases_used,i.corrections_used,i.battle_phase_threshold_bytes,i.battle_draw_sequence_bytes);
        }
        if let Some(i)=resources.constructor_obj_animation_stats() {
            eprintln!("ROM_DATA_USE resource={CONSTRUCTOR_OBJ_ANIMATION_ID} dataset={} bus_reads={} source_bytes={} threshold_bytes={} pointer_bytes={} phases_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.threshold_bytes,i.pointer_bytes,i.phases_used);
        }
        if let Some(i)=resources.task_cycle_deltas_stats() {
            eprintln!("ROM_DATA_USE resource={TASK_CYCLE_DELTAS_ID} dataset={} bus_reads={} source_bytes={} phases_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.phases_used);
        }
        if let Some(i)=resources.ui_raw_transfers_stats() {eprintln!("ROM_DATA_USE resource={UI_RAW_TRANSFERS_ID} dataset={} bus_reads={} source_bytes={} selector_bytes={} payload_bytes={} banks_used={} groups_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.selector_bytes,i.payload_bytes,i.banks_used,i.groups_used);}
        if let Some(i)=resources.dynamic_raw_fragments_stats() {eprintln!("ROM_DATA_USE resource={DYNAMIC_RAW_FRAGMENTS_ID} dataset={} bus_reads={} source_bytes={} selector_bytes={} payload_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.selector_bytes,i.payload_bytes);}
        if let Some(i)=resources.indexed_graphics_stats() {eprintln!("ROM_DATA_USE resource={INDEXED_GRAPHICS_ID} dataset={} bus_reads={} source_bytes={} selector_bytes={} archive_header_bytes={} index_bytes={} token_bytes={} literal_bytes={} dictionary_header_bytes={} dictionary_bytes={} context_bytes={} archives_used={} programs_used={} groups_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.selector_bytes,i.archive_header_bytes,i.index_bytes,i.token_bytes,i.literal_bytes,i.dictionary_header_bytes,i.dictionary_bytes,i.context_bytes,i.archives_used,i.programs_used,i.groups_used);}
        if let Some(i)=resources.world_records38_stats() {eprintln!("ROM_DATA_USE resource={WORLD_RECORDS38_ID} dataset={} bus_reads={} source_bytes={} byte01_bytes={} value02_bytes={} value04_bytes={} threshold_bytes={} opaque_bytes={} records_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.byte01_bytes,i.value02_bytes,i.value04_bytes,i.threshold_bytes,i.opaque_bytes,i.records_used);}
        if let Some(i)=resources.parameter_records27_stats() {eprintln!("ROM_DATA_USE resource={PARAMETER_RECORDS27_ID} dataset={} bus_reads={} source_bytes={} header_bytes={} packed_bytes={} value07_bytes={} byte09_bytes={} value0a_bytes={} signed0c_bytes={} flags0d_bytes={} operands0e_bytes={} operands10_bytes={} value12_bytes={} signed15_bytes={} opaque_bytes={} records_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.header_bytes,i.packed_bytes,i.value07_bytes,i.byte09_bytes,i.value0a_bytes,i.signed0c_bytes,i.flags0d_bytes,i.operands0e_bytes,i.operands10_bytes,i.value12_bytes,i.signed15_bytes,i.opaque_bytes,i.records_used);}
        if let Some(i)=resources.event_records12_stats() {eprintln!("ROM_DATA_USE resource={EVENT_RECORDS12_ID} dataset={} bus_reads={} source_bytes={} header_bytes={} key_bytes={} primary_bytes={} alternate_bytes={} parameter_bytes={} byte07_bytes={} flag_bytes={} opaque_bytes={} records_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.header_bytes,i.key_bytes,i.primary_bytes,i.alternate_bytes,i.parameter_bytes,i.byte07_bytes,i.flag_bytes,i.opaque_bytes,i.records_used);}
        if let Some(i)=resources.selection_byte_tables_stats() {eprintln!("ROM_DATA_USE resource={SELECTION_BYTE_TABLES_ID} dataset={} bus_reads={} source_bytes={} threshold_bytes={} weight_bytes={} threshold_positions_used={} weight_positions_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.threshold_bytes,i.weight_bytes,i.threshold_positions_used,i.weight_positions_used);}
        if let Some(i)=resources.mission_records70_stats() {eprintln!("ROM_DATA_USE resource={MISSION_RECORDS70_ID} dataset={} bus_reads={} source_bytes={} word_bytes={} packed_bytes={} operand_bytes={} inline_bytes={} byte_list_bytes={} scaled_bytes={} scalar_bytes={} mapped_bytes={} flag_bytes={} event_bytes={} records_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.word_bytes,i.packed_bytes,i.operand_bytes,i.inline_bytes,i.byte_list_bytes,i.scaled_bytes,i.scalar_bytes,i.mapped_bytes,i.flag_bytes,i.event_bytes,i.records_used);}
        if let Some(i)=resources.conditional_records8_stats() {eprintln!("ROM_DATA_USE resource={CONDITIONAL_RECORDS8_ID} dataset={} bus_reads={} source_bytes={} gate_bytes={} filter_bytes={} first_key_bytes={} first_operand_bytes={} second_key_bytes={} second_operand_bytes={} records_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.gate_bytes,i.filter_bytes,i.first_key_bytes,i.first_operand_bytes,i.second_key_bytes,i.second_operand_bytes,i.records_used);}
        if let Some(i)=resources.records4_stats() {eprintln!("ROM_DATA_USE resource={RECORDS4_ID} dataset={} bus_reads={} source_bytes={} field00_bytes={} field01_bytes={} field02_bytes={} field03_bytes={} records_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.field00_bytes,i.field01_bytes,i.field02_bytes,i.field03_bytes,i.records_used);}
        if let Some(i)=resources.metadata28_stats() {eprintln!("ROM_DATA_USE resource={METADATA28_ID} dataset={} bus_reads={} source_bytes={} halfword_bytes={} byte_bytes={} inline_bytes={} flag_bytes={} opaque_bytes={} records_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.halfword_bytes,i.byte_bytes,i.inline_bytes,i.flag_bytes,i.opaque_bytes,i.records_used);}
        if let Some(i)=resources.encounter_coordinates_stats() {eprintln!("ROM_DATA_USE resource={ENCOUNTER_COORDINATES_ID} dataset={} bus_reads={} source_bytes={} placement0_bytes={} random_bytes={} placement2_bytes={} default_bytes={} x_bytes={} y_bytes={} lists_used={} headers_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.placement0_bytes,i.random_bytes,i.placement2_bytes,i.default_bytes,i.x_bytes,i.y_bytes,i.lists_used,i.headers_used);}
        if let Some(i)=resources.encounter_unit_templates_stats() {
            eprintln!("ROM_DATA_USE resource={ENCOUNTER_UNIT_TEMPLATES_ID} dataset={} bus_reads={} source_bytes={} selector_bytes={} argument_bytes={} equipment_bytes={} auxiliary_bytes={} ability_bit_bytes={} optional_bytes={} flag_bytes={} control_bytes={} opaque_bytes={} records_used={} headers_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.selector_bytes,i.argument_bytes,i.equipment_bytes,i.auxiliary_bytes,i.ability_bit_bytes,i.optional_bytes,i.flag_bytes,i.control_bytes,i.opaque_bytes,i.records_used,i.headers_used);
        }
        if let Some(i)=resources.encounter_headers_stats() {
            eprintln!("ROM_DATA_USE resource={ENCOUNTER_HEADERS_ID} dataset={} bus_reads={} source_bytes={} unit_count_bytes={} map_bytes={} template_pointer_bytes={} placement_parameter_bytes={} placement_count_bytes={} position_pointer_bytes={} control_bytes={} opaque_bytes={} headers_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.unit_count_bytes,i.map_bytes,i.template_pointer_bytes,i.placement_parameter_bytes,i.placement_count_bytes,i.position_pointer_bytes,i.control_bytes,i.opaque_bytes,i.headers_used);
        }
        if let Some(i)=resources.world_roads_stats() {
            eprintln!("ROM_DATA_USE resource={WORLD_ROADS_ID} dataset={} bus_reads={} source_bytes={} count_bytes={} pointer_bytes={} sample_bytes={} opaque_bytes={} paths_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.count_bytes,i.pointer_bytes,i.sample_bytes,i.opaque_bytes,i.paths_used);
        }
        if let Some(i)=resources.world_nodes_stats() {
            eprintln!("ROM_DATA_USE resource={WORLD_NODES_ID} dataset={} bus_reads={} source_bytes={} coordinate_bytes={} path_id_bytes={} neighbor_bytes={} opaque_bytes={} nodes_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.coordinate_bytes,i.path_id_bytes,i.neighbor_bytes,i.opaque_bytes,i.nodes_used);
        }
        if let Some(i)=resources.word_task_obj_stats() {
            eprintln!("ROM_DATA_USE resource={WORD_TASK_OBJ_ANIMATIONS_ID} dataset={} bus_reads={} source_bytes={} index_bytes={} count_bytes={} attribute_bytes={} sequence_header_bytes={} frame_list_bytes={} duration_bytes={} host_reads={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.index_bytes,i.count_bytes,i.attribute_bytes,i.sequence_header_bytes,i.frame_list_bytes,i.duration_bytes,i.host_reads);
        }
        if let Some(i)=resources.map_raster_palettes_stats() {
            eprintln!("ROM_DATA_USE resource={MAP_RASTER_PALETTES_ID} dataset={} bus_reads={} source_bytes={} index_bytes={} header_bytes={} color_bytes={} programs_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.index_bytes,i.header_bytes,i.color_bytes,i.programs_used);
        }
        if let Some(i)=resources.auxiliary_commands_stats() {
            eprintln!("ROM_DATA_USE resource={AUXILIARY_COMMANDS_ID} dataset={} bus_reads={} source_bytes={} advance_bytes={} callback_bytes={} commands_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.advance_bytes,i.callback_bytes,i.commands_used);
        }
        if let Some(i)=resources.auxiliary_archive_stats() {
            eprintln!("ROM_DATA_USE resource={AUXILIARY_ARCHIVE_ID} dataset={} bus_reads={} source_bytes={} index_bytes={} opcode_bytes={} parameter_bytes={} alignment_bytes={} banks_used={} programs_used={} alignment_spans_used={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.index_bytes,i.opcode_bytes,i.parameter_bytes,i.alignment_bytes,i.banks_used,i.programs_used,i.alignment_spans_used);
        }
        if let Some(i)=resources.item_link_stats() {
            eprintln!("ROM_DATA_USE resource={ITEM_LINKS_ID} dataset={} bus_reads={} source_bytes={} count_bytes={} selector_bytes={} value_bytes={} opaque_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.count_bytes,i.selector_bytes,i.value_bytes,i.opaque_bytes);
        }
        if let Some(i)=resources.item_stats() {
            eprintln!("ROM_DATA_USE resource={ITEM_RECORDS_ID} dataset={} bus_reads={} source_bytes={} halfword_bytes={} signed_bytes={} other_bytes={}",resources.dataset_sha256(),i.bus_reads,i.source_bytes,i.halfword_bytes,i.signed_bytes,i.other_bytes);
        }
        if let Some(g) = resources.ui_graphics_stats() {
            eprintln!("ROM_DATA_USE resource={UI_CUSTOM_GRAPHICS_ID} dataset={} bus_reads={} source_bytes={} decoded_literal_bytes={} selector_bytes={} localized_source_bytes={} localized_literal_bytes={}", resources.dataset_sha256(), g.bus_reads, g.source_bytes, g.decoded_literal_bytes,g.selector_bytes,g.localized_source_bytes,g.localized_literal_bytes);
        }
        if let Some(g) = resources.table_graphics_stats() {
            eprintln!("ROM_DATA_UI_TABLE_USE dataset={} bus_reads={} source_bytes={} decoded_literal_bytes={} selector_bytes={} banks_used={} groups_used={}", resources.dataset_sha256(), g.bus_reads,g.source_bytes,g.decoded_literal_bytes,g.selector_bytes,g.banks_used,g.groups_used);
        }
        for (offset, bytes) in resources.ui_graphics_used_sources() {
            eprintln!("ROM_DATA_UI_GRAPHICS_SOURCE source={offset:08x} source_bytes={bytes}");
        }
        if let Some(p) = resources.ui_palette_stats() {
            eprintln!("ROM_DATA_USE resource={UI_RAW_PALETTES_ID} dataset={} bus_reads={} source_bytes={}", resources.dataset_sha256(), p.bus_reads, p.source_bytes);
        }
        if let Some(g) = resources.obj_graphics_stats() {
            eprintln!("ROM_DATA_USE resource={OBJ_CUSTOM_GRAPHICS_ID} dataset={} bus_reads={} source_bytes={} decoded_literal_bytes={} selector_bytes={}", resources.dataset_sha256(), g.bus_reads, g.source_bytes, g.decoded_literal_bytes, g.selector_bytes);
        }
        if let Some(a) = resources.obj_animation_stats() {
            eprintln!("ROM_DATA_USE resource={OBJ_ANIMATION_BANKS_ID} dataset={} bus_reads={} source_bytes={} index_bytes={} count_bytes={} attribute_bytes={} sequence_header_bytes={} frame_list_bytes={} duration_bytes={} host_reads={} zero_count_selector_bytes={} zero_count_host_reads={} localized_selector_bytes={} localized_source_bytes={} localized_host_reads={}",
                resources.dataset_sha256(), a.bus_reads, a.source_bytes, a.index_bytes, a.count_bytes, a.attribute_bytes, a.sequence_header_bytes, a.frame_list_bytes, a.duration_bytes, a.host_reads, a.zero_count_selector_bytes, a.zero_count_host_reads, a.localized_selector_bytes, a.localized_source_bytes, a.localized_host_reads);
        }
        if let Some(l) = resources.obj_list_stats() {
            eprintln!("ROM_DATA_USE resource={OBJ_STATIC_LISTS_ID} dataset={} bus_reads={} source_bytes={} count_bytes={} attribute_bytes={} host_reads={} directory_bytes={} actor_lookup_bytes={}",
                resources.dataset_sha256(), l.bus_reads, l.source_bytes, l.count_bytes, l.attribute_bytes, l.host_reads, l.directory_bytes, l.actor_lookup_bytes);
        }
        for (offset, guest, host) in resources.obj_list_used_sources() {
            eprintln!("ROM_DATA_OBJ_SOURCE source={offset:08x} guest={guest} host={host}");
        }
        if let Some(f) = resources.font_keyboard_stats() {
            eprintln!("ROM_DATA_USE resource={FONT_BANK_ID} dataset={} bus_reads={} glyph_bytes={} width_bytes={}", resources.dataset_sha256(), f.bus_reads, f.glyph_bytes, f.width_bytes);
            eprintln!("ROM_DATA_USE resource={NAME_KEYBOARD_ID} dataset={} index_bytes={} program_bytes={} row_width_bytes={} host_row_width_reads={}", resources.dataset_sha256(), f.keyboard_index_bytes, f.keyboard_program_bytes, f.keyboard_row_width_bytes, f.host_row_width_reads);
        }
        if let Some(t) = resources.text_catalog_stats() {
            eprintln!("ROM_DATA_USE resource={TEXT_CATALOGS_ID} dataset={} bus_reads={} source_bytes={} pointer_table_bytes={} string_bytes={} archive_index_bytes={} header_bytes={} encoded_control_bytes={} decoded_program_bytes={} glyph_bytes={} width_bytes={} substitution_callback_bytes={}",
                resources.dataset_sha256(),t.bus_reads,t.source_bytes,t.pointer_table_bytes,t.string_bytes,t.archive_index_bytes,t.header_bytes,t.encoded_control_bytes,t.decoded_program_bytes,t.glyph_bytes,t.width_bytes,t.substitution_callback_bytes);
        }
        if let Some(texts) = resources.text_stats() {
            eprintln!("ROM_DATA_USE resource={SHORT_TEXTS_ID} dataset={} bus_reads={} source_bytes={} table_bytes={} string_bytes={} glyph_bytes={} width_bytes={}",
                resources.dataset_sha256(), texts.bus_reads, texts.source_bytes, texts.table_bytes, texts.string_bytes, texts.glyph_bytes, texts.width_bytes);
        }
        if let Some(transfers) = resources.transfer_stats() {
            eprintln!("ROM_DATA_USE resource={BG_TRANSFER_PROGRAMS_ID} dataset={} bus_reads={} source_bytes={} control_bytes={} tile_bytes={}",
                resources.dataset_sha256(), transfers.bus_reads, transfers.source_bytes, transfers.control_bytes, transfers.tile_bytes);
        }
    }
}

fn write_synced(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("Cannot create {}: {e}", path.display()))?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|e| format!("Cannot finish {}: {e}", path.display()))
}

/// Publish only into an absent directory. An existing valid dataset is reused;
/// invalid data produce an explicit error, never a silent ROM fallback.
pub fn extract(path: &Path, source: &mut Extraction) -> Result<&'static str, String> {
    match fs::symlink_metadata(path) {
        Ok(_) => {
            verify(path, source)?;
            return Ok("reused");
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Cannot inspect output directory: {e}")),
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("Cannot create resources parent: {e}"))?;
    let temporary = tempfile::Builder::new()
        .prefix(".ffta-resources-")
        .tempdir_in(parent)
        .map_err(|e| format!("Cannot prepare resource directory: {e}"))?;
    write_dataset(temporary.path(), source, &mut write_synced)?;
    match fs::rename(temporary.path(), path) {
        Ok(()) => Ok("created"),
        // A concurrent writer may have published the same complete dataset.
        Err(_) if verify(path, source).is_ok() => Ok("reused"),
        Err(e) => Err(format!("Cannot publish resource directory: {e}")),
    }
}

fn write_dataset(
    path: &Path,
    source: &mut Extraction,
    write: &mut impl FnMut(&Path, &[u8]) -> Result<(), String>,
) -> Result<(), String> {
    write_dataset_inner(path, source, write, true)
}

fn write_dataset_inner(
    path: &Path,
    source: &mut Extraction,
    write: &mut impl FnMut(&Path, &[u8]) -> Result<(), String>,
    validate_written_files: bool,
) -> Result<(), String> {
    let data = toml::to_string_pretty(&source.dimensions)
        .map_err(|e| format!("Cannot encode dimensions: {e}"))?;
    let background = source
        .background
        .as_ref()
        .ok_or("Missing background descriptor extraction")?;
    let bg_data = encode_background(background)?;
    let palette_data = encode_palettes(
        &source
            .palettes
            .as_ref()
            .ok_or("Missing base palette extraction")?
            .decoded,
    )?;
    let alternate_palette_data = encode_alternate_palettes(
        &source.alternate_palettes.as_ref().ok_or("Missing alternate palette extraction")?.decoded,
    )?;
    let packet_program_data = encode_packet_programs(
        &source.packet_programs.as_ref().ok_or("Missing packet program extraction")?.decoded,
    )?;
    let main_graphic_data = source.main_graphics.as_ref()
        .map(|catalog| encode_main_graphics(&catalog.decoded)).transpose()?;
    let transfer_data = source.transfers.as_ref()
        .map(|catalog| encode_transfers(&catalog.decoded)).transpose()?;
    let short_text_data = source.short_texts.as_ref()
        .map(|catalog| encode_short_texts(&catalog.decoded)).transpose()?;
    let text_catalog_data = source.text_catalogs.as_ref().map(|catalog| encode_text_catalogs(&catalog.decoded)).transpose()?;
    let font_bank_data = source.font_bank.as_ref().map(|catalog| encode_font_bank(&catalog.decoded)).transpose()?;
    let name_keyboard_data = source.name_keyboard.as_ref().map(|catalog| encode_name_keyboard(&catalog.decoded)).transpose()?;
    let obj_list_data = source.obj_lists.as_ref().map(|catalog| encode_obj_lists(&catalog.decoded)).transpose()?;
    let obj_animation_data = source.obj_animations.as_ref().map(|catalog| encode_obj_animations(&catalog.decoded)).transpose()?;
    let obj_graphic_data = source.obj_graphics.as_ref().map(|catalog| encode_obj_graphics(&catalog.decoded)).transpose()?;
    let ui_palette_data = source.ui_palettes.as_ref().map(|catalog| encode_ui_palettes(&catalog.decoded)).transpose()?;
    let ui_graphic_data = source.ui_graphics.as_ref().map(|catalog| encode_ui_graphics(&catalog.decoded)).transpose()?;
    let item_data = source.items.as_ref().map(|catalog|encode_items(&catalog.decoded)).transpose()?;
    let item_link_data=source.item_links.as_ref().map(|catalog|encode_item_links(&catalog.decoded)).transpose()?;
    let metadata16_data=source.metadata16.as_ref().map(|catalog|encode_metadata16(&catalog.decoded)).transpose()?;
    let metadata52_data=source.metadata52.as_ref().map(|catalog|encode_metadata52(&catalog.decoded)).transpose()?;
    let metadata4_data=source.metadata4.as_ref().map(|catalog|encode_metadata4(&catalog.decoded)).transpose()?;
    let metadata2_data=source.metadata2.as_ref().map(|catalog|encode_metadata2(&catalog.decoded)).transpose()?;
    let default48_data=source.default48.as_ref().map(|catalog|encode_default48(&catalog.decoded)).transpose()?;
    let constructor_alternates_data=source.constructor_alternates.as_ref().map(|catalog|encode_constructor_alternates(&catalog.decoded)).transpose()?;
    let metadata14_data=source.metadata14.as_ref().map(|catalog|encode_metadata14(&catalog.decoded)).transpose()?;
    let metadata12_data=source.metadata12.as_ref().map(|catalog|encode_metadata12(&catalog.decoded)).transpose()?;
    let global_pair_flags_data=source.global_pair_flags.as_ref().map(|catalog|encode_global_pair_flags(&catalog.decoded)).transpose()?;
    let evaluation_parameters_data=source.evaluation_parameters.as_ref().map(|catalog|encode_evaluation_parameters(&catalog.decoded)).transpose()?;
    let progression_rewards_data=source.progression_rewards.as_ref().map(|catalog|encode_progression_rewards(&catalog.decoded)).transpose()?;
    let progression_gates_data=source.progression_gates.as_ref().map(|catalog|encode_progression_gates(&catalog.decoded)).transpose()?;
    let progression_selection_gates_data=source.progression_selection_gates.as_ref().map(|catalog|encode_progression_selection_gates(&catalog.decoded)).transpose()?;
    let aggregate_flag_keys_data=source.aggregate_flag_keys.as_ref().map(|catalog|encode_aggregate_flag_keys(&catalog.decoded)).transpose()?;
    let trade_parameters_data=source.trade_parameters.as_ref().map(|catalog|encode_trade_parameters(&catalog.decoded)).transpose()?;
    let item_effect_parameters_data=source.item_effect_parameters.as_ref().map(|catalog|encode_item_effect_parameters(&catalog.decoded)).transpose()?;
    let audio_directory_data=source.audio_directory.as_ref().map(|catalog|encode_audio_directory(&catalog.decoded)).transpose()?;
    let audio_tones_data=source.audio_tones.as_ref().map(|catalog|encode_audio_tones(&catalog.decoded)).transpose()?;
    let audio_sequences_data=source.audio_sequences.as_ref().map(|catalog|encode_audio_sequences(&catalog.decoded)).transpose()?;
    let audio_driver_data=source.audio_driver.as_ref().map(|catalog|encode_audio_driver(&catalog.decoded)).transpose()?;
    let palette_effect_dispatch_data=source.palette_effect_dispatch.as_ref().map(|catalog|encode_palette_effect_dispatch(&catalog.decoded)).transpose()?;
    let palette_programs_data=source.palette_programs.as_ref().map(|catalog|encode_palette_programs(&catalog.decoded)).transpose()?;
    let blend_programs_data=source.blend_programs.as_ref().map(|catalog|encode_blend_programs(&catalog.decoded)).transpose()?;
    let task_descriptors_data=source.task_descriptors.as_ref().map(|catalog|encode_task_descriptors(&catalog.decoded)).transpose()?;
    let effect_event_directories_data=source.effect_event_directories.as_ref().map(|catalog|encode_effect_event_directories(&catalog.decoded)).transpose()?;
    let script_commands_data=source.script_commands.as_ref().map(|catalog|encode_script_commands(&catalog.decoded)).transpose()?;
    let script_archive_data=source.script_archive.as_ref().map(|catalog|encode_script_archive(&catalog.decoded)).transpose()?;
    let script_text_data=source.script_text.as_ref().map(|catalog|encode_script_text(&catalog.decoded)).transpose()?;
    let script_coordinates_data=source.script_coordinates.as_ref().map(|catalog|encode_script_coordinates(&catalog.decoded)).transpose()?;
    let ui_choice_lists_data=source.ui_choice_lists.as_ref().map(|catalog|encode_ui_choice_lists(&catalog.decoded)).transpose()?;
    let unit_obj_initial_pose_data=source.unit_obj_initial_pose.as_ref().map(|catalog|encode_unit_obj_initial_pose(&catalog.decoded)).transpose()?;
    let color_mode_palettes_data=source.color_mode_palettes.as_ref().map(|catalog|encode_color_mode_palettes(&catalog.decoded)).transpose()?;
    let unit_obj_equipment_data=source.unit_obj_equipment.as_ref().map(|catalog|encode_unit_obj_equipment(&catalog.decoded)).transpose()?;
    let unit_obj_normal_battle_data=source.unit_obj_normal_battle.as_ref().map(|catalog|encode_unit_obj_normal_battle(&catalog.decoded)).transpose()?;
    let unit_obj_alternate_battle_data=source.unit_obj_alternate_battle.as_ref().map(|catalog|encode_unit_obj_alternate_battle(&catalog.decoded)).transpose()?;
    let unit_obj_script_special_normal_data=source.unit_obj_script_special_normal.as_ref().map(|catalog|encode_unit_obj_script_special_normal(&catalog.decoded)).transpose()?;
    let unit_obj_script_special_alternate_data=source.unit_obj_script_special_alternate.as_ref().map(|catalog|encode_unit_obj_script_special_alternate(&catalog.decoded)).transpose()?;
    let unit_obj_script_override_data=source.unit_obj_script_override.as_ref().map(|catalog|encode_unit_obj_script_override(&catalog.decoded)).transpose()?;
    let unit_obj_script_registry_special_data=source.unit_obj_script_registry_special.as_ref().map(|catalog|encode_unit_obj_script_registry_special(&catalog.decoded)).transpose()?;
    let unit_obj_script_registry_generic_data=source.unit_obj_script_registry_generic.as_ref().map(|catalog|encode_unit_obj_script_registry_generic(&catalog.decoded)).transpose()?;
    let unit_obj_property_words_data=source.unit_obj_property_words.as_ref().map(|catalog|encode_unit_obj_property_words(&catalog.decoded)).transpose()?;
    let unit_obj_byte_property_words_data=source.unit_obj_byte_property_words.as_ref().map(|catalog|encode_unit_obj_byte_property_words(&catalog.decoded)).transpose()?;
    let unit_obj_ffff_reader_fields_data=source.unit_obj_ffff_reader_fields.as_ref().map(|catalog|encode_unit_obj_ffff_reader_fields(&catalog.decoded)).transpose()?;
    let slot_job_lookup_data=source.slot_job_lookup.as_ref().map(|catalog|encode_slot_job_lookup(&catalog.decoded)).transpose()?;
    let observed_task_parameters_data=source.observed_task_parameters.as_ref().map(|catalog|encode_observed_task_parameters(&catalog.decoded)).transpose()?;
    let constructor_obj_animation_data=source.constructor_obj_animation.as_ref().map(|catalog|encode_constructor_obj_animation(&catalog.decoded)).transpose()?;
    let task_cycle_deltas_data=source.task_cycle_deltas.as_ref().map(|catalog|encode_task_cycle_deltas(&catalog.decoded)).transpose()?;
    let ui_raw_transfers_data=source.ui_raw_transfers.as_ref().map(|c|encode_ui_raw_transfers(&c.decoded)).transpose()?;
    let dynamic_raw_fragments_data=source.dynamic_raw_fragments.as_ref().map(|c|encode_dynamic_raw_fragments(&c.decoded)).transpose()?;
    let conditional_four_byte_lookup_data=source.conditional_four_byte_lookup.as_ref().map(|c|encode_conditional_four_byte_lookup(&c.decoded)).transpose()?;
    let conditional_packed_lookup_data=source.conditional_packed_lookup.as_ref().map(|c|encode_conditional_packed_lookup(&c.decoded)).transpose()?;
    let conditional_descriptor_banks_data=source.conditional_descriptor_banks.as_ref().map(|c|encode_conditional_descriptor_banks(&c.decoded)).transpose()?;
    let conditional_descriptor_bank_zero_data=source.conditional_descriptor_bank_zero.as_ref().map(|c|encode_conditional_descriptor_bank_zero(&c.decoded)).transpose()?;
    let conditional_property_masks_data=source.conditional_property_masks.as_ref().map(|c|encode_conditional_property_masks(&c.decoded)).transpose()?;
    let compact_obj_animations_data=source.compact_obj_animations.as_ref().map(|c|encode_compact_obj_animations(&c.decoded)).transpose()?;
    let secondary_compact_obj_animations_data=source.secondary_compact_obj_animations.as_ref().map(|c|encode_secondary_compact_obj_animations(&c.decoded)).transpose()?;
    let tertiary_compact_obj_animations_data=source.tertiary_compact_obj_animations.as_ref().map(|c|encode_tertiary_compact_obj_animations(&c.decoded)).transpose()?;
    let quaternary_compact_obj_animations_data=source.quaternary_compact_obj_animations.as_ref().map(|c|encode_quaternary_compact_obj_animations(&c.decoded)).transpose()?;
    let quinary_compact_obj_animations_data=source.quinary_compact_obj_animations.as_ref().map(|c|encode_quinary_compact_obj_animations(&c.decoded)).transpose()?;
    let senary_compact_obj_animations_data=source.senary_compact_obj_animations.as_ref().map(|c|encode_senary_compact_obj_animations(&c.decoded)).transpose()?;
    let septenary_compact_obj_animations_data=source.septenary_compact_obj_animations.as_ref().map(|c|encode_septenary_compact_obj_animations(&c.decoded)).transpose()?;
    let octonary_compact_obj_animations_data=source.octonary_compact_obj_animations.as_ref().map(|c|encode_octonary_compact_obj_animations(&c.decoded)).transpose()?;
    let ui_context_templates_data=source.ui_context_templates.as_ref().map(|c|encode_ui_context_templates(&c.decoded)).transpose()?;
    let compact_obj_catalog_data=source.compact_obj_catalog.as_ref().map(|c|encode_compact_obj_catalog(&c.decoded)).transpose()?;
    let layered_obj_animations_data=source.layered_obj_animations.as_ref().map(|c|encode_layered_obj_animations(&c.decoded)).transpose()?;
    let audio_extended_dispatch_data=source.audio_extended_dispatch.as_ref().map(|c|encode_audio_extended_dispatch(&c.decoded)).transpose()?;
    let conditional_item_parameters_data=source.conditional_item_parameters.as_ref().map(|c|encode_conditional_item_parameters(&c.decoded)).transpose()?;
    let range_lookup_data=source.range_lookup.as_ref().map(|c|encode_range_lookup(&c.decoded)).transpose()?;
    let tilemap_geometry_data=source.tilemap_geometry.as_ref().map(|c|encode_tilemap_geometry(&c.decoded)).transpose()?;
    let script39_registry_poses_data=source.script39_registry_poses.as_ref().map(|c|encode_script39_registry_poses(&c.decoded)).transpose()?;
    let script39_special_poses_data=source.script39_special_poses.as_ref().map(|c|encode_script39_special_poses(&c.decoded)).transpose()?;
    let direct_indexed_graphics_data=source.direct_indexed_graphics.as_ref().map(|c|encode_direct_indexed_graphics(&c.decoded)).transpose()?;
    let direct_indexed_dictionary_data=source.direct_indexed_dictionary.as_ref().map(|c|encode_direct_indexed_dictionary(&c.decoded)).transpose()?;
    let context_callback_descriptor_data=source.context_callback_descriptor.as_ref().map(|c|encode_context_callback_descriptor(&c.decoded)).transpose()?;
    let conditional_language_pair_data=source.conditional_language_pair.as_ref().map(|c|encode_conditional_language_pair(&c.decoded)).transpose()?;
    let text_reader_registry_data=source.text_reader_registry.as_ref().map(|c|encode_text_reader_registry(&c.decoded)).transpose()?;
    let conditional_substitution_words_data=source.conditional_substitution_words.as_ref().map(|c|encode_conditional_substitution_words(&c.decoded)).transpose()?;
    let display_control_tables_data=source.display_control_tables.as_ref().map(|c|encode_display_control_tables(&c.decoded)).transpose()?;
    let compact_primary_alias_data=source.compact_primary_alias.as_ref().map(|c|encode_compact_primary_alias(&c.decoded)).transpose()?;
    let observed_lz_data=source.observed_lz.as_ref().map(|c|encode_observed_lz(&c.decoded)).transpose()?;
    let constructor_template64_data=source.constructor_template64.as_ref().map(|c|encode_constructor_template64(&c.decoded)).transpose()?;
    let observed_tilemap_data=source.observed_tilemap.as_ref().map(|c|encode_observed_tilemap(&c.decoded)).transpose()?;
    let observed_tilemap_descriptor_data=source.observed_tilemap_descriptor.as_ref().map(|c|encode_observed_tilemap_descriptor(&c.decoded)).transpose()?;
    let observed_tilemap_row_data=source.observed_tilemap_row.as_ref().map(|c|encode_observed_tilemap_row(&c.decoded)).transpose()?;
    let dma_register_directories_data=source.dma_register_directories.as_ref().map(|c|encode_dma_register_directories(&c.decoded)).transpose()?;
    let iwram_memory_helpers_data=source.iwram_memory_helpers.as_ref().map(|c|encode_iwram_memory_helpers(&c.decoded)).transpose()?;
    let adjacent_offset_tables_data=source.adjacent_offset_tables.as_ref().map(|c|encode_adjacent_offset_tables(&c.decoded)).transpose()?;
    let indexed_records16_data=source.indexed_records16.as_ref().map(|c|encode_indexed_records16(&c.decoded)).transpose()?;
    let indexed_words_3959_data=source.indexed_words_3959.as_ref().map(|c|encode_indexed_words_3959(&c.decoded)).transpose()?;
    let thumb_switch_tables_data=source.thumb_switch_tables.as_ref().map(|c|encode_thumb_switch_tables(&c.decoded)).transpose()?;
    let thumb_pc_literals_data=source.thumb_pc_literals.as_ref().map(|c|encode_thumb_pc_literals(&c.decoded)).transpose()?;
    let copied_halfword_lookups_data=source.copied_halfword_lookups.as_ref().map(|c|encode_copied_halfword_lookups(&c.decoded)).transpose()?;
    let indexed_halfwords_39a5_data=source.indexed_halfwords_39a5.as_ref().map(|c|encode_indexed_halfwords_39a5(&c.decoded)).transpose()?;
    let script_byte_lookup_3ad_data=source.script_byte_lookup_3ad.as_ref().map(|c|encode_script_byte_lookup_3ad(&c.decoded)).transpose()?;
    let soil_scene_records_data=source.soil_scene_records.as_ref().map(|c|encode_soil_scene_records(&c.decoded)).transpose()?;
    let soil_indirect_records_data=source.soil_indirect_records.as_ref().map(|c|encode_soil_indirect_records(&c.decoded)).transpose()?;
    let soil_indexed_bytes_data=source.soil_indexed_bytes.as_ref().map(|c|encode_soil_indexed_bytes(&c.decoded)).transpose()?;
    let soil_compact_record_data=source.soil_compact_record.as_ref().map(|c|encode_soil_compact_record(&c.decoded)).transpose()?;
    let soil_scoped_values_data=source.soil_scoped_values.as_ref().map(|c|encode_soil_scoped_values(&c.decoded)).transpose()?;
    let soil_remaining_rectangles_data=source.soil_remaining_rectangles.as_ref().map(|c|encode_soil_remaining_rectangles(&c.decoded)).transpose()?;
    let firaga_copied_matrices_data=source.firaga_copied_matrices.as_ref().map(|c|encode_firaga_copied_matrices(&c.decoded)).transpose()?;
    let firaga_compact_cells_data=source.firaga_compact_cells.as_ref().map(|c|encode_firaga_compact_cells(&c.decoded)).transpose()?;
    let firaga_indexed_obj_bank_data=source.firaga_indexed_obj_bank.as_ref().map(|c|encode_firaga_indexed_obj_bank(&c.decoded)).transpose()?;
    let firaga_compact_obj_bank_data=source.firaga_compact_obj_bank.as_ref().map(|c|encode_firaga_compact_obj_bank(&c.decoded)).transpose()?;
    let firaga_adjacent_compact_obj_bank_data=source.firaga_adjacent_compact_obj_bank.as_ref().map(|c|encode_firaga_adjacent_compact_obj_bank(&c.decoded)).transpose()?;
    let firaga_6c12c8_obj_bank_data=source.firaga_6c12c8_obj_bank.as_ref().map(|c|encode_firaga_6c12c8_obj_bank(&c.decoded)).transpose()?;
    let firaga_transfer_program_data=source.firaga_transfer_program.as_ref().map(|c|encode_firaga_transfer_program(&c.decoded)).transpose()?;
    let firaga_palette_rows_data=source.firaga_palette_rows.as_ref().map(|c|encode_firaga_palette_rows(&c.decoded)).transpose()?;
    let firaga_stack_initialization_data=source.firaga_stack_initialization.as_ref().map(|c|encode_firaga_stack_initialization(&c.decoded)).transpose()?;
    let firaga_queued_transfer_data=source.firaga_queued_transfer.as_ref().map(|c|encode_firaga_queued_transfer(&c.decoded)).transpose()?;
    let white_flowers_signed_bytes_data=source.white_flowers_signed_bytes.as_ref().map(|c|encode_white_flowers_signed_bytes(&c.decoded)).transpose()?;
    let white_flowers_isolated_values_data=source.white_flowers_isolated_values.as_ref().map(|c|encode_white_flowers_isolated_values(&c.decoded)).transpose()?;
    let tilemap_transfer_directory_data = source.tilemap_transfer_directory.as_ref()
        .map(|catalog| encode_tilemap_transfer_directory(&catalog.decoded)).transpose()?;
    let indexed_tilemap_controls_data = source.indexed_tilemap_controls.as_ref()
        .map(serde_json::to_vec_pretty).transpose()
        .map_err(|error| format!("Cannot encode indexed tilemap controls: {error}"))?;
    let tilemap_stream_bank_data = source.tilemap_stream_bank.clone();
    let tilemap_transfer_lz77_data = source.tilemap_transfer_lz77.clone();
    let tilemap_type3_data = source.tilemap_type3.clone();
    let tilemap_type2_data = source.tilemap_type2.clone();
    let tilemap_direct_data = source.tilemap_direct.clone();
    let compact_cell_bank_data = source.compact_cell_bank.clone();
    let background_effect_graphics_data = source.background_effect_graphics.clone();
    let localized_obj_animation_banks_data = source.localized_obj_animation_banks.clone();
    let background_screen_banks_data = source.background_screen_banks.clone();
    let physical_audio_banks_data = source.physical_audio_banks.clone();
    let physical_compact_obj_region_data = source.physical_compact_obj_region.clone();
    let screen_update_table_data = source.screen_update_tables.clone();
    let counted_effect_table_data = source.counted_effect_tables.clone();
    let grouped_selection_table_data = source.grouped_selection_tables.clone();
    let fixed_screen_map_data = source.fixed_screen_maps.clone();
    let localized_layout_table_data = source.localized_layout_tables.clone();
    let direct_rectangle_directory_data = source.direct_rectangle_directory.clone();
    let indexed_ui_tilemaps_data = source.indexed_ui_tilemaps.clone();
    let map_height_digits_data = source.map_height_digits.clone();
    let queued_ui_maps_data = source.queued_ui_maps.clone();
    let physical_unit_obj_bank_data = source.physical_unit_obj_bank.clone();
    let screen_palette_bank_data = source.screen_palette_bank.clone();
    let indexed_tile_attributes_data = source.indexed_tile_attributes.clone();
    let screen_curve_bank_data = source.screen_curve_bank.clone();
    let full_screen_map_data = source.full_screen_map.clone();
    let save_crc32_table_data = source.save_crc32_table.clone();
    let screen_effect_motion_data = source.screen_effect_motion.clone();
    let localized_inline_ui_data = source.localized_inline_ui.clone();
    let direct_rectangle_bank_data = source.direct_rectangle_bank.clone();
    let queued_matrix_sources_data = source.queued_matrix_sources.clone();
    let menu_selection_banks_data = source.menu_selection_banks.clone();
    let flash_and_division_tables_data = source.flash_and_division_tables.clone();
    let indexed_pair_membership_tables_data = source.indexed_pair_membership_tables.clone();
    let indexed_graphics_data=source.indexed_graphics.as_ref().map(|c|encode_indexed_graphics(&c.decoded)).transpose()?;
    let world_records38_data=source.world_records38.as_ref().map(|c|encode_world_records38(&c.decoded)).transpose()?;
    let parameter_records27_data=source.parameter_records27.as_ref().map(|c|encode_parameter_records27(&c.decoded)).transpose()?;
    let event_records12_data=source.event_records12.as_ref().map(|c|encode_event_records12(&c.decoded)).transpose()?;
    let selection_byte_tables_data=source.selection_byte_tables.as_ref().map(|c|encode_selection_byte_tables(&c.decoded)).transpose()?;
    let mission_records70_data=source.mission_records70.as_ref().map(|c|encode_mission_records70(&c.decoded)).transpose()?;
    let conditional_records8_data=source.conditional_records8.as_ref().map(|c|encode_conditional_records8(&c.decoded)).transpose()?;
    let records4_data=source.records4.as_ref().map(|c|encode_records4(&c.decoded)).transpose()?;
    let metadata28_data=source.metadata28.as_ref().map(|c|encode_metadata28(&c.decoded)).transpose()?;
    let encounter_coordinates_data=source.encounter_coordinates.as_ref().map(|c|encode_encounter_coordinates(&c.decoded)).transpose()?;
    let encounter_unit_templates_data=source.encounter_unit_templates.as_ref().map(|catalog|encode_encounter_unit_templates(&catalog.decoded)).transpose()?;
    let encounter_headers_data=source.encounter_headers.as_ref().map(|catalog|encode_encounter_headers(&catalog.decoded)).transpose()?;
    let world_roads_data=source.world_roads.as_ref().map(|catalog|encode_world_roads(&catalog.decoded)).transpose()?;
    let world_nodes_data=source.world_nodes.as_ref().map(|catalog|encode_world_nodes(&catalog.decoded)).transpose()?;
    let word_task_obj_animations_data=source.word_task_obj_animations.as_ref().map(|catalog|encode_word_task_obj_animations(&catalog.decoded)).transpose()?;
    let map_raster_palettes_data=source.map_raster_palettes.as_ref().map(|catalog|encode_map_raster_palettes(&catalog.decoded)).transpose()?;
    let auxiliary_commands_data=source.auxiliary_scripts.as_ref().map(|catalog|encode_auxiliary_commands(&catalog.commands)).transpose()?;
    let auxiliary_archive_data=source.auxiliary_scripts.as_ref().map(|catalog|encode_auxiliary_archive(&catalog.decoded)).transpose()?;
    let mut files: Vec<&[u8]> = vec![data.as_bytes(), &bg_data, &palette_data, &alternate_palette_data, &packet_program_data];
    if let Some(bytes) = &main_graphic_data { files.push(bytes); }
    if let Some(bytes) = &transfer_data { files.push(bytes); }
    if let Some(bytes) = &short_text_data { files.push(bytes); }
    if let Some(bytes) = &text_catalog_data { files.push(bytes); }
    if let Some(bytes) = &font_bank_data { files.push(bytes); }
    if let Some(bytes) = &name_keyboard_data { files.push(bytes); }
    if let Some(bytes) = &obj_list_data { files.push(bytes); }
    if let Some(bytes) = &obj_animation_data { files.push(bytes); }
    if let Some(bytes) = &obj_graphic_data { files.push(bytes); }
    if let Some(bytes) = &ui_palette_data { files.push(bytes); }
    if let Some(bytes) = &ui_graphic_data { files.push(bytes); }
    if let Some(bytes) = &item_data {files.push(bytes);}
    if let Some(bytes) = &item_link_data {files.push(bytes);}
    if let Some(bytes) = &metadata16_data {files.push(bytes);}
    if let Some(bytes) = &metadata52_data {files.push(bytes);}
    if let Some(bytes) = &metadata4_data {files.push(bytes);}
    if let Some(bytes) = &metadata2_data {files.push(bytes);}
    if let Some(bytes) = &default48_data {files.push(bytes);}
    if let Some(bytes) = &constructor_alternates_data {files.push(bytes);}
    if let Some(bytes) = &metadata14_data {files.push(bytes);}
    if let Some(bytes) = &metadata12_data {files.push(bytes);}
    if let Some(bytes) = &global_pair_flags_data {files.push(bytes);}
    if let Some(bytes) = &evaluation_parameters_data {files.push(bytes);}
    if let Some(bytes) = &progression_rewards_data {files.push(bytes);}
    if let Some(bytes) = &progression_gates_data {files.push(bytes);}
    if let Some(bytes) = &progression_selection_gates_data {files.push(bytes);}
    if let Some(bytes) = &aggregate_flag_keys_data {files.push(bytes);}
    if let Some(bytes) = &trade_parameters_data {files.push(bytes);}
    if let Some(bytes) = &item_effect_parameters_data {files.push(bytes);}
    if let Some(bytes) = &audio_directory_data {files.push(bytes);}
    if let Some(bytes) = &audio_tones_data {files.push(bytes);}
    if let Some(bytes) = &audio_sequences_data {files.push(bytes);}
    if let Some(bytes) = &audio_driver_data {files.push(bytes);}
    if let Some(bytes) = &palette_effect_dispatch_data {files.push(bytes);}
    if let Some(bytes) = &palette_programs_data {files.push(bytes);}
    if let Some(bytes) = &blend_programs_data {files.push(bytes);}
    if let Some(bytes) = &task_descriptors_data {files.push(bytes);}
    if let Some(bytes) = &effect_event_directories_data {files.push(bytes);}
    if let Some(bytes) = &script_commands_data {files.push(bytes);}
    if let Some(bytes) = &script_archive_data {files.push(bytes);}
    if let Some(bytes) = &script_text_data {files.push(bytes);}
    if let Some(bytes) = &script_coordinates_data {files.push(bytes);}
    if let Some(bytes) = &auxiliary_commands_data {files.push(bytes);}
    if let Some(bytes) = &auxiliary_archive_data {files.push(bytes);}
    if let Some(bytes) = &map_raster_palettes_data {files.push(bytes);}
    if let Some(bytes) = &ui_choice_lists_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_initial_pose_data {files.push(bytes);}
    if let Some(bytes) = &color_mode_palettes_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_equipment_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_normal_battle_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_alternate_battle_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_script_special_normal_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_script_special_alternate_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_script_override_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_script_registry_special_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_script_registry_generic_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_property_words_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_byte_property_words_data {files.push(bytes);}
    if let Some(bytes) = &unit_obj_ffff_reader_fields_data {files.push(bytes);}
    if let Some(bytes) = &slot_job_lookup_data {files.push(bytes);}
    if let Some(bytes) = &observed_task_parameters_data {files.push(bytes);}
    if let Some(bytes) = &constructor_obj_animation_data {files.push(bytes);}
    if let Some(bytes) = &task_cycle_deltas_data {files.push(bytes);}
    if let Some(bytes) = &word_task_obj_animations_data {files.push(bytes);}
    if let Some(bytes) = &world_nodes_data {files.push(bytes);}
    if let Some(bytes) = &world_roads_data {files.push(bytes);}
    if let Some(bytes) = &encounter_headers_data {files.push(bytes);}
    if let Some(bytes) = &encounter_unit_templates_data {files.push(bytes);}
    if let Some(bytes)=&encounter_coordinates_data {files.push(bytes);}
    if let Some(bytes)=&metadata28_data {files.push(bytes);}
    if let Some(bytes)=&records4_data {files.push(bytes);}
    if let Some(bytes)=&conditional_records8_data {files.push(bytes);}
    if let Some(bytes)=&mission_records70_data {files.push(bytes);}
    if let Some(bytes)=&selection_byte_tables_data {files.push(bytes);}
    if let Some(bytes)=&event_records12_data {files.push(bytes);}
    if let Some(bytes)=&parameter_records27_data {files.push(bytes);}
    if let Some(bytes)=&world_records38_data {files.push(bytes);}
    if let Some(bytes)=&indexed_graphics_data {files.push(bytes);}
    if let Some(bytes)=&ui_raw_transfers_data {files.push(bytes);}
    if let Some(bytes)=&dynamic_raw_fragments_data {files.push(bytes);}
    if let Some(bytes)=&conditional_four_byte_lookup_data {files.push(bytes);}
    if let Some(bytes)=&conditional_packed_lookup_data {files.push(bytes);}
    if let Some(bytes)=&conditional_descriptor_banks_data {files.push(bytes);}
    if let Some(bytes)=&conditional_descriptor_bank_zero_data {files.push(bytes);}
    if let Some(bytes)=&conditional_property_masks_data {files.push(bytes);}
    if let Some(bytes)=&compact_obj_animations_data {files.push(bytes);}
    if let Some(bytes)=&secondary_compact_obj_animations_data {files.push(bytes);}
    if let Some(bytes)=&tertiary_compact_obj_animations_data {files.push(bytes);}
    if let Some(bytes)=&quaternary_compact_obj_animations_data {files.push(bytes);}
    if let Some(bytes)=&quinary_compact_obj_animations_data {files.push(bytes);}
    if let Some(bytes)=&senary_compact_obj_animations_data {files.push(bytes);}
    if let Some(bytes)=&septenary_compact_obj_animations_data {files.push(bytes);}
    if let Some(bytes)=&octonary_compact_obj_animations_data {files.push(bytes);}
    if let Some(bytes)=&ui_context_templates_data {files.push(bytes);}
    if let Some(bytes)=&compact_obj_catalog_data {files.push(bytes);}
    if let Some(bytes)=&layered_obj_animations_data {files.push(bytes);}
    if let Some(bytes)=&audio_extended_dispatch_data {files.push(bytes);}
    if let Some(bytes)=&conditional_item_parameters_data {files.push(bytes);}
    if let Some(bytes)=&range_lookup_data {files.push(bytes);}
    if let Some(bytes)=&tilemap_geometry_data {files.push(bytes);}
    if let Some(bytes)=&script39_registry_poses_data {files.push(bytes);}
    if let Some(bytes)=&script39_special_poses_data {files.push(bytes);}
    if let Some(bytes)=&direct_indexed_graphics_data {files.push(bytes);}
    if let Some(bytes)=&direct_indexed_dictionary_data {files.push(bytes);}
    if let Some(bytes)=&context_callback_descriptor_data {files.push(bytes);}
    if let Some(bytes)=&conditional_language_pair_data {files.push(bytes);}
    if let Some(bytes)=&text_reader_registry_data {files.push(bytes);}
    if let Some(bytes)=&conditional_substitution_words_data {files.push(bytes);}
    if let Some(bytes)=&display_control_tables_data {files.push(bytes);}
    if let Some(bytes)=&compact_primary_alias_data {files.push(bytes);}
    if let Some(bytes)=&observed_lz_data {files.push(bytes);}
    if let Some(bytes)=&constructor_template64_data {files.push(bytes);}
    if let Some(bytes)=&observed_tilemap_data {files.push(bytes);}
    if let Some(bytes)=&observed_tilemap_descriptor_data {files.push(bytes);}
    if let Some(bytes)=&observed_tilemap_row_data {files.push(bytes);}
    if let Some(bytes)=&dma_register_directories_data {files.push(bytes);}
    if let Some(bytes)=&iwram_memory_helpers_data {files.push(bytes);}
    if let Some(bytes)=&adjacent_offset_tables_data {files.push(bytes);}
    if let Some(bytes)=&indexed_records16_data {files.push(bytes);}
    if let Some(bytes)=&indexed_words_3959_data {files.push(bytes);}
    if let Some(bytes)=&thumb_switch_tables_data {files.push(bytes);}
    if let Some(bytes)=&thumb_pc_literals_data {files.push(bytes);}
    if let Some(bytes)=&copied_halfword_lookups_data {files.push(bytes);}
    if let Some(bytes)=&indexed_halfwords_39a5_data {files.push(bytes);}
    if let Some(bytes)=&script_byte_lookup_3ad_data {files.push(bytes);}
    if let Some(bytes)=&soil_scene_records_data {files.push(bytes);}
    if let Some(bytes)=&soil_indirect_records_data {files.push(bytes);}
    if let Some(bytes)=&soil_indexed_bytes_data {files.push(bytes);}
    if let Some(bytes)=&soil_compact_record_data {files.push(bytes);}
    if let Some(bytes)=&soil_scoped_values_data {files.push(bytes);}
    if let Some(bytes)=&soil_remaining_rectangles_data {files.push(bytes);}
    if let Some(bytes)=&firaga_copied_matrices_data {files.push(bytes);}
    if let Some(bytes)=&firaga_compact_cells_data {files.push(bytes);}
    if let Some(bytes)=&firaga_indexed_obj_bank_data {files.push(bytes);}
    if let Some(bytes)=&firaga_compact_obj_bank_data {files.push(bytes);}
    if let Some(bytes)=&firaga_adjacent_compact_obj_bank_data {files.push(bytes);}
    if let Some(bytes)=&firaga_6c12c8_obj_bank_data {files.push(bytes);}
    if let Some(bytes)=&firaga_transfer_program_data {files.push(bytes);}
    if let Some(bytes)=&firaga_palette_rows_data {files.push(bytes);}
    if let Some(bytes)=&firaga_stack_initialization_data {files.push(bytes);}
    if let Some(bytes)=&firaga_queued_transfer_data {files.push(bytes);}
    if let Some(bytes)=&white_flowers_signed_bytes_data {files.push(bytes);}
    if let Some(bytes)=&white_flowers_isolated_values_data {files.push(bytes);}
    if let Some(bytes) = &tilemap_transfer_directory_data {files.push(bytes);}
    if let Some(bytes) = &indexed_tilemap_controls_data {files.push(bytes);}
    if let Some(bytes) = &tilemap_stream_bank_data {files.push(bytes);}
    if let Some(bytes) = &tilemap_transfer_lz77_data {files.push(bytes);}
    if let Some(bytes) = &tilemap_type3_data {files.push(bytes);}
    if let Some(bytes) = &tilemap_type2_data {files.push(bytes);}
    if let Some(bytes) = &tilemap_direct_data {files.push(bytes);}
    if let Some(bytes) = &compact_cell_bank_data {
        files.push(bytes);
    }
    if let Some(bytes) = &background_effect_graphics_data {
        files.push(bytes);
    }
    if let Some(bytes) = &localized_obj_animation_banks_data {
        files.push(bytes);
    }
    if let Some(bytes) = &background_screen_banks_data {
        files.push(bytes);
    }
    if let Some(bytes) = &physical_audio_banks_data {
        files.push(bytes);
    }
    if let Some(bytes) = &physical_compact_obj_region_data {
        files.push(bytes);
    }
    if let Some(bytes) = &screen_update_table_data {
        files.push(bytes);
    }
    if let Some(bytes) = &counted_effect_table_data {
        files.push(bytes);
    }
    if let Some(bytes) = &grouped_selection_table_data {
        files.push(bytes);
    }
    if let Some(bytes) = &fixed_screen_map_data {
        files.push(bytes);
    }
    if let Some(bytes) = &localized_layout_table_data {
        files.push(bytes);
    }
    if let Some(bytes) = &direct_rectangle_directory_data {
        files.push(bytes);
    }
    if let Some(bytes) = &indexed_ui_tilemaps_data {
        files.push(bytes);
    }
    if let Some(bytes) = &map_height_digits_data {
        files.push(bytes);
    }
    if let Some(bytes) = &queued_ui_maps_data {
        files.push(bytes);
    }
    if let Some(bytes) = &physical_unit_obj_bank_data {
        files.push(bytes);
    }
    if let Some(bytes) = &screen_palette_bank_data {
        files.push(bytes);
    }
    if let Some(bytes) = &indexed_tile_attributes_data {
        files.push(bytes);
    }
    if let Some(bytes) = &screen_curve_bank_data {
        files.push(bytes);
    }
    if let Some(bytes) = &full_screen_map_data {
        files.push(bytes);
    }
    if let Some(bytes) = &save_crc32_table_data {
        files.push(bytes);
    }
    if let Some(bytes) = &screen_effect_motion_data {
        files.push(bytes);
    }
    if let Some(bytes) = &localized_inline_ui_data {
        files.push(bytes);
    }
    if let Some(bytes) = &direct_rectangle_bank_data {
        files.push(bytes);
    }
    if let Some(bytes) = &queued_matrix_sources_data {
        files.push(bytes);
    }
    if let Some(bytes) = &menu_selection_banks_data {
        files.push(bytes);
    }
    if let Some(bytes) = &flash_and_division_tables_data {
        files.push(bytes);
    }
    if let Some(bytes) = &indexed_pair_membership_tables_data {
        files.push(bytes);
    }
    source.set_file_hashes(&files)?;
    let manifest = toml::to_string_pretty(&source.manifest)
        .map_err(|e| format!("Cannot encode manifest: {e}"))?;
    check_dataset_budget(
        manifest.len(),
        data.len(),
        bg_data.len(),
        palette_data.len(),
        alternate_palette_data.len(),
        packet_program_data.len(),
        main_graphic_data.as_ref().map_or(0, Vec::len),
        transfer_data.as_ref().map_or(0, Vec::len),
        short_text_data.as_ref().map_or(0, Vec::len),
        text_catalog_data.as_ref().map_or(0, Vec::len),
        font_bank_data.as_ref().map_or(0, Vec::len),
        name_keyboard_data.as_ref().map_or(0, Vec::len),
        obj_list_data.as_ref().map_or(0, Vec::len),
        obj_animation_data.as_ref().map_or(0, Vec::len),
        obj_graphic_data.as_ref().map_or(0, Vec::len),
        ui_palette_data.as_ref().map_or(0, Vec::len),
        ui_graphic_data.as_ref().map_or(0, Vec::len),
        item_data.as_ref().map_or(0, Vec::len),
        item_link_data.as_ref().map_or(0, Vec::len),
        metadata16_data.as_ref().map_or(0, Vec::len),
        metadata52_data.as_ref().map_or(0, Vec::len),
        metadata4_data.as_ref().map_or(0, Vec::len),
        metadata2_data.as_ref().map_or(0, Vec::len),
        default48_data.as_ref().map_or(0, Vec::len),
        constructor_alternates_data.as_ref().map_or(0, Vec::len),
        metadata14_data.as_ref().map_or(0, Vec::len),
        metadata12_data.as_ref().map_or(0, Vec::len),
        global_pair_flags_data.as_ref().map_or(0, Vec::len),
        evaluation_parameters_data.as_ref().map_or(0, Vec::len),
        progression_rewards_data.as_ref().map_or(0, Vec::len),
        progression_gates_data.as_ref().map_or(0, Vec::len),
        progression_selection_gates_data.as_ref().map_or(0, Vec::len),
        aggregate_flag_keys_data.as_ref().map_or(0, Vec::len),
        trade_parameters_data.as_ref().map_or(0, Vec::len),
        item_effect_parameters_data.as_ref().map_or(0, Vec::len),
        audio_directory_data.as_ref().map_or(0, Vec::len),
        audio_tones_data.as_ref().map_or(0, Vec::len),
        audio_sequences_data.as_ref().map_or(0, Vec::len),
        audio_driver_data.as_ref().map_or(0, Vec::len),
        palette_effect_dispatch_data.as_ref().map_or(0, Vec::len),
        palette_programs_data.as_ref().map_or(0, Vec::len),
        blend_programs_data.as_ref().map_or(0, Vec::len),
        task_descriptors_data.as_ref().map_or(0, Vec::len),
        effect_event_directories_data.as_ref().map_or(0, Vec::len),
        script_commands_data.as_ref().map_or(0, Vec::len),
        script_archive_data.as_ref().map_or(0, Vec::len),
        script_text_data.as_ref().map_or(0, Vec::len),
        script_coordinates_data.as_ref().map_or(0, Vec::len),
        ui_choice_lists_data.as_ref().map_or(0, Vec::len),
        unit_obj_initial_pose_data.as_ref().map_or(0, Vec::len),
        color_mode_palettes_data.as_ref().map_or(0, Vec::len),
        unit_obj_equipment_data.as_ref().map_or(0, Vec::len),
        unit_obj_normal_battle_data.as_ref().map_or(0, Vec::len),
        unit_obj_alternate_battle_data.as_ref().map_or(0, Vec::len),
        unit_obj_script_special_normal_data.as_ref().map_or(0, Vec::len),
        unit_obj_script_special_alternate_data.as_ref().map_or(0, Vec::len),
        unit_obj_script_override_data.as_ref().map_or(0, Vec::len),
        unit_obj_script_registry_special_data.as_ref().map_or(0, Vec::len),
        unit_obj_script_registry_generic_data.as_ref().map_or(0, Vec::len),
        unit_obj_property_words_data.as_ref().map_or(0, Vec::len),
        unit_obj_byte_property_words_data.as_ref().map_or(0, Vec::len),
        unit_obj_ffff_reader_fields_data.as_ref().map_or(0, Vec::len),
        slot_job_lookup_data.as_ref().map_or(0, Vec::len),
        observed_task_parameters_data.as_ref().map_or(0, Vec::len),
        constructor_obj_animation_data.as_ref().map_or(0, Vec::len),
        task_cycle_deltas_data.as_ref().map_or(0, Vec::len),
        word_task_obj_animations_data.as_ref().map_or(0, Vec::len),
        world_nodes_data.as_ref().map_or(0, Vec::len),
        world_roads_data.as_ref().map_or(0, Vec::len),
        encounter_headers_data.as_ref().map_or(0, Vec::len),
        encounter_unit_templates_data.as_ref().map_or(0, Vec::len),
        encounter_coordinates_data.as_ref().map_or(0, Vec::len),
        metadata28_data.as_ref().map_or(0, Vec::len),
        records4_data.as_ref().map_or(0, Vec::len),
        conditional_records8_data.as_ref().map_or(0, Vec::len),
        mission_records70_data.as_ref().map_or(0, Vec::len),
        selection_byte_tables_data.as_ref().map_or(0, Vec::len),
        event_records12_data.as_ref().map_or(0, Vec::len),
        parameter_records27_data.as_ref().map_or(0, Vec::len),
        world_records38_data.as_ref().map_or(0, Vec::len),
        indexed_graphics_data.as_ref().map_or(0, Vec::len),
        ui_raw_transfers_data.as_ref().map_or(0, Vec::len),
        dynamic_raw_fragments_data.as_ref().map_or(0, Vec::len),
        conditional_four_byte_lookup_data.as_ref().map_or(0, Vec::len),
        conditional_packed_lookup_data.as_ref().map_or(0, Vec::len),
        conditional_descriptor_banks_data.as_ref().map_or(0, Vec::len),
        conditional_descriptor_bank_zero_data.as_ref().map_or(0, Vec::len),
        conditional_property_masks_data.as_ref().map_or(0, Vec::len),
        compact_obj_animations_data.as_ref().map_or(0, Vec::len),
        secondary_compact_obj_animations_data.as_ref().map_or(0, Vec::len),
        tertiary_compact_obj_animations_data.as_ref().map_or(0, Vec::len),
        quaternary_compact_obj_animations_data.as_ref().map_or(0, Vec::len),
        quinary_compact_obj_animations_data.as_ref().map_or(0, Vec::len),
        senary_compact_obj_animations_data.as_ref().map_or(0, Vec::len),
        septenary_compact_obj_animations_data.as_ref().map_or(0, Vec::len),
        octonary_compact_obj_animations_data.as_ref().map_or(0, Vec::len),
        ui_context_templates_data.as_ref().map_or(0, Vec::len),
        compact_obj_catalog_data.as_ref().map_or(0, Vec::len),
        layered_obj_animations_data.as_ref().map_or(0, Vec::len),
        audio_extended_dispatch_data.as_ref().map_or(0, Vec::len),
        conditional_item_parameters_data.as_ref().map_or(0, Vec::len),
        range_lookup_data.as_ref().map_or(0, Vec::len),
        tilemap_geometry_data.as_ref().map_or(0, Vec::len),
        script39_registry_poses_data.as_ref().map_or(0, Vec::len),
        script39_special_poses_data.as_ref().map_or(0, Vec::len),
        direct_indexed_graphics_data.as_ref().map_or(0, Vec::len),
        direct_indexed_dictionary_data.as_ref().map_or(0, Vec::len),
        context_callback_descriptor_data.as_ref().map_or(0, Vec::len),
        conditional_language_pair_data.as_ref().map_or(0, Vec::len),
        text_reader_registry_data.as_ref().map_or(0, Vec::len),
        conditional_substitution_words_data.as_ref().map_or(0, Vec::len),
        display_control_tables_data.as_ref().map_or(0, Vec::len),
        compact_primary_alias_data.as_ref().map_or(0, Vec::len),
        observed_lz_data.as_ref().map_or(0, Vec::len),
        map_raster_palettes_data.as_ref().map_or(0, Vec::len),
        auxiliary_commands_data.as_ref().map_or(0, Vec::len),
        auxiliary_archive_data.as_ref().map_or(0, Vec::len),
        constructor_template64_data.as_ref().map_or(0, Vec::len),
        observed_tilemap_data.as_ref().map_or(0, Vec::len),
        observed_tilemap_descriptor_data.as_ref().map_or(0, Vec::len),
        observed_tilemap_row_data.as_ref().map_or(0, Vec::len),
        dma_register_directories_data.as_ref().map_or(0, Vec::len),
        iwram_memory_helpers_data.as_ref().map_or(0, Vec::len),
        adjacent_offset_tables_data.as_ref().map_or(0, Vec::len),
        indexed_records16_data.as_ref().map_or(0, Vec::len),
        indexed_words_3959_data.as_ref().map_or(0, Vec::len),
        thumb_switch_tables_data.as_ref().map_or(0, Vec::len),
        thumb_pc_literals_data.as_ref().map_or(0, Vec::len),
        copied_halfword_lookups_data.as_ref().map_or(0, Vec::len),
        indexed_halfwords_39a5_data.as_ref().map_or(0, Vec::len),
        script_byte_lookup_3ad_data.as_ref().map_or(0, Vec::len),
        soil_scene_records_data.as_ref().map_or(0, Vec::len),
        soil_indirect_records_data.as_ref().map_or(0, Vec::len),
        soil_indexed_bytes_data.as_ref().map_or(0, Vec::len),
        soil_compact_record_data.as_ref().map_or(0, Vec::len),
        soil_scoped_values_data.as_ref().map_or(0, Vec::len),
        soil_remaining_rectangles_data.as_ref().map_or(0, Vec::len),
        firaga_copied_matrices_data.as_ref().map_or(0, Vec::len),
        firaga_compact_cells_data.as_ref().map_or(0, Vec::len),
        firaga_indexed_obj_bank_data.as_ref().map_or(0, Vec::len),
        firaga_compact_obj_bank_data.as_ref().map_or(0, Vec::len),
        firaga_adjacent_compact_obj_bank_data.as_ref().map_or(0, Vec::len),
        firaga_6c12c8_obj_bank_data.as_ref().map_or(0, Vec::len),
        firaga_transfer_program_data.as_ref().map_or(0, Vec::len),
        firaga_palette_rows_data.as_ref().map_or(0, Vec::len),
        firaga_stack_initialization_data.as_ref().map_or(0, Vec::len),
        firaga_queued_transfer_data.as_ref().map_or(0, Vec::len),
        white_flowers_signed_bytes_data.as_ref().map_or(0, Vec::len),
        white_flowers_isolated_values_data.as_ref().map_or(0, Vec::len),
        tilemap_transfer_directory_data.as_ref().map_or(0, Vec::len),
        indexed_tilemap_controls_data.as_ref().map_or(0, Vec::len),
        tilemap_stream_bank_data.as_ref().map_or(0, Vec::len),
        tilemap_transfer_lz77_data.as_ref().map_or(0, Vec::len),
        tilemap_type3_data.as_ref().map_or(0, Vec::len),
        tilemap_type2_data.as_ref().map_or(0, Vec::len),
        tilemap_direct_data.as_ref().map_or(0, Vec::len),
        compact_cell_bank_data.as_ref().map_or(0, Vec::len),
        background_effect_graphics_data.as_ref().map_or(0, Vec::len),
        localized_obj_animation_banks_data.as_ref().map_or(0, Vec::len),
        background_screen_banks_data.as_ref().map_or(0, Vec::len),
        physical_audio_banks_data.as_ref().map_or(0, Vec::len),
        physical_compact_obj_region_data.as_ref().map_or(0, Vec::len),
        screen_update_table_data.as_ref().map_or(0, Vec::len),
        counted_effect_table_data.as_ref().map_or(0, Vec::len),
        grouped_selection_table_data.as_ref().map_or(0, Vec::len),
        fixed_screen_map_data.as_ref().map_or(0, Vec::len),
        localized_layout_table_data.as_ref().map_or(0, Vec::len),
        direct_rectangle_directory_data.as_ref().map_or(0, Vec::len),
        indexed_ui_tilemaps_data.as_ref().map_or(0, Vec::len),
        map_height_digits_data.as_ref().map_or(0, Vec::len),
        queued_ui_maps_data.as_ref().map_or(0, Vec::len),
        physical_unit_obj_bank_data.as_ref().map_or(0, Vec::len),
        screen_palette_bank_data.as_ref().map_or(0, Vec::len),
        indexed_tile_attributes_data.as_ref().map_or(0, Vec::len),
        screen_curve_bank_data.as_ref().map_or(0, Vec::len),
        full_screen_map_data.as_ref().map_or(0, Vec::len),
        save_crc32_table_data.as_ref().map_or(0, Vec::len),
        screen_effect_motion_data.as_ref().map_or(0, Vec::len),
        localized_inline_ui_data.as_ref().map_or(0, Vec::len),
        direct_rectangle_bank_data.as_ref().map_or(0, Vec::len),
        queued_matrix_sources_data.as_ref().map_or(0, Vec::len),
        menu_selection_banks_data.as_ref().map_or(0, Vec::len),
        flash_and_division_tables_data.as_ref().map_or(0, Vec::len),
        indexed_pair_membership_tables_data.as_ref().map_or(0, Vec::len),
    )?;
    write(&path.join(OBJ_DIMENSIONS_FILE), data.as_bytes())?;
    write(&path.join(BG_DESCRIPTORS_FILE), &bg_data)?;
    write(&path.join(BG_BASE_PALETTES_FILE), &palette_data)?;
    write(&path.join(BG_ALTERNATE_PALETTES_FILE), &alternate_palette_data)?;
    write(&path.join(BG_PACKET_PROGRAMS_FILE), &packet_program_data)?;
    if let Some(bytes) = &main_graphic_data { write(&path.join(BG_MAIN_GRAPHICS_FILE), bytes)?; }
    if let Some(bytes) = &transfer_data { write(&path.join(BG_TRANSFER_PROGRAMS_FILE), bytes)?; }
    if let Some(bytes) = &short_text_data { write(&path.join(SHORT_TEXTS_FILE), bytes)?; }
    if let Some(bytes) = &text_catalog_data { write(&path.join(TEXT_CATALOGS_FILE), bytes)?; }
    if let Some(bytes) = &font_bank_data { write(&path.join(FONT_BANK_FILE), bytes)?; }
    if let Some(bytes) = &name_keyboard_data { write(&path.join(NAME_KEYBOARD_FILE), bytes)?; }
    if let Some(bytes) = &obj_list_data { write(&path.join(OBJ_STATIC_LISTS_FILE), bytes)?; }
    if let Some(bytes) = &obj_animation_data { write(&path.join(OBJ_ANIMATION_BANKS_FILE), bytes)?; }
    if let Some(bytes) = &obj_graphic_data { write(&path.join(OBJ_CUSTOM_GRAPHICS_FILE), bytes)?; }
    if let Some(bytes) = &ui_palette_data { write(&path.join(UI_RAW_PALETTES_FILE), bytes)?; }
    if let Some(bytes) = &ui_graphic_data { write(&path.join(UI_CUSTOM_GRAPHICS_FILE), bytes)?; }
    if let Some(bytes) = &item_data {write(&path.join(ITEM_RECORDS_FILE),bytes)?;}
    if let Some(bytes) = &item_link_data {write(&path.join(ITEM_LINKS_FILE),bytes)?;}
    if let Some(bytes) = &metadata16_data {write(&path.join(METADATA16_FILE),bytes)?;}
    if let Some(bytes) = &metadata52_data {write(&path.join(METADATA52_FILE),bytes)?;}
    if let Some(bytes) = &metadata4_data {write(&path.join(METADATA4_FILE),bytes)?;}
    if let Some(bytes) = &metadata2_data {write(&path.join(METADATA2_FILE),bytes)?;}
    if let Some(bytes) = &default48_data {write(&path.join(DEFAULT48_FILE),bytes)?;}
    if let Some(bytes) = &constructor_alternates_data {write(&path.join(CONSTRUCTOR_ALTERNATES_FILE),bytes)?;}
    if let Some(bytes) = &metadata14_data {write(&path.join(METADATA14_FILE),bytes)?;}
    if let Some(bytes) = &metadata12_data {write(&path.join(METADATA12_FILE),bytes)?;}
    if let Some(bytes) = &global_pair_flags_data {write(&path.join(GLOBAL_PAIR_FLAGS_FILE),bytes)?;}
    if let Some(bytes) = &evaluation_parameters_data {write(&path.join(EVALUATION_PARAMETERS_FILE),bytes)?;}
    if let Some(bytes) = &progression_rewards_data {write(&path.join(PROGRESSION_REWARDS_FILE),bytes)?;}
    if let Some(bytes) = &progression_gates_data {write(&path.join(PROGRESSION_GATES_FILE),bytes)?;}
    if let Some(bytes) = &progression_selection_gates_data {write(&path.join(PROGRESSION_SELECTION_GATES_FILE),bytes)?;}
    if let Some(bytes) = &aggregate_flag_keys_data {write(&path.join(AGGREGATE_FLAG_KEYS_FILE),bytes)?;}
    if let Some(bytes) = &trade_parameters_data {write(&path.join(TRADE_PARAMETERS_FILE),bytes)?;}
    if let Some(bytes) = &item_effect_parameters_data {write(&path.join(ITEM_EFFECT_PARAMETERS_FILE),bytes)?;}
    if let Some(bytes) = &audio_directory_data {write(&path.join(AUDIO_DIRECTORY_FILE),bytes)?;}
    if let Some(bytes) = &audio_tones_data {write(&path.join(AUDIO_TONES_FILE),bytes)?;}
    if let Some(bytes) = &audio_sequences_data {write(&path.join(AUDIO_SEQUENCES_FILE),bytes)?;}
    if let Some(bytes) = &audio_driver_data {write(&path.join(AUDIO_DRIVER_FILE),bytes)?;}
    if let Some(bytes) = &palette_effect_dispatch_data {write(&path.join(PALETTE_EFFECT_DISPATCH_FILE),bytes)?;}
    if let Some(bytes) = &palette_programs_data {write(&path.join(PALETTE_PROGRAMS_FILE),bytes)?;}
    if let Some(bytes) = &blend_programs_data {write(&path.join(BLEND_PROGRAMS_FILE),bytes)?;}
    if let Some(bytes) = &task_descriptors_data {write(&path.join(TASK_DESCRIPTORS_FILE),bytes)?;}
    if let Some(bytes) = &effect_event_directories_data {write(&path.join(EFFECT_EVENT_DIRECTORIES_FILE),bytes)?;}
    if let Some(bytes) = &script_commands_data {write(&path.join(SCRIPT_COMMANDS_FILE),bytes)?;}
    if let Some(bytes) = &script_archive_data {write(&path.join(SCRIPT_ARCHIVE_FILE),bytes)?;}
    if let Some(bytes) = &script_text_data {write(&path.join(SCRIPT_TEXT_FILE),bytes)?;}
    if let Some(bytes) = &script_coordinates_data {write(&path.join(SCRIPT_COORDINATES_FILE),bytes)?;}
    if let Some(bytes) = &ui_choice_lists_data {write(&path.join(UI_CHOICE_LISTS_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_initial_pose_data {write(&path.join(UNIT_OBJ_INITIAL_POSE_FILE),bytes)?;}
    if let Some(bytes) = &color_mode_palettes_data {write(&path.join(COLOR_MODE_PALETTES_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_equipment_data {write(&path.join(UNIT_OBJ_EQUIPMENT_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_normal_battle_data {write(&path.join(UNIT_OBJ_NORMAL_BATTLE_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_alternate_battle_data {write(&path.join(UNIT_OBJ_ALTERNATE_BATTLE_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_script_special_normal_data {write(&path.join(UNIT_OBJ_SCRIPT_SPECIAL_NORMAL_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_script_special_alternate_data {write(&path.join(UNIT_OBJ_SCRIPT_SPECIAL_ALTERNATE_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_script_override_data {write(&path.join(UNIT_OBJ_SCRIPT_OVERRIDE_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_script_registry_special_data {write(&path.join(UNIT_OBJ_SCRIPT_REGISTRY_SPECIAL_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_script_registry_generic_data {write(&path.join(UNIT_OBJ_SCRIPT_REGISTRY_GENERIC_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_property_words_data {write(&path.join(UNIT_OBJ_PROPERTY_WORDS_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_byte_property_words_data {write(&path.join(UNIT_OBJ_BYTE_PROPERTY_WORDS_FILE),bytes)?;}
    if let Some(bytes) = &unit_obj_ffff_reader_fields_data {write(&path.join(UNIT_OBJ_FFFF_READER_FIELDS_FILE),bytes)?;}
    if let Some(bytes) = &slot_job_lookup_data {write(&path.join(SLOT_JOB_LOOKUP_FILE),bytes)?;}
    if let Some(bytes) = &observed_task_parameters_data {write(&path.join(OBSERVED_TASK_PARAMETERS_FILE),bytes)?;}
    if let Some(bytes) = &constructor_obj_animation_data {write(&path.join(CONSTRUCTOR_OBJ_ANIMATION_FILE),bytes)?;}
    if let Some(bytes) = &task_cycle_deltas_data {write(&path.join(TASK_CYCLE_DELTAS_FILE),bytes)?;}
    if let Some(bytes) = &word_task_obj_animations_data {write(&path.join(WORD_TASK_OBJ_ANIMATIONS_FILE),bytes)?;}
    if let Some(bytes) = &world_nodes_data {write(&path.join(WORLD_NODES_FILE),bytes)?;}
    if let Some(bytes) = &world_roads_data {write(&path.join(WORLD_ROADS_FILE),bytes)?;}
    if let Some(bytes) = &encounter_headers_data {write(&path.join(ENCOUNTER_HEADERS_FILE),bytes)?;}
    if let Some(bytes) = &encounter_unit_templates_data {write(&path.join(ENCOUNTER_UNIT_TEMPLATES_FILE),bytes)?;}
    if let Some(bytes)=&encounter_coordinates_data {write(&path.join(ENCOUNTER_COORDINATES_FILE),bytes)?;}
    if let Some(bytes)=&metadata28_data {write(&path.join(METADATA28_FILE),bytes)?;}
    if let Some(bytes)=&records4_data {write(&path.join(RECORDS4_FILE),bytes)?;}
    if let Some(bytes)=&conditional_records8_data {write(&path.join(CONDITIONAL_RECORDS8_FILE),bytes)?;}
    if let Some(bytes)=&mission_records70_data {write(&path.join(MISSION_RECORDS70_FILE),bytes)?;}
    if let Some(bytes)=&selection_byte_tables_data {write(&path.join(SELECTION_BYTE_TABLES_FILE),bytes)?;}
    if let Some(bytes)=&event_records12_data {write(&path.join(EVENT_RECORDS12_FILE),bytes)?;}
    if let Some(bytes)=&parameter_records27_data {write(&path.join(PARAMETER_RECORDS27_FILE),bytes)?;}
    if let Some(bytes)=&world_records38_data {write(&path.join(WORLD_RECORDS38_FILE),bytes)?;}
    if let Some(bytes)=&indexed_graphics_data {write(&path.join(INDEXED_GRAPHICS_FILE),bytes)?;}
    if let Some(bytes)=&ui_raw_transfers_data {write(&path.join(UI_RAW_TRANSFERS_FILE),bytes)?;}
    if let Some(bytes)=&dynamic_raw_fragments_data {write(&path.join(DYNAMIC_RAW_FRAGMENTS_FILE),bytes)?;}
    if let Some(bytes)=&conditional_four_byte_lookup_data {write(&path.join(CONDITIONAL_FOUR_BYTE_LOOKUP_FILE),bytes)?;}
    if let Some(bytes)=&conditional_packed_lookup_data {write(&path.join(CONDITIONAL_PACKED_LOOKUP_FILE),bytes)?;}
    if let Some(bytes)=&conditional_descriptor_banks_data {write(&path.join(CONDITIONAL_DESCRIPTOR_BANKS_FILE),bytes)?;}
    if let Some(bytes)=&conditional_descriptor_bank_zero_data {write(&path.join(CONDITIONAL_DESCRIPTOR_BANK_ZERO_FILE),bytes)?;}
    if let Some(bytes)=&conditional_property_masks_data {write(&path.join(CONDITIONAL_PROPERTY_MASKS_FILE),bytes)?;}
    if let Some(bytes)=&compact_obj_animations_data {write(&path.join(COMPACT_OBJ_ANIMATIONS_FILE),bytes)?;}
    if let Some(bytes)=&secondary_compact_obj_animations_data {write(&path.join(SECONDARY_COMPACT_OBJ_ANIMATIONS_FILE),bytes)?;}
    if let Some(bytes)=&tertiary_compact_obj_animations_data {write(&path.join(TERTIARY_COMPACT_OBJ_ANIMATIONS_FILE),bytes)?;}
    if let Some(bytes)=&quaternary_compact_obj_animations_data {write(&path.join(QUATERNARY_COMPACT_OBJ_ANIMATIONS_FILE),bytes)?;}
    if let Some(bytes)=&quinary_compact_obj_animations_data {write(&path.join(QUINARY_COMPACT_OBJ_ANIMATIONS_FILE),bytes)?;}
    if let Some(bytes)=&senary_compact_obj_animations_data {write(&path.join(SENARY_COMPACT_OBJ_ANIMATIONS_FILE),bytes)?;}
    if let Some(bytes)=&septenary_compact_obj_animations_data {write(&path.join(SEPTENARY_COMPACT_OBJ_ANIMATIONS_FILE),bytes)?;}
    if let Some(bytes)=&octonary_compact_obj_animations_data {write(&path.join(OCTONARY_COMPACT_OBJ_ANIMATIONS_FILE),bytes)?;}
    if let Some(bytes)=&ui_context_templates_data {write(&path.join(UI_CONTEXT_TEMPLATES_FILE),bytes)?;}
    if let Some(bytes)=&compact_obj_catalog_data {write(&path.join(COMPACT_OBJ_CATALOG_FILE),bytes)?;}
    if let Some(bytes)=&layered_obj_animations_data {write(&path.join(LAYERED_OBJ_ANIMATIONS_FILE),bytes)?;}
    if let Some(bytes)=&audio_extended_dispatch_data {write(&path.join(AUDIO_EXTENDED_DISPATCH_FILE),bytes)?;}
    if let Some(bytes)=&conditional_item_parameters_data {write(&path.join(CONDITIONAL_ITEM_PARAMETERS_FILE),bytes)?;}
    if let Some(bytes)=&range_lookup_data {write(&path.join(RANGE_LOOKUP_FILE),bytes)?;}
    if let Some(bytes)=&tilemap_geometry_data {write(&path.join(TILEMAP_GEOMETRY_FILE),bytes)?;}
    if let Some(bytes)=&script39_registry_poses_data {write(&path.join(SCRIPT39_REGISTRY_POSES_FILE),bytes)?;}
    if let Some(bytes)=&script39_special_poses_data {write(&path.join(SCRIPT39_SPECIAL_POSES_FILE),bytes)?;}
    if let Some(bytes)=&direct_indexed_graphics_data {write(&path.join(DIRECT_INDEXED_GRAPHICS_FILE),bytes)?;}
    if let Some(bytes)=&direct_indexed_dictionary_data {write(&path.join(DIRECT_INDEXED_DICTIONARY_FILE),bytes)?;}
    if let Some(bytes)=&context_callback_descriptor_data {write(&path.join(CONTEXT_CALLBACK_DESCRIPTOR_FILE),bytes)?;}
    if let Some(bytes)=&conditional_language_pair_data {write(&path.join(CONDITIONAL_LANGUAGE_PAIR_FILE),bytes)?;}
    if let Some(bytes)=&text_reader_registry_data {write(&path.join(TEXT_READER_REGISTRY_FILE),bytes)?;}
    if let Some(bytes)=&conditional_substitution_words_data {write(&path.join(CONDITIONAL_SUBSTITUTION_WORDS_FILE),bytes)?;}
    if let Some(bytes)=&display_control_tables_data {write(&path.join(DISPLAY_CONTROL_TABLES_FILE),bytes)?;}
    if let Some(bytes)=&compact_primary_alias_data {write(&path.join(COMPACT_PRIMARY_ALIAS_FILE),bytes)?;}
    if let Some(bytes)=&observed_lz_data {write(&path.join(OBSERVED_LZ_FILE),bytes)?;}
    if let Some(bytes)=&constructor_template64_data {write(&path.join(CONSTRUCTOR_TEMPLATE64_FILE),bytes)?;}
    if let Some(bytes)=&observed_tilemap_data {write(&path.join(OBSERVED_TILEMAP_FILE),bytes)?;}
    if let Some(bytes)=&observed_tilemap_descriptor_data {write(&path.join(OBSERVED_TILEMAP_DESCRIPTOR_FILE),bytes)?;}
    if let Some(bytes)=&observed_tilemap_row_data {write(&path.join(OBSERVED_TILEMAP_ROW_FILE),bytes)?;}
    if let Some(bytes)=&dma_register_directories_data {write(&path.join(DMA_REGISTER_DIRECTORIES_FILE),bytes)?;}
    if let Some(bytes)=&iwram_memory_helpers_data {write(&path.join(IWRAM_MEMORY_HELPERS_FILE),bytes)?;}
    if let Some(bytes)=&adjacent_offset_tables_data {write(&path.join(ADJACENT_OFFSET_TABLES_FILE),bytes)?;}
    if let Some(bytes)=&indexed_records16_data {write(&path.join(INDEXED_RECORDS16_FILE),bytes)?;}
    if let Some(bytes)=&indexed_words_3959_data {write(&path.join(INDEXED_WORDS_3959_FILE),bytes)?;}
    if let Some(bytes)=&thumb_switch_tables_data {write(&path.join(THUMB_SWITCH_TABLES_FILE),bytes)?;}
    if let Some(bytes)=&thumb_pc_literals_data {write(&path.join(THUMB_PC_LITERALS_FILE),bytes)?;}
    if let Some(bytes)=&copied_halfword_lookups_data {write(&path.join(COPIED_HALFWORD_LOOKUPS_FILE),bytes)?;}
    if let Some(bytes)=&indexed_halfwords_39a5_data {write(&path.join(INDEXED_HALFWORDS_39A5_FILE),bytes)?;}
    if let Some(bytes)=&script_byte_lookup_3ad_data {write(&path.join(SCRIPT_BYTE_LOOKUP_3AD_FILE),bytes)?;}
    if let Some(bytes)=&soil_scene_records_data {write(&path.join(SOIL_SCENE_RECORDS_FILE),bytes)?;}
    if let Some(bytes)=&soil_indirect_records_data {write(&path.join(SOIL_INDIRECT_RECORDS_FILE),bytes)?;}
    if let Some(bytes)=&soil_indexed_bytes_data {write(&path.join(SOIL_INDEXED_BYTES_FILE),bytes)?;}
    if let Some(bytes)=&soil_compact_record_data {write(&path.join(SOIL_COMPACT_RECORD_FILE),bytes)?;}
    if let Some(bytes)=&soil_scoped_values_data {write(&path.join(SOIL_SCOPED_VALUES_FILE),bytes)?;}
    if let Some(bytes)=&soil_remaining_rectangles_data {write(&path.join(SOIL_REMAINING_RECTANGLES_FILE),bytes)?;}
    if let Some(bytes)=&firaga_copied_matrices_data {write(&path.join(FIRAGA_COPIED_MATRICES_FILE),bytes)?;}
    if let Some(bytes)=&firaga_compact_cells_data {write(&path.join(FIRAGA_COMPACT_CELLS_FILE),bytes)?;}
    if let Some(bytes)=&firaga_indexed_obj_bank_data {write(&path.join(FIRAGA_INDEXED_OBJ_BANK_FILE),bytes)?;}
    if let Some(bytes)=&firaga_compact_obj_bank_data {write(&path.join(FIRAGA_COMPACT_OBJ_BANK_FILE),bytes)?;}
    if let Some(bytes)=&firaga_adjacent_compact_obj_bank_data {write(&path.join(FIRAGA_ADJACENT_COMPACT_OBJ_BANK_FILE),bytes)?;}
    if let Some(bytes)=&firaga_6c12c8_obj_bank_data {write(&path.join(FIRAGA_6C12C8_OBJ_BANK_FILE),bytes)?;}
    if let Some(bytes)=&firaga_transfer_program_data {write(&path.join(FIRAGA_TRANSFER_PROGRAM_FILE),bytes)?;}
    if let Some(bytes)=&firaga_palette_rows_data {write(&path.join(FIRAGA_PALETTE_ROWS_FILE),bytes)?;}
    if let Some(bytes)=&firaga_stack_initialization_data {write(&path.join(FIRAGA_STACK_INITIALIZATION_FILE),bytes)?;}
    if let Some(bytes)=&firaga_queued_transfer_data {write(&path.join(FIRAGA_QUEUED_TRANSFER_FILE),bytes)?;}
    if let Some(bytes)=&white_flowers_signed_bytes_data {write(&path.join(WHITE_FLOWERS_SIGNED_BYTES_FILE),bytes)?;}
    if let Some(bytes)=&white_flowers_isolated_values_data {write(&path.join(WHITE_FLOWERS_ISOLATED_VALUES_FILE),bytes)?;}
    if let Some(bytes) = &tilemap_transfer_directory_data {
        write(&path.join(TILEMAP_TRANSFER_DIRECTORY_FILE), bytes)?;
    }
    if let Some(bytes) = &indexed_tilemap_controls_data {
        write(&path.join(INDEXED_TILEMAP_CONTROLS_FILE), bytes)?;
    }
    if let Some(bytes) = &tilemap_stream_bank_data {
        write(&path.join(TILEMAP_STREAM_BANK_FILE), bytes)?;
    }
    if let Some(bytes) = &tilemap_transfer_lz77_data {
        write(&path.join(TILEMAP_TRANSFER_LZ77_FILE), bytes)?;
    }
    if let Some(bytes) = &tilemap_type3_data {
        write(&path.join(TILEMAP_TYPE3_FILE), bytes)?;
    }
    if let Some(bytes) = &tilemap_type2_data {
        write(&path.join(TILEMAP_TYPE2_FILE), bytes)?;
    }
    if let Some(bytes) = &tilemap_direct_data {
        write(&path.join(TILEMAP_DIRECT_FILE), bytes)?;
    }
    if let Some(bytes) = &compact_cell_bank_data {
        write(&path.join(COMPACT_CELL_BANK_FILE), bytes)?;
    }
    if let Some(bytes) = &background_effect_graphics_data {
        write(&path.join(BACKGROUND_EFFECT_GRAPHICS_FILE), bytes)?;
    }
    if let Some(bytes) = &localized_obj_animation_banks_data {
        write(&path.join(LOCALIZED_OBJ_ANIMATION_BANKS_FILE), bytes)?;
    }
    if let Some(bytes) = &background_screen_banks_data {
        write(&path.join(BACKGROUND_SCREEN_BANKS_FILE), bytes)?;
    }
    if let Some(bytes) = &physical_audio_banks_data {
        write(&path.join(PHYSICAL_AUDIO_BANKS_FILE), bytes)?;
    }
    if let Some(bytes) = &physical_compact_obj_region_data {
        write(&path.join(PHYSICAL_COMPACT_OBJ_REGION_FILE), bytes)?;
    }
    if let Some(bytes) = &screen_update_table_data {
        write(&path.join(SCREEN_UPDATE_TABLES_FILE), bytes)?;
    }
    if let Some(bytes) = &counted_effect_table_data {
        write(&path.join(COUNTED_EFFECT_TABLES_FILE), bytes)?;
    }
    if let Some(bytes) = &grouped_selection_table_data {
        write(&path.join(GROUPED_SELECTION_TABLES_FILE), bytes)?;
    }
    if let Some(bytes) = &fixed_screen_map_data {
        write(&path.join(FIXED_SCREEN_MAPS_FILE), bytes)?;
    }
    if let Some(bytes) = &localized_layout_table_data {
        write(&path.join(LOCALIZED_LAYOUT_TABLES_FILE), bytes)?;
    }
    if let Some(bytes) = &direct_rectangle_directory_data {
        write(&path.join(DIRECT_RECTANGLE_DIRECTORY_FILE), bytes)?;
    }
    if let Some(bytes) = &indexed_ui_tilemaps_data {
        write(&path.join(INDEXED_UI_TILEMAPS_FILE), bytes)?;
    }
    if let Some(bytes) = &map_height_digits_data {
        write(&path.join(MAP_HEIGHT_DIGITS_FILE), bytes)?;
    }
    if let Some(bytes) = &queued_ui_maps_data {
        write(&path.join(QUEUED_UI_MAPS_FILE), bytes)?;
    }
    if let Some(bytes) = &physical_unit_obj_bank_data {
        write(&path.join(PHYSICAL_UNIT_OBJ_BANK_FILE), bytes)?;
    }
    if let Some(bytes) = &screen_palette_bank_data {
        write(&path.join(SCREEN_PALETTE_BANK_FILE), bytes)?;
    }
    if let Some(bytes) = &indexed_tile_attributes_data {
        write(&path.join(INDEXED_TILE_ATTRIBUTES_FILE), bytes)?;
    }
    if let Some(bytes) = &screen_curve_bank_data {
        write(&path.join(SCREEN_CURVE_BANK_FILE), bytes)?;
    }
    if let Some(bytes) = &full_screen_map_data {
        write(&path.join(FULL_SCREEN_MAP_FILE), bytes)?;
    }
    if let Some(bytes) = &save_crc32_table_data {
        write(&path.join(SAVE_CRC32_TABLE_FILE), bytes)?;
    }
    if let Some(bytes) = &screen_effect_motion_data {
        write(&path.join(SCREEN_EFFECT_MOTION_FILE), bytes)?;
    }
    if let Some(bytes) = &localized_inline_ui_data {
        write(&path.join(LOCALIZED_INLINE_UI_FILE), bytes)?;
    }
    if let Some(bytes) = &direct_rectangle_bank_data {
        write(&path.join(DIRECT_RECTANGLE_BANK_FILE), bytes)?;
    }
    if let Some(bytes) = &queued_matrix_sources_data {
        write(&path.join(QUEUED_MATRIX_SOURCES_FILE), bytes)?;
    }
    if let Some(bytes) = &menu_selection_banks_data {
        write(&path.join(MENU_SELECTION_BANKS_FILE), bytes)?;
    }
    if let Some(bytes) = &flash_and_division_tables_data {
        write(&path.join(FLASH_AND_DIVISION_TABLES_FILE), bytes)?;
    }
    if let Some(bytes) = &indexed_pair_membership_tables_data {
        write(&path.join(INDEXED_PAIR_MEMBERSHIP_TABLES_FILE), bytes)?;
    }
    if let Some(bytes) = &map_raster_palettes_data {write(&path.join(MAP_RASTER_PALETTES_FILE),bytes)?;}
    if let Some(bytes) = &auxiliary_commands_data {write(&path.join(AUXILIARY_COMMANDS_FILE),bytes)?;}
    if let Some(bytes) = &auxiliary_archive_data {write(&path.join(AUXILIARY_ARCHIVE_FILE),bytes)?;}
    write(&path.join(MANIFEST_FILE), manifest.as_bytes())?;
    if validate_written_files { verify(path, source)?; }
    Ok(())
}

pub fn cmd(args: &[String]) -> Result<(), String> {
    let operation = args.first().map(String::as_str);
    match (operation, args) {
        (Some("audit-ownership"), [_, manifest, plan]) => {
            return bank_ownership::run(Path::new(manifest), Path::new(plan));
        }
        (Some("plan-tilemap-bank"), [_, rom]) => {
            return tilemap_bank_plan::run(Path::new(rom));
        }
        _ => {}
    }
    if !matches!(
        (operation, args.len()),
        (Some("extract" | "verify"), 3) | (Some("prepare"), 2 | 3)
    ) {
        return Err("usage: recomp rom-data <extract|verify> <rom> <dataset-directory> | prepare <rom> [resources-root] | plan-tilemap-bank <rom> | audit-ownership <manifest.toml> <plan.json>".into());
    }
    let rom = fs::read(&args[1]).map_err(|e| format!("Cannot read ROM: {e}"))?;
    let mut source = if operation == Some("verify") {
        let dataset = read_dataset(Path::new(&args[2]))?;
        let source = Extraction::from_rom_for_manifest(&rom, &dataset.manifest)?;
        source.validate_files(dataset.files())?;
        source
    } else {
        Extraction::from_rom(&rom)?
    };
    if operation == Some("prepare") {
        let root = args
            .get(2)
            .map(PathBuf::from)
            .map(Ok)
            .unwrap_or_else(preparation::storage_root)?;
        let prepared = preparation::prepare(
            &root,
            &mut source,
            &mut preparation::console_progress(false),
        )?;
        println!("ROM_DATA action={} profile={} source={} schema={} decoded={} runtime=offline directory={}",
            prepared.action, source.manifest.profile, source.manifest.source_rom_sha256,
            source.manifest.schema, source.manifest.coverage.join(","), prepared.directory.display());
        return Ok(());
    }
    let path = Path::new(&args[2]);
    let action = if args[0] == "extract" {
        extract(path, &mut source)?
    } else {
        "verified"
    };
    println!("ROM_DATA action={action} profile={} source={} schema={} decoded={} files={} runtime=offline",
        source.manifest.profile, source.manifest.source_rom_sha256, source.manifest.schema,
        source.manifest.coverage.join(","), source.manifest.resources.len() + 1);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Synthetic structure, deliberately not a copy of a game's dimension table.
    pub(super) fn fixture() -> Extraction {
        use gba_core::rom_data::*;
        let dimensions = ObjDimensions {
            entries: std::array::from_fn(|i| ObjSize {
                width: 8 << (i % 4),
                height: 8 << ((i + 1) % 4),
            }),
        };
        let absent = bg_descriptors::TransferLink {
            control_source: 0,
            data_source: 0,
            destination: 0,
        };
        let mut background = Descriptors {
            entries: vec![
                bg_descriptors::Descriptor {
                    graphics_source: 0x4000,
                    paired_planes_source: 0x4100,
                    halfword_planes_source: 0x4200,
                    palette_source: 0x4300,
                    auxiliary_patches_source: 0x4400,
                    transfer: absent.clone(),
                    extra_transfers: std::array::from_fn(|_| absent.clone()),
                    variant_source: 0,
                    selectors: [1, 2],
                    alternate_palette_key: 3,
                    trailing_byte: 0,
                };
                bg_descriptors::BASE_RECORDS
            ],
        };
        for (id, entry) in background.entries.iter_mut().enumerate() {
            entry.alternate_palette_key = if id < bg_alternate_palettes::BASE_KEYS {id as u8} else {255};
        }
        let bg_hash = gba_core::ffta_rom::digest(&background.source_bytes().unwrap());
        let decoded_palettes = Palettes {
            entries: vec![
                bg_palettes::Palette {
                    banks: vec![[0x8123; 16]; 4],
                    encoded_source: [
                        vec![0, 128, 0, 0],
                        (0..64).flat_map(|_| 0x8123u16.to_le_bytes()).collect()
                    ]
                    .concat(),
                };
                bg_descriptors::BASE_RECORDS
            ],
        };
        let palette_sources: Vec<_> = (0..bg_descriptors::BASE_RECORDS)
            .map(|id| bg_palettes::PaletteSource {
                range: SourceRange {
                    offset: 0x4400,
                    length: 132,
                    sha256: "synthetic-palette-source".into(),
                    role: format!("base-palette/{id}"),
                },
                encoding: bg_palettes::Encoding::Raw,
            })
            .collect();
        let palette_ranges = palette_sources
            .iter()
            .map(|source| source.range.clone())
            .collect();
        let alternate_tables = std::array::from_fn(|group| SourceRange {
            offset: 0x6000 + group as u32 * 0x2000, length: 314,
            sha256: format!("synthetic-alternate-links-{group}"),
            role: format!("alternate-palette-links/{group}"),
        });
        let alternate_sources: Vec<_> = (0..314).map(|index| SourceRange {
            offset: alternate_tables[index / 157].offset + 316 + (index % 157) as u32 * 8,
            length: 6, sha256: "synthetic-alternate-source".into(),
            role: format!("alternate-palette/{}/{}", index / 157, index % 157),
        }).collect();
        let alternate_ranges = alternate_tables.iter().chain(&alternate_sources).cloned().collect();
        let alternate_palettes = bg_alternate_palettes::Catalog {
            tables: alternate_tables,
            sources: alternate_sources,
            decoded: AlternatePalettes {
                descriptor_keys: background.entries.iter().map(|e| e.alternate_palette_key).collect(),
                relative_sources: std::array::from_fn(|_| (0..157).map(|i| (316+i*8) as u16).collect()),
                catalogs: std::array::from_fn(|group| vec![bg_alternate_palettes::Palette::decode(&[0,0,1,0,if group==0 {1}else{2},253]).unwrap().0;157]),
            },
        };
        let packet_family = |role, relative, body: &[u8]| {
            let source = [vec![1, 255, 255, 255], body.to_vec()].concat();
            bg_packet_data::Family {
                descriptor_programs: vec![0; bg_descriptors::BASE_RECORDS],
                programs: vec![bg_packet_data::Program::decode(&source, role, relative).unwrap().0],
            }
        };
        let mut paired_body = vec![16, 0, 0, 128, 0, 0, 1, 0, 0, 0];
        paired_body.resize(16, 0);
        paired_body.extend_from_slice(&[7, 0]);
        let halfword_body = [0, 0, 2, 0, 0x23, 0x81, 0, 0];
        let packet_decoded = bg_packet_data::Programs {
            paired: packet_family(bg_packet_data::Role::Paired, 0x4100, &paired_body),
            halfwords: packet_family(bg_packet_data::Role::Halfwords, 0x4200, &halfword_body),
            auxiliary: packet_family(bg_packet_data::Role::Auxiliary, 0x4400, &halfword_body),
        };
        let packet_sources: Vec<_> = bg_packet_data::Role::ALL.into_iter().map(|role| {
            let program = &packet_decoded.family(role).programs[0];
            SourceRange {
                offset: 0x100 + program.relative_source,
                length: program.encoded_source.len() as u32,
                sha256: gba_core::ffta_rom::digest(&program.encoded_source),
                role: format!("bg-packet-program/{}/0", role.name()),
            }
        }).collect();
        let packet_ranges = packet_sources.clone();
        let packet_programs = bg_packet_data::Catalog { decoded: packet_decoded, sources: packet_sources };
        Extraction {
            manifest: Manifest {
                schema: SCHEMA,
                extractor_revision: EXTRACTOR_REV,
                decoder_revision: DECODER_REV,
                source_rom_sha256: "synthetic-source".into(),
                source_rom_size: 0x100000,
                profile: "synthetic".into(),
                coverage: vec![
                    OBJ_DIMENSIONS_ID.into(),
                    BG_DESCRIPTORS_ID.into(),
                    BG_BASE_PALETTES_ID.into(),
                    BG_ALTERNATE_PALETTES_ID.into(),
                    BG_PACKET_PROGRAMS_ID.into(),
                ],
                resources: vec![
                    Resource {
                        id: OBJ_DIMENSIONS_ID.into(),
                        path: OBJ_DIMENSIONS_FILE.into(),
                        format: "obj-dimensions-v1".into(),
                        sha256: String::new(),
                        dependencies: vec![],
                        sources: vec![SourceRange {
                            offset: 0,
                            length: 48,
                            sha256: gba_core::ffta_rom::digest(&dimensions.source_bytes()),
                            role: "synthetic".into(),
                        }],
                    },
                    Resource {
                        id: BG_DESCRIPTORS_ID.into(),
                        path: BG_DESCRIPTORS_FILE.into(),
                        format: gba_core::rom_data::BG_DESCRIPTORS_FORMAT.into(),
                        sha256: String::new(),
                        dependencies: vec![],
                        sources: vec![SourceRange {
                            offset: 0x100,
                            length: (bg_descriptors::BASE_RECORDS * bg_descriptors::RECORD_BYTES)
                                as u32,
                            sha256: bg_hash,
                            role: "synthetic-bg".into(),
                        }],
                    },
                    Resource {
                        id: BG_BASE_PALETTES_ID.into(),
                        path: BG_BASE_PALETTES_FILE.into(),
                        format: BG_BASE_PALETTES_FORMAT.into(),
                        sha256: String::new(),
                        dependencies: vec![BG_DESCRIPTORS_ID.into()],
                        sources: palette_ranges,
                    },
                    Resource {
                        id: BG_ALTERNATE_PALETTES_ID.into(), path: BG_ALTERNATE_PALETTES_FILE.into(),
                        format: BG_ALTERNATE_PALETTES_FORMAT.into(), sha256: String::new(),
                        dependencies: vec![BG_DESCRIPTORS_ID.into()], sources: alternate_ranges,
                    },
                    Resource {
                        id: BG_PACKET_PROGRAMS_ID.into(), path: BG_PACKET_PROGRAMS_FILE.into(),
                        format: BG_PACKET_PROGRAMS_FORMAT.into(), sha256: String::new(),
                        dependencies: vec![BG_DESCRIPTORS_ID.into()], sources: packet_ranges,
                    },
                ],
            },
            dimensions,
            background: Some(background),
            palettes: Some(bg_palettes::Catalog {
                decoded: decoded_palettes,
                sources: palette_sources,
            }),
            alternate_palettes: Some(alternate_palettes),
            packet_programs: Some(packet_programs),
            main_graphics: None,
            transfers: None,
            short_texts: None,
            text_catalogs: None,
            name_keyboard: None,
            obj_lists: None,
            obj_animations: None,
            obj_graphics: None,
            ui_palettes: None,
            ui_graphics: None,
            items: None,
            item_links: None,
            metadata16: None,
            metadata52: None,
            metadata4: None,
            metadata2: None,
            default48: None,
            constructor_alternates: None,
            metadata14: None,
            metadata12: None,
            global_pair_flags: None,
            evaluation_parameters: None,
            progression_rewards: None,
            progression_gates: None,
            progression_selection_gates: None,
            aggregate_flag_keys: None,
            trade_parameters: None,
            item_effect_parameters: None,
            audio_directory: None,
            audio_tones: None,
            audio_sequences: None,
            audio_driver: None,
            palette_effect_dispatch: None,
            palette_programs: None,
            blend_programs: None,
            task_descriptors: None,
            effect_event_directories: None,
            script_commands: None,
            script_archive: None,
            script_text: None,
            script_coordinates: None,
            ui_choice_lists: None,
            unit_obj_initial_pose: None,
            color_mode_palettes: None,
            unit_obj_equipment: None,
            unit_obj_normal_battle: None,
            unit_obj_alternate_battle: None,
            unit_obj_script_special_normal: None,
            unit_obj_script_special_alternate: None,
            unit_obj_script_override: None,
            unit_obj_script_registry_special: None,
            unit_obj_script_registry_generic: None,
            unit_obj_property_words: None,
            unit_obj_byte_property_words: None,
            unit_obj_ffff_reader_fields: None,
            slot_job_lookup: None,
            observed_task_parameters: None,
            constructor_obj_animation: None,
            task_cycle_deltas: None,
            word_task_obj_animations: None,
            world_nodes: None,
            world_roads: None,
            encounter_headers: None,
            encounter_unit_templates: None,
            encounter_coordinates: None,
            metadata28: None,
            records4: None,
            conditional_records8: None,
            mission_records70: None,
            selection_byte_tables: None,
            event_records12: None,
            parameter_records27: None,
            world_records38: None,
            indexed_graphics: None,
            ui_raw_transfers: None,
            dynamic_raw_fragments: None,
            conditional_four_byte_lookup: None,
            conditional_packed_lookup: None,
            conditional_descriptor_banks: None,
            conditional_descriptor_bank_zero: None,
            conditional_property_masks: None,
            compact_obj_animations: None,
            secondary_compact_obj_animations: None,
            tertiary_compact_obj_animations: None,
            quaternary_compact_obj_animations: None,
            quinary_compact_obj_animations: None,
            senary_compact_obj_animations: None,
            septenary_compact_obj_animations: None,
            octonary_compact_obj_animations: None,
            ui_context_templates: None,
            compact_obj_catalog: None,
            layered_obj_animations: None,
            audio_extended_dispatch: None,
            conditional_item_parameters: None,
            range_lookup: None,
            tilemap_geometry: None,
            script39_registry_poses: None,
            script39_special_poses: None,
            direct_indexed_graphics: None,
            direct_indexed_dictionary: None,
            context_callback_descriptor: None,
            conditional_language_pair: None,
            text_reader_registry: None,
            conditional_substitution_words: None,
            display_control_tables: None,
            compact_primary_alias: None,
            observed_lz: None,
            constructor_template64: None,
            observed_tilemap: None,
            observed_tilemap_descriptor: None,
            observed_tilemap_row: None,
            dma_register_directories: None,
            iwram_memory_helpers: None,
            adjacent_offset_tables: None,
            indexed_records16: None,
            indexed_words_3959: None,
            thumb_switch_tables: None,
            thumb_pc_literals: None,
            copied_halfword_lookups: None,
            indexed_halfwords_39a5: None,
            script_byte_lookup_3ad: None,
            soil_scene_records: None,
            soil_indirect_records: None,
            soil_indexed_bytes: None,
            soil_compact_record: None,
            soil_scoped_values: None,
            soil_remaining_rectangles: None,
            firaga_copied_matrices: None,
            firaga_compact_cells: None,
            firaga_indexed_obj_bank: None,
            firaga_compact_obj_bank: None,
            firaga_adjacent_compact_obj_bank: None,
            firaga_6c12c8_obj_bank: None,
            firaga_transfer_program: None,
            firaga_palette_rows: None,
            firaga_stack_initialization: None,
            firaga_queued_transfer: None,
            white_flowers_signed_bytes: None,
            white_flowers_isolated_values: None,
            tilemap_transfer_directory: None,
            indexed_tilemap_controls: None,
            tilemap_stream_bank: None,
            tilemap_transfer_lz77: None,
            tilemap_type3: None,
            tilemap_type2: None,
            tilemap_direct: None,
            compact_cell_bank: None,
            background_effect_graphics: None,
            localized_obj_animation_banks: None,
            background_screen_banks: None,
            physical_audio_banks: None,
            physical_compact_obj_region: None,
            screen_update_tables: None,
            counted_effect_tables: None,
            grouped_selection_tables: None,
            fixed_screen_maps: None,
            localized_layout_tables: None,
            direct_rectangle_directory: None,
            indexed_ui_tilemaps: None,
            map_height_digits: None,
            queued_ui_maps: None,
            physical_unit_obj_bank: None,
            screen_palette_bank: None,
            indexed_tile_attributes: None,
            screen_curve_bank: None,
            full_screen_map: None,
            save_crc32_table: None,
            screen_effect_motion: None,
            localized_inline_ui: None,
            direct_rectangle_bank: None,
            queued_matrix_sources: None,
            menu_selection_banks: None,
            flash_and_division_tables: None,
            indexed_pair_membership_tables: None,
            map_raster_palettes: None,
            auxiliary_scripts: None,
            font_bank: None,
        }
    }

    #[test]
    fn deterministic_publication_reuse_and_relocation() {
        let temp = tempfile::tempdir().unwrap();
        let a = temp.path().join("first folder/data");
        let b = temp.path().join("second");
        let mut source = fixture();
        assert_eq!(extract(&a, &mut source).unwrap(), "created");
        let before = fs::read(a.join(MANIFEST_FILE)).unwrap();
        assert_eq!(extract(&a, &mut source).unwrap(), "reused");
        assert_eq!(before, fs::read(a.join(MANIFEST_FILE)).unwrap());
        assert_eq!(extract(&b, &mut source).unwrap(), "created");
        for name in [
            MANIFEST_FILE,
            OBJ_DIMENSIONS_FILE,
            BG_DESCRIPTORS_FILE,
            BG_BASE_PALETTES_FILE,
            BG_ALTERNATE_PALETTES_FILE,
            BG_PACKET_PROGRAMS_FILE,
        ] {
            assert_eq!(
                fs::read(a.join(name)).unwrap(),
                fs::read(b.join(name)).unwrap()
            );
        }
        let moved = temp.path().join("moved folder");
        fs::rename(&a, &moved).unwrap();
        assert_eq!(verify(&moved, &source).unwrap(), source.dimensions);
        assert!(!String::from_utf8(before)
            .unwrap()
            .contains(&temp.path().display().to_string()));
    }

    #[test]
    fn corruption_missing_files_and_edits_fail_without_overwriting() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("data");
        let mut source = fixture();
        extract(&path, &mut source).unwrap();
        let original = fs::read(path.join(OBJ_DIMENSIONS_FILE)).unwrap();
        fs::write(path.join(OBJ_DIMENSIONS_FILE), b"broken").unwrap();
        assert!(verify(&path, &source).is_err());
        assert!(extract(&path, &mut source).is_err());
        assert_eq!(fs::read(path.join(OBJ_DIMENSIONS_FILE)).unwrap(), b"broken");
        fs::write(path.join(OBJ_DIMENSIONS_FILE), &original).unwrap();
        let mut changed = source.dimensions.clone();
        changed.entries[0].width = 64;
        let bytes = toml::to_string_pretty(&changed).unwrap();
        let mut manifest = source.manifest.clone();
        manifest.resources[0].sha256 = gba_core::ffta_rom::digest(bytes.as_bytes());
        fs::write(path.join(OBJ_DIMENSIONS_FILE), &bytes).unwrap();
        fs::write(
            path.join(MANIFEST_FILE),
            toml::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
        assert!(verify(&path, &source).is_err());
        fs::remove_file(path.join(OBJ_DIMENSIONS_FILE)).unwrap();
        assert!(verify(&path, &source).is_err());
        fs::write(
            path.join(OBJ_DIMENSIONS_FILE),
            [0; MAX_FILE_BYTES as usize + 1],
        )
        .unwrap();
        assert!(verify(&path, &source).is_err());
    }

    #[test]
    fn strict_parser_and_fixed_paths() {
        let source = fixture();
        let bytes = toml::to_string_pretty(&source.dimensions).unwrap();
        let wrong = format!("unknown = 1\n{bytes}");
        assert!(parse::<ObjDimensions>(wrong.as_bytes(), "test").is_err());
        let wrong = bytes.replacen("width = 8", "width = 65536", 1);
        assert!(parse::<ObjDimensions>(wrong.as_bytes(), "test").is_err());
        assert!(parse::<ObjDimensions>(&[255], "test").is_err());
        let fewer = ObjDimensions {
            entries: source.dimensions.entries,
        };
        let text = toml::to_string_pretty(&fewer).unwrap();
        let cut = text.rfind("[[entries]]").unwrap();
        assert!(parse::<ObjDimensions>(text[..cut].as_bytes(), "test").is_err());
        assert!(cmd(&[]).is_err());
        assert!(cmd(&["unknown".into(), "rom".into(), "out".into()]).is_err());
    }

    #[test]
    fn background_json_is_direct_strict_and_deterministic() {
        let source = fixture();
        let background = source.background.as_ref().unwrap();
        let bytes = encode_background(background).unwrap();
        assert_eq!(bytes, encode_background(background).unwrap());
        assert_eq!(&parse_background(&bytes).unwrap(), background);
        assert!(bytes.starts_with(b"{\n  \"entries\": ["));
        assert!(bytes.len() as u64 <= MAX_BG_DESCRIPTORS_FILE_BYTES);
        assert!(parse_background(&[255]).is_err());
        assert!(parse_background(&bytes[..bytes.len() - 1]).is_err());
        let mut trailing = bytes.clone();
        trailing.extend_from_slice(b" true");
        assert!(parse_background(&trailing).is_err());
        assert!(parse_background(br#"{"entries":[],"entries":[]}"#).is_err());
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        for invalid in 0..6 {
            let mut changed = value.clone();
            match invalid {
                0 => changed["entries"][0]["unknown"] = serde_json::json!(0),
                1 => changed["entries"][0]["graphics_source"] = serde_json::json!(4294967296u64),
                2 => changed["entries"][0]["selectors"][0] = serde_json::json!(256),
                3 => {
                    changed["entries"][0]
                        .as_object_mut()
                        .unwrap()
                        .remove("selectors");
                }
                4 => {
                    changed["entries"][0]["extra_transfers"]
                        .as_array_mut()
                        .unwrap()
                        .pop();
                }
                5 => changed["entries"] = serde_json::json!([]),
                _ => unreachable!(),
            }
            assert!(parse_background(&serde_json::to_vec(&changed).unwrap()).is_err());
        }
    }

    #[test]
    fn background_is_required_and_rehashed_edits_are_not_base_data() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("data");
        let mut source = fixture();
        extract(&path, &mut source).unwrap();
        let original = fs::read(path.join(BG_DESCRIPTORS_FILE)).unwrap();
        assert!(original.len() > MAX_FILE_BYTES as usize);
        let mut edited = source.background.clone().unwrap();
        edited.entries[0].selectors[0] ^= 1;
        let bytes = encode_background(&edited).unwrap();
        let mut manifest = source.manifest.clone();
        manifest.resources[1].sha256 = gba_core::ffta_rom::digest(&bytes);
        fs::write(path.join(BG_DESCRIPTORS_FILE), &bytes).unwrap();
        fs::write(
            path.join(MANIFEST_FILE),
            toml::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
        assert!(verify(&path, &source).unwrap_err().contains("reproduce"));
        assert!(extract(&path, &mut source).is_err());
        assert_eq!(
            fs::read(path.join(BG_DESCRIPTORS_FILE)).unwrap(),
            bytes.as_slice()
        );
        fs::write(path.join(BG_DESCRIPTORS_FILE), original).unwrap();
        for change in 0..4 {
            let mut bad = source.manifest.clone();
            match change {
                0 => {
                    bad.resources.remove(1);
                }
                1 => bad.resources.push(bad.resources[1].clone()),
                2 => bad.resources[1].path = "../outside".into(),
                _ => bad.resources[1].sources[0].offset += 1,
            }
            fs::write(
                path.join(MANIFEST_FILE),
                toml::to_string_pretty(&bad).unwrap(),
            )
            .unwrap();
            assert!(verify(&path, &source).is_err());
        }
        fs::write(
            path.join(MANIFEST_FILE),
            toml::to_string_pretty(&source.manifest).unwrap(),
        )
        .unwrap();
        fs::remove_file(path.join(BG_DESCRIPTORS_FILE)).unwrap();
        assert!(verify(&path, &source).is_err());
    }

    #[test]
    fn palette_json_preserves_words_and_rejects_malformed_or_forged_data() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("data");
        let mut source = fixture();
        extract(&path, &mut source).unwrap();
        let bytes = fs::read(path.join(BG_BASE_PALETTES_FILE)).unwrap();
        let palettes = parse_palettes(&bytes).unwrap();
        assert_eq!(encode_palettes(&palettes).unwrap(), bytes);
        assert_eq!(palettes.entries[0].banks[0][0], 0x8123);
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        for invalid in 0..6 {
            let mut changed = value.clone();
            match invalid {
                0 => changed["entries"][0]["unknown"] = serde_json::json!(0),
                1 => changed["entries"][0]["banks"][0][0] = serde_json::json!(65536),
                2 => {
                    changed["entries"][0]["banks"][0]
                        .as_array_mut()
                        .unwrap()
                        .pop();
                }
                3 => changed["entries"][0]["banks"] = serde_json::json!([]),
                4 => changed["entries"] = serde_json::json!([]),
                5 => changed["entries"][0]["banks"][0][0] = serde_json::json!(1),
                _ => unreachable!(),
            }
            assert!(parse_palettes(&serde_json::to_vec(&changed).unwrap()).is_err());
        }
        assert!(parse_palettes(&bytes[..bytes.len() - 1]).is_err());
        // Equal decoded words with different source bytes would change guest
        // branches/reads, so even a coherent re-encoding is not valid base data.
        let mut recoded = palettes.clone();
        let words = recoded.entries[0].source_bytes().unwrap();
        let mut encoded = (((words.len() as u32) << 8) | 0x10).to_le_bytes().to_vec();
        for group in words.chunks(8) {
            encoded.push(0);
            encoded.extend_from_slice(group);
        }
        recoded.entries[0].encoded_source = encoded;
        let recoded = encode_palettes(&recoded).unwrap();
        let mut manifest = source.manifest.clone();
        manifest.resources[2].sha256 = gba_core::ffta_rom::digest(&recoded);
        fs::write(path.join(BG_BASE_PALETTES_FILE), recoded).unwrap();
        fs::write(
            path.join(MANIFEST_FILE),
            toml::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
        assert!(verify(&path, &source).unwrap_err().contains("reproduce"));
        let mut edited = palettes;
        edited.entries[0].banks[0][0] ^= 0x8000;
        let word = edited.entries[0].banks[0][0].to_le_bytes();
        edited.entries[0].encoded_source[4..6].copy_from_slice(&word);
        let edited = encode_palettes(&edited).unwrap();
        let mut manifest = source.manifest.clone();
        manifest.resources[2].sha256 = gba_core::ffta_rom::digest(&edited);
        fs::write(path.join(BG_BASE_PALETTES_FILE), edited).unwrap();
        fs::write(
            path.join(MANIFEST_FILE),
            toml::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
        assert!(verify(&path, &source).unwrap_err().contains("reproduce"));
        fs::write(path.join(BG_BASE_PALETTES_FILE), bytes).unwrap();
        for invalid in 0..4 {
            let mut manifest = source.manifest.clone();
            match invalid {
                0 => {
                    manifest.resources.remove(2);
                }
                1 => manifest.resources[2].path = "../outside".into(),
                2 => manifest.resources[2].dependencies.clear(),
                3 => manifest.resources[2].sources[0].offset += 4,
                _ => unreachable!(),
            }
            fs::write(
                path.join(MANIFEST_FILE),
                toml::to_string_pretty(&manifest).unwrap(),
            )
            .unwrap();
            assert!(verify(&path, &source).is_err());
        }
        fs::remove_file(path.join(BG_BASE_PALETTES_FILE)).unwrap();
        assert!(verify(&path, &source).is_err());
    }

    #[test]
    fn per_family_input_bounds_and_complete_set_limit() {
        fn padded(mut bytes: Vec<u8>, length: usize) -> Vec<u8> {
            bytes.resize(length, b' ');
            bytes
        }
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("data");
        let mut source = fixture();
        extract(&path, &mut source).unwrap();
        let names = [
            MANIFEST_FILE,
            OBJ_DIMENSIONS_FILE,
            BG_DESCRIPTORS_FILE,
            BG_BASE_PALETTES_FILE,
            BG_ALTERNATE_PALETTES_FILE,
            BG_PACKET_PROGRAMS_FILE,
        ];
        let original: Vec<_> = names
            .iter()
            .map(|name| fs::read(path.join(name)).unwrap())
            .collect();
        let bg = padded(original[2].clone(), MAX_BG_DESCRIPTORS_FILE_BYTES as usize);
        let palettes = padded(
            original[3].clone(),
            MAX_BG_BASE_PALETTES_FILE_BYTES as usize,
        );
        let mut manifest = source.manifest.clone();
        manifest.resources[1].sha256 = gba_core::ffta_rom::digest(&bg);
        fs::write(path.join(BG_DESCRIPTORS_FILE), &bg).unwrap();
        fs::write(
            path.join(MANIFEST_FILE),
            toml::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
        verify(&path, &source).unwrap();
        manifest.resources[2].sha256 = gba_core::ffta_rom::digest(&palettes);
        fs::write(path.join(BG_BASE_PALETTES_FILE), &palettes).unwrap();
        fs::write(
            path.join(MANIFEST_FILE),
            toml::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();
        verify(&path, &source).unwrap();
        let alternates = padded(original[4].clone(), MAX_BG_ALTERNATE_PALETTES_FILE_BYTES as usize);
        manifest.resources[3].sha256 = gba_core::ffta_rom::digest(&alternates);
        fs::write(path.join(BG_ALTERNATE_PALETTES_FILE), &alternates).unwrap();
        fs::write(path.join(MANIFEST_FILE), toml::to_string_pretty(&manifest).unwrap()).unwrap();
        let packets = padded(original[5].clone(), MAX_BG_PACKET_PROGRAMS_FILE_BYTES as usize);
        manifest.resources[4].sha256 = gba_core::ffta_rom::digest(&packets);
        fs::write(path.join(BG_PACKET_PROGRAMS_FILE), &packets).unwrap();
        fs::write(path.join(MANIFEST_FILE), toml::to_string_pretty(&manifest).unwrap()).unwrap();
        // The older six-file fixture now fits inside the complete-set limit.
        verify(&path, &source).unwrap();
        // Exercise the actual aggregate boundary without allocating that much
        // JSON. Each individual file still fits its own input guard.
        check_dataset_budget(0, 0, 0, 0, 0, 0, 0, 0, 0, MAX_TEXT_CATALOGS_FILE_BYTES as usize, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, MAX_DATASET_BYTES - MAX_TEXT_CATALOGS_FILE_BYTES as usize, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0).unwrap();
        assert!(check_dataset_budget(0, 1, 0, 0, 0, 0, 0, 0, 0, MAX_TEXT_CATALOGS_FILE_BYTES as usize, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, MAX_DATASET_BYTES - MAX_TEXT_CATALOGS_FILE_BYTES as usize, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
            .unwrap_err()
            .contains("total size"));
        for (name, limit) in [
            (MANIFEST_FILE, MAX_MANIFEST_FILE_BYTES),
            (OBJ_DIMENSIONS_FILE, MAX_FILE_BYTES),
            (BG_DESCRIPTORS_FILE, MAX_BG_DESCRIPTORS_FILE_BYTES),
            (BG_BASE_PALETTES_FILE, MAX_BG_BASE_PALETTES_FILE_BYTES),
            (BG_ALTERNATE_PALETTES_FILE, MAX_BG_ALTERNATE_PALETTES_FILE_BYTES),
            (BG_PACKET_PROGRAMS_FILE, MAX_BG_PACKET_PROGRAMS_FILE_BYTES),
        ] {
            for (name, bytes) in names.iter().zip(&original) {
                fs::write(path.join(name), bytes).unwrap();
            }
            fs::File::options()
                .write(true)
                .open(path.join(name))
                .unwrap()
                .set_len(limit + 1)
                .unwrap();
            assert!(verify(&path, &source)
                .unwrap_err()
                .contains(&format!("at most {limit}")));
        }
    }

    #[test]
    fn alternate_json_is_strict_and_rehashed_edits_are_not_base_data() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("data");
        let mut source = fixture();
        extract(&path, &mut source).unwrap();
        let original = fs::read(path.join(BG_ALTERNATE_PALETTES_FILE)).unwrap();
        let parsed = parse_alternate_palettes(&original).unwrap();
        assert_eq!(encode_alternate_palettes(&parsed).unwrap(), original);
        let value: serde_json::Value = serde_json::from_slice(&original).unwrap();
        for invalid in 0..8 {
            let mut changed = value.clone();
            match invalid {
                0 => changed["unknown"] = serde_json::json!(0),
                1 => changed["catalogs"][0][0]["banks"][0][0] = serde_json::json!(65536),
                2 => { changed["catalogs"][0][0]["banks"][0].as_array_mut().unwrap().pop(); },
                3 => changed["catalogs"][0][0]["encoded_source"] = serde_json::json!([0,0,1,0,0x80]),
                4 => changed["descriptor_keys"][0] = serde_json::json!(157),
                5 => changed["relative_sources"][0][0] = serde_json::json!(0),
                6 => changed["catalogs"] = serde_json::json!([]),
                _ => changed["descriptor_keys"][0] = serde_json::json!(255),
            }
            assert!(parse_alternate_palettes(&serde_json::to_vec(&changed).unwrap()).is_err());
        }
        assert!(parse_alternate_palettes(&original[..original.len()-1]).is_err());
        // A new canonical source representation with equal banks is still an
        // edit to original guest reads and cannot enter as authenticated base.
        let mut recoded = parsed;
        recoded.catalogs[0][0].encoded_source.insert(4, 3);
        let recoded = encode_alternate_palettes(&recoded).unwrap();
        let mut manifest = source.manifest.clone();
        manifest.resources[3].sha256 = gba_core::ffta_rom::digest(&recoded);
        fs::write(path.join(BG_ALTERNATE_PALETTES_FILE), recoded).unwrap();
        fs::write(path.join(MANIFEST_FILE), toml::to_string_pretty(&manifest).unwrap()).unwrap();
        assert!(verify(&path, &source).unwrap_err().contains("reproduce"));
        fs::write(path.join(BG_ALTERNATE_PALETTES_FILE), original).unwrap();
        for invalid in 0..4 {
            let mut manifest = source.manifest.clone();
            match invalid {
                0 => manifest.resources[3].path = "../outside".into(),
                1 => manifest.resources[3].dependencies.clear(),
                2 => manifest.resources[3].sources[0].offset += 2,
                _ => { manifest.resources.pop(); },
            }
            fs::write(path.join(MANIFEST_FILE), toml::to_string_pretty(&manifest).unwrap()).unwrap();
            assert!(verify(&path, &source).is_err());
        }
    }

    #[test]
    fn competing_publishers_leave_one_verified_dataset() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("data");
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(4));
        let handles: Vec<_> = (0..4)
            .map(|_| {
                let path = path.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    extract(&path, &mut fixture()).unwrap()
                })
            })
            .collect();
        let outcomes: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        assert_eq!(outcomes.iter().filter(|&&v| v == "created").count(), 1);
        verify(&path, &fixture()).unwrap();
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    }

    #[test]
    #[ignore = "requires the user's exact USA and EUR ROMs; no game data is bundled"]
    fn regional_cli_extraction_verification_and_identity() {
        let temp = tempfile::tempdir().unwrap();
        let mut decoded = Vec::new();
        let mut manifests = Vec::new();
        for (env, profile) in [
            ("FFTA_TEST_ROM_USA", "usa"),
            ("FFTA_TEST_ROM_EUR", "europe"),
        ] {
            let rom_path = std::env::var(env).unwrap();
            let output = temp.path().join(profile);
            let output_arg = output.to_str().unwrap().to_owned();
            cmd(&["extract".into(), rom_path.clone(), output_arg.clone()]).unwrap();
            let manifest = fs::read(output.join(MANIFEST_FILE)).unwrap();
            cmd(&["extract".into(), rom_path.clone(), output_arg.clone()]).unwrap();
            assert_eq!(manifest, fs::read(output.join(MANIFEST_FILE)).unwrap());
            cmd(&["verify".into(), rom_path.clone(), output_arg]).unwrap();
            let source = Extraction::from_rom(&fs::read(&rom_path).unwrap()).unwrap();
            assert_eq!(verify(&output, &source).unwrap(), source.dimensions);
            decoded.push(fs::read(output.join(OBJ_DIMENSIONS_FILE)).unwrap());
            manifests.push(manifest);
        }
        assert_eq!(decoded[0], decoded[1]);
        assert_ne!(manifests[0], manifests[1]);
        let usa = fs::read(std::env::var("FFTA_TEST_ROM_USA").unwrap()).unwrap();
        assert!(verify(
            &temp.path().join("europe"),
            &Extraction::from_rom(&usa).unwrap()
        )
        .is_err());
    }

    #[test]
    #[ignore = "requires the user's exact USA and EUR ROMs; no game data is bundled"]
    fn runtime_files_bind_transactionally_and_survive_slots_undo_and_backup_reboot() {
        use gba_core::Bus;
        use std::sync::Arc;
        for env in ["FFTA_TEST_ROM_USA", "FFTA_TEST_ROM_EUR"] {
            let temp = tempfile::tempdir().unwrap();
            let rom = fs::read(std::env::var(env).unwrap()).unwrap();
            let mut source = Extraction::from_rom(&rom).unwrap();
            let path = temp.path().join("decoded");
            extract(&path, &mut source).unwrap();
            let mut machine = super::super::make_machine(rom, None);
            let boot = machine.save_state().unwrap();
            attach_from_directory(&mut machine, &path).unwrap();
            let resources = machine.bus.rom_resources().unwrap().clone();
            assert_eq!(
                resources.file_sha256(),
                gba_core::ffta_rom::digest(&fs::read(path.join(OBJ_DIMENSIONS_FILE)).unwrap())
            );
            assert_eq!(boot, machine.save_state().unwrap());
            let offset = source.manifest.resources[0].sources[0].offset;
            let expected = machine.bus.read32(0x08000000 + offset);
            let save = temp.path().join("saves/test.sav");
            fs::create_dir_all(save.parent().unwrap()).unwrap();
            let mut slots = super::super::save_state::Slots::new(&save, &machine.bus.rom);
            let preview = vec![[0; 4]; 240 * 160];
            slots.save(&machine, 1, &preview, false).unwrap();
            machine.cpu.regs[4] = 37;
            let before = machine.save_state().unwrap();
            slots.load(&mut machine, 1).unwrap();
            assert_eq!(machine.cpu.regs[4], 0);
            assert!(Arc::ptr_eq(
                machine.bus.rom_resources().unwrap(),
                &resources
            ));
            slots.undo(&mut machine).unwrap();
            assert_eq!(machine.save_state().unwrap(), before);
            assert!(Arc::ptr_eq(
                machine.bus.rom_resources().unwrap(),
                &resources
            ));
            // A new activation must reject absent files; a running session
            // retains its already verified immutable in-memory resources.
            fs::remove_file(path.join(OBJ_DIMENSIONS_FILE)).unwrap();
            assert!(attach_from_directory(&mut machine, &path).is_err());
            assert!(Arc::ptr_eq(
                machine.bus.rom_resources().unwrap(),
                &resources
            ));
            let mut fresh = super::super::make_machine(machine.bus.rom.clone(), None);
            assert!(attach_from_directory(&mut fresh, &path).is_err());
            assert!(fresh.bus.rom_resources().is_none());
            assert_eq!(machine.bus.read32(0x08000000 + offset), expected);
            let count = resources.stats();
            machine.load_state(&boot).unwrap();
            assert!(Arc::ptr_eq(
                machine.bus.rom_resources().unwrap(),
                &resources
            ));
            assert_eq!(resources.stats(), count);
            let length = machine.bus.save_data().unwrap().len();
            let backups = super::super::save_backups::Backups::new(&save);
            fs::write(&save, vec![7; length]).unwrap();
            backups.capture_startup().unwrap();
            let generation = backups.choices(length)[0].generation.unwrap();
            machine.cpu.regs[4] = 99;
            backups.restore(generation, &mut machine, &boot).unwrap();
            assert_eq!(machine.cpu.regs[4], 0);
            assert!(Arc::ptr_eq(
                machine.bus.rom_resources().unwrap(),
                &resources
            ));
            assert_eq!(machine.bus.save_data().unwrap(), vec![7; length]);
            assert_eq!(machine.bus.read32(0x08000000 + offset), expected);
            assert!(resources.stats().bus_reads > 0);
        }
    }

    #[cfg(unix)]
    #[test]
    fn symbolic_resources_are_rejected() {
        let temp = tempfile::tempdir().unwrap();
        let real = temp.path().join("real");
        let alias = temp.path().join("alias");
        let mut source = fixture();
        extract(&real, &mut source).unwrap();
        std::os::unix::fs::symlink(&real, &alias).unwrap();
        assert!(verify(&alias, &source).is_err());
        fs::rename(real.join(OBJ_DIMENSIONS_FILE), temp.path().join("outside")).unwrap();
        std::os::unix::fs::symlink(temp.path().join("outside"), real.join(OBJ_DIMENSIONS_FILE))
            .unwrap();
        assert!(verify(&real, &source).is_err());
        fs::remove_file(real.join(OBJ_DIMENSIONS_FILE)).unwrap();
        fs::rename(temp.path().join("outside"), real.join(OBJ_DIMENSIONS_FILE)).unwrap();
        fs::rename(
            real.join(BG_DESCRIPTORS_FILE),
            temp.path().join("outside-bg"),
        )
        .unwrap();
        std::os::unix::fs::symlink(
            temp.path().join("outside-bg"),
            real.join(BG_DESCRIPTORS_FILE),
        )
        .unwrap();
        assert!(verify(&real, &source).is_err());
    }
}
