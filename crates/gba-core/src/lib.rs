//! GBA machine model.
//!
//! The interpreter executes the `armv4t::Instr` model directly. It serves
//! three roles in the project (see docs/architecture.md):
//! 1. the executable specification of ARM7TDMI semantics,
//! 2. the differential-testing oracle for the recompiler,
//! 3. the runtime fallback tier for RAM-resident/self-modifying code.
//!
//! Correctness over speed: this is the reference implementation. The
//! recompiler's output is what has to be fast.

pub mod apu;
pub mod asset_pack;
pub mod backup;
pub mod bus;
pub mod capi;
pub mod cpu;
pub mod engine;
pub mod exec;
pub mod ffta_battle_mouse;
pub mod ffta_dialogue;
pub mod ffta_log;
mod ffta_lost_items;
pub use ffta_lost_items::{verify_legacy_save_import, verify_stock_save_import};
pub mod ffta_mouse;
pub mod ffta_movement;
pub mod ffta_rom;
pub mod ffta_shop_mouse;
pub mod ffta_sprites;
pub mod ffta_stage;
pub mod ffta_units;
pub mod gax;
pub mod hd;
pub mod hle;
pub mod hostclock;
pub mod interaction_grid;
pub mod machine;
pub mod mem;
pub mod mp2k;
pub mod ppu;
pub mod ppu_profile;
pub mod rdrv;
pub mod rom_data;
mod rom_lines;
pub mod rtc;
pub mod save_state;
pub mod state_diagnostics;
pub mod debug_memory;
pub mod shadow;

pub use bus::Bus;
pub use cpu::{Cpu, Mode};
pub use machine::{instr_cost as machine_instr_cost, is_self_loop, Machine, StepEvent};
pub use mem::MemMap;
mod ffta_party;
