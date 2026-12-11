//! Private diagnostic: runs EUR save states in the interpreter and observes the original
//! unit-stat getter and turn functions (DREF-10). Compares every getter result with a direct
//! RAM read through `rom_data::unit_stats::STAT_FIELDS`, and logs the AI ability evaluator's
//! arguments, results and effect cases. Never writes a ROM, save or state.
//!
//! Usage: ffta_unit_probe ROM FRAMES STATE... [--keys FRAME:HEX,...] [--shots FRAME,...]
//! `--shots` writes the frame buffer as PPM into `FFTA_PROBE_PREVIEW_DIR` (keep it in scratch).
//! `--save-end PATH` writes the machine state after the last frame (raw core state, which
//! this probe loads back; keep it in scratch, it is private game data).
//! `--save-ram PATH` writes EWRAM then IWRAM after the last frame (scratch only).
//! `--track-raw` prints every changed byte of the live unit slots (`RAW f=.. addr off:old->new`)
//! with the ability being resolved, for state kept outside the named fields.
//! `--ram-poke ADDR:BYTE,...` (hex) writes RAM bytes after loading, for scratch experiments.
//! `--rng-seed HEX` overwrites the RNG word at `0x030034B0` after loading, to vary AI choices.
//! `--auto-wait` replaces `--keys` with a closed loop: every 12 frames it presses Down
//! until the battle command cursor (`MENU_CURSOR`) is on Wait (2), then A. Every clan
//! turn ends in Wait, so enemies act on their own.
//! `--cond-write` applies a conditional halfword slide at each frame start (cheat replay).
//! `--keys` holds KEYINPUT (active-low, 0x3ff = released) from the given relative frame on.
//! `--job-race` compares each live unit's `race` with the race of its `active_job` and
//! `base_job` rows in the job catalog (`metadata52`).
//! `--equipment-names SELECTOR` prints each live unit's job name and the names of its five
//! equipped items, reading item text ids (item record offset 0) through text selector N.
//! `--abilities` prints, once, every ability with its name, its four effect-id bytes
//! (`+0x0C`, 1 is filler) and the jobs whose ability list includes it as an action
//! ability, through the EUR race ability tables (`RACE_TABLES`).
//! `--summary` prints one line per state: battle unit count, then side, level and job of
//! each live unit.
//! `ROM --text SELECTOR:FROM-TO` prints entries of an EUR text catalog and exits.
//! `--dump-unit START-END` prints those slot bytes (hex offsets, end exclusive) of each live unit.
//! `--set-reg PC:REG:VALUE,...` overwrites a register whenever Thumb execution reaches PC
//! (for example a setter's argument), printing the old value; use only on scratch runs.
//! `--pc-hist N` prints the N most executed Thumb PCs over the run (to locate a stalled loop).
//! `--dump-ram START-END` prints the guest bytes in that address range (hex, end exclusive)
//! after loading (`RAM`) and again after the last frame (`RAMEND`).
//! `--call FUNC:R0[:R1[:R2[:R3]]],...` calls original Thumb functions from a copy of the loaded state
//! (System mode, IRQs masked) and prints r0 at return; the run then continues unchanged.
//! `--track-fields` prints, after every frame, each stat that changed in a live unit
//! (`gba_core::ffta_units::battle_view`), to compare reference names with ordinary play;
//! `--track-ticks` adds each turn copy's CT before and after every CT tick.
// The watch options are used only with `--features rom-data-read-audit`;
// without it they are refused, so their settings stay unread.
#![cfg_attr(not(feature = "rom-data-read-audit"), allow(unused_variables, unused_assignments))]
use gba_core::rom_data::unit_stats::{self, Access, STAT_COUNT, STAT_FIELDS, STAT_NAMES};
use gba_core::{ffta_rom, Machine};
use std::collections::{BTreeMap, BTreeSet};

const GETTER: u32 = 0x0800_0000 + unit_stats::GETTER;
/// EUR copies of the reference CT tick, turn manager and turn driver (USA + 0x3718; the
/// first 24 bytes of each equal USA).
const CT_TICK: u32 = 0x080a_1694;
const TURN_MANAGER: u32 = 0x080a_1774;
const TURN_DRIVER: u32 = 0x080a_18f8;
const SLOT_STRIDE: u32 = 0x108;
/// EUR race ability tables: one pointer per race to 8-byte entries, ability id at `+4`
/// (the reference's USA table at `0851BA84`, found in EUR by its content).
const RACE_TABLES: usize = 0x006d_f4d4;
/// Battle command-menu cursor (0 Move, 1 Action, 2 Wait, 3 Status), found by diffing RAM
/// after each cursor position.
const MENU_CURSOR: u32 = 0x0202_dde1;
/// EUR speed getter called by the turn functions (`unit` in r0).
const SPEED_GETTER: u32 = 0x0813_1ff0;
/// Turn struct `020159EC`: word 0 counts the units, then one 0x108-byte copy per unit.
const TURN_COPIES: u32 = 0x0201_59f0;
/// EUR copy of the reference AI ability evaluator `(user, target, ability, flag)` and its
/// 92-case effect dispatch (`mov pc, r0` with index `*(u16 *)ability - 1`).
const EVALUATOR: u32 = 0x080c_6b58;
const EFFECT_DISPATCH: u32 = 0x080c_6eb4;
const EFFECT_TABLE: u32 = 0x080c_6ebc;
/// EUR copy of the reference AI-priority predicate (`sub_0812F1DC`, masked match).
const PRIORITY_PREDICATE: u32 = 0x0813_2e64;
/// EUR ability table (`metadata28`) and the reference's AI priority byte offset.
const ABILITY_TABLE: usize = 0x0071_0e04;
/// In the EUR candidate-list function that ends at `080C6B54`: the start and the end of
/// its loop that stores priority 100 (`080C6A88`). `[sp+0x24]` holds the group array.
const CANDIDATES_BEFORE: u32 = 0x080c_6a6e;
const CANDIDATES_AFTER: u32 = 0x080c_6b3a;
const CANDIDATE_GROUP: u32 = 0x328;
const CANDIDATE_GROUP_COUNT: u32 = 0x2908;
const CANDIDATE_COUNT: u32 = 0x324;
const AI_PRIORITY: usize = 0x1a;

fn peek(m: &Machine, addr: u32, len: u32) -> Option<u32> {
    let (mem, mask): (&[u8], u32) = match addr >> 24 {
        0x02 => (&m.bus.ewram, 0x3ffff),
        0x03 => (&m.bus.iwram, 0x7fff),
        _ => return None,
    };
    let at = (addr & mask) as usize;
    let bytes = mem.get(at..at + len as usize)?;
    Some(bytes.iter().rev().fold(0, |v, &b| v << 8 | u32::from(b)))
}

fn field(m: &Machine, unit: u32, stat: usize) -> Option<u32> {
    let (offset, access) = STAT_FIELDS[stat];
    let at = unit + u32::from(offset);
    Some(match access {
        Access::U8 => peek(m, at, 1)?,
        Access::S8 => peek(m, at, 1)? as u8 as i8 as i32 as u32,
        Access::U16 => peek(m, at, 2)?,
        Access::S16 => peek(m, at, 2)? as u16 as i16 as i32 as u32,
        Access::U32 => peek(m, at, 4)?,
        Access::Address => at,
    })
}

/// Desktop slot envelope (`FFTA-SL1/2/3`): magic, u64 core length, preview SHA-256, a
/// 240x160 RGBA preview, then the core state (which carries its own checksum). The preview
/// is written beside the scratch directory given by `FFTA_PROBE_PREVIEW_DIR` as PPM.
/// English text `id` of text selector `selector` (0 abilities, 1 jobs and items).
fn rom_text(rom: &[u8], selector: usize, id: u32) -> String {
    use gba_core::rom_data::text_catalogs::{POINTER_COUNTS, POINTER_ROOTS};
    if selector >= POINTER_COUNTS.len() || id as usize >= POINTER_COUNTS[selector] {
        return format!("<{id}>");
    }
    let slot = (POINTER_ROOTS[selector][0] + 4 * id) as usize;
    let Some(word) = rom.get(slot..slot + 4) else { return format!("<{id}>") };
    let at = (u32::from_le_bytes(word.try_into().unwrap_or([0; 4])) & 0x01ff_ffff) as usize;
    rom.get(at..)
        .and_then(|b| gba_core::rom_data::text_short::Text::decode(b, at as u32).ok())
        .map_or(format!("<{id}>"), |(t, _)| t.readable().replace("{40}{73}", " "))
}

fn unwrap_slot<'a>(bytes: &'a [u8], path: &str) -> Result<&'a [u8], String> {
    const PREVIEW: usize = 240 * 160 * 4;
    const PREFIX: usize = 48 + PREVIEW;
    if !bytes.starts_with(b"FFTA-SL") {
        return Ok(bytes);
    }
    let len = u64::from_le_bytes(bytes.get(8..16).ok_or("short slot")?.try_into().unwrap()) as usize;
    let core = bytes.get(PREFIX..PREFIX + len).ok_or("truncated slot")?;
    if let Ok(dir) = std::env::var("FFTA_PROBE_PREVIEW_DIR") {
        let name = path.replace('/', "_");
        let mut ppm = b"P6 240 160 255\n".to_vec();
        for px in bytes[48..PREFIX].chunks_exact(4) {
            ppm.extend_from_slice(&px[..3]);
        }
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.ppm")), ppm);
    }
    Ok(core)
}

fn poke16(m: &mut Machine, addr: u32, value: u16) {
    let (mem, mask): (&mut [u8], u32) = match addr >> 24 {
        0x02 => (&mut m.bus.ewram, 0x3ffff),
        0x03 => (&mut m.bus.iwram, 0x7fff),
        _ => return,
    };
    let at = (addr & mask) as usize;
    mem[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

/// Re-run the evaluator call that is about to start, from a saved copy of the machine,
/// with one edit; return its result. The caller restores the saved state afterwards.
fn evaluate_variant(m: &mut Machine, saved: &[u8], edit: impl Fn(&mut Machine)) -> Option<u32> {
    m.load_state(saved).ok()?;
    let (ret, sp) = (m.cpu.regs[14] & !1, m.cpu.regs[13]);
    edit(m);
    for _ in 0..2_000_000 {
        m.step();
        if m.cpu.regs[15] == ret && m.cpu.regs[13] == sp && m.cpu.thumb() {
            return Some(m.cpu.regs[0]);
        }
    }
    None
}

/// Call the original unit-stat getter directly: from a saved machine, in System mode with
/// IRQs masked, run `GETTER(unit, stat)` until it returns to a sentinel address.
fn call_getter(m: &mut Machine, saved: &[u8], unit: u32, stat: u32) -> Option<u32> {
    call_thumb(m, saved, GETTER, [unit, stat, 0, 0])
}

/// Call any original Thumb function `(r0, r1)` the same way as [`call_getter`].
fn call_thumb(m: &mut Machine, saved: &[u8], function: u32, args: [u32; 4]) -> Option<u32> {
    const SENTINEL: u32 = 0x0800_0000;
    m.load_state(saved).ok()?;
    m.cpu.set_cpsr((m.cpu.cpsr & !0x1f) | 0x1f | 0x80 | 0x20);
    m.cpu.regs[..4].copy_from_slice(&args);
    m.cpu.regs[14] = SENTINEL | 1;
    m.cpu.regs[15] = function;
    for _ in 0..100_000 {
        m.step();
        if m.cpu.regs[15] == SENTINEL {
            return Some(m.cpu.regs[0]);
        }
    }
    None
}

/// Like [`evaluate_variant`], with an optional byte of the in-memory ROM copy changed for the
/// run (the file is never touched; restored before returning) and an optional forced result
/// for every priority-predicate call. Returns the result and the predicate arguments seen.
fn evaluate_priority_variant(
    m: &mut Machine,
    saved: &[u8],
    rom_edit: Option<(usize, u8)>,
    force: Option<u32>,
) -> Option<(u32, Vec<u32>)> {
    m.load_state(saved).ok()?;
    let old = rom_edit.and_then(|(at, _)| m.bus.rom.get(at).copied());
    if let Some((at, value)) = rom_edit {
        *m.bus.rom.get_mut(at)? = value;
    }
    let (ret, sp) = (m.cpu.regs[14] & !1, m.cpu.regs[13]);
    let (mut out, mut args, mut pending) = (None, Vec::new(), Vec::<(u32, u32)>::new());
    for _ in 0..2_000_000 {
        let pc = m.cpu.regs[15];
        if let Some(i) = pending.iter().rposition(|p| p.0 == pc && p.1 == m.cpu.regs[13]) {
            pending.remove(i);
            if let Some(v) = force {
                m.cpu.regs[0] = v;
            }
        }
        if pc == PRIORITY_PREDICATE {
            args.push(m.cpu.regs[0]);
            pending.push((m.cpu.regs[14] & !1, m.cpu.regs[13]));
        }
        m.step();
        if m.cpu.regs[15] == ret && m.cpu.regs[13] == sp && m.cpu.thumb() {
            out = Some((m.cpu.regs[0], args));
            break;
        }
    }
    if let (Some((at, _)), Some(old)) = (rom_edit, old) {
        m.bus.rom[at] = old;
    }
    out
}

struct Pending {
    ret: u32,
    sp: u32,
    unit: u32,
    stat: usize,
}

#[derive(Default)]
struct Report {
    calls: u64,
    agree: u64,
    disagree: Vec<String>,
    out_of_range: u64,
    stats: BTreeMap<usize, u64>,
    units: BTreeMap<u32, u64>,
    battle: BTreeMap<(&'static str, u32), u64>,
    /// `--count-calls`: (entry, caller lr) -> (calls, first frame, last frame, distinct (r0, r1))
    entry_calls: BTreeMap<(u32, u32), (u64, u64, u64, BTreeSet<(u32, u32)>)>,
    pc_hist: BTreeMap<u32, u64>,
    /// (user, target, ability word 0, flag) -> (calls, nonzero results, last result)
    evaluations: BTreeMap<(u32, u32, u32, u32), (u64, u64, u32)>,
    ability_pointers: BTreeSet<u32>,
    /// (user, charge_time at evaluator entry)
    user_ct: BTreeSet<(u32, i32)>,
    effect_cases: BTreeMap<usize, u64>,
    /// (priority argument, inside an evaluator call, result) -> count
    priority_calls: BTreeMap<(u32, bool, u32), u64>,
    /// (user, ability id, action byte 0x10) at evaluator entry
    action_priority: BTreeMap<(u32, u32, u32), u64>,
    /// (callee, r0, r1, result) for `--trace-calls` inside evaluator calls
    traced_calls: BTreeMap<(u32, u32, u32, u32), u64>,
    /// (callee, caller, r0..r3, u16 at r1+0x10 on entry, result, first 12
    /// bytes at r0 after return)
    /// for `--trace-always`
    /// (pc, register, value) -> count for `--reg-at`
    registers: BTreeMap<(u32, usize, u32), u64>,
    /// `--dump-candidates` lines
    candidates: Vec<String>,
    /// (instruction, lr after it, address, width, write, value) -> (count, first frame)
    /// for `--watch-reads` and `--watch-writes`
    watched_reads: BTreeMap<(u32, u32, u32, u8, bool, u32), (u64, u64)>,
    always_calls: BTreeMap<(u32, u32, [u32; 4], u32, String, u32, [u32; 3]), u64>,
    /// (case, r6, *(u16 *)r6, r6 - current ability argument); `usize::MAX` in `effect_cases`
    /// counts jumps whose target differs from the table entry for that index.
    effect_sources: BTreeSet<(usize, u32, u32, i64)>,
}

struct Evaluation {
    ret: u32,
    sp: u32,
    key: (u32, u32, u32, u32),
    ability: u32,
    /// Result of the replayed unedited variant, checked against the real call.
    expected: Option<u32>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let rom = std::fs::read(args.get(1).ok_or("ROM")?)?;
    // `--allow-usa` admits the USA ROM for RAM-only dumps (`--dump-unit`, `--summary`); ROM
    // tables named here are EUR offsets, so their lookups are not valid on USA.
    let usa_ok = args.iter().any(|a| a == "--allow-usa") && ffta_rom::digest(&rom) == ffta_rom::SHA256;
    if ffta_rom::digest(&rom) != ffta_rom::EUROPE_SHA256 && !usa_ok {
        return Err("EUR ROM required".into());
    }
    // `ROM --text SELECTOR:FROM-TO` prints those entries of a text catalog (EUR, English) and exits.
    if args.get(2).map(String::as_str) == Some("--text") {
        let spec = args.get(3).ok_or("--text SELECTOR:FROM-TO")?;
        let (sel, range) = spec.split_once(':').ok_or("--text SELECTOR:FROM-TO")?;
        let (from, to) = range.split_once('-').ok_or("--text SELECTOR:FROM-TO")?;
        let sel: usize = sel.parse()?;
        for id in from.parse::<u32>()?..=to.parse::<u32>()? {
            println!("TEXT {sel}:{id} {}", rom_text(&rom, sel, id));
        }
        return Ok(());
    }
    // `ROM --disasm ADDR:COUNT` prints COUNT Thumb instructions from ROM address ADDR and exits.
    if args.get(2).map(String::as_str) == Some("--disasm") {
        let spec = args.get(3).ok_or("--disasm ADDR:COUNT")?;
        let (addr, count) = spec.split_once(':').ok_or("--disasm ADDR:COUNT")?;
        let mut pc = u32::from_str_radix(addr.trim_start_matches("0x"), 16)? & !1;
        for _ in 0..count.parse::<usize>()? {
            let off = (pc - 0x0800_0000) as usize;
            let half = u16::from_le_bytes([rom[off], rom[off + 1]]);
            println!("{pc:08x}: {half:04x}  {}", armv4t::decode_thumb(half, pc).disasm());
            pc += 2;
        }
        return Ok(());
    }
    let frames: u64 = args.get(2).ok_or("FRAMES")?.parse()?;
    let mut keys: Vec<(u64, u16)> = vec![(0, 0x3ff)];
    let mut states = Vec::new();
    let mut shots: Vec<u64> = Vec::new();
    let mut experiments = 0usize;
    let mut traced: Vec<u32> = Vec::new();
    let mut traced_always: Vec<u32> = Vec::new();
    let mut pokes: Vec<(usize, u8)> = Vec::new();
    let mut watch_ai_bytes = false;
    let mut dump_candidates = false;
    let mut call_all_stats = false;
    let mut track_fields = false;
    let mut job_race = false;
    let mut track_ticks = false;
    let mut equipment_names: Option<usize> = None;
    let mut dump_unit: Option<(u32, u32)> = None;
    let mut dump_ram: Vec<(u32, u32)> = Vec::new();
    let mut summary = false;
    let mut list_abilities = false;
    let mut save_end: Option<String> = None;
    let mut save_ram: Option<String> = None;
    let mut auto_wait = false;
    let mut rng_seed: Option<u32> = None;
    let mut count_calls: BTreeSet<u32> = BTreeSet::new();
    let mut pc_hist_top = 0usize;
    let mut track_raw = false;
    let mut ram_pokes: Vec<(u32, u8)> = Vec::new();
    let mut cond_writes: Vec<(u32, u16, u32, u16, u32, u32)> = Vec::new();
    let mut calls: Vec<(u32, [u32; 4])> = Vec::new();
    let mut raw_tracked: std::collections::HashMap<u32, Vec<u8>> = std::collections::HashMap::new();
    let mut raw_lines = 0usize;
    let mut reg_at: Vec<(u32, usize)> = Vec::new();
    let mut set_reg: Vec<(u32, usize, u32)> = Vec::new();
    // (start, end exclusive, writes instead of reads, optional value)
    let mut watch_reads: Option<(u32, u32, bool, Option<u32>)> = None;
    let mut it = args[3..].iter();
    while let Some(a) = it.next() {
        if a == "--call-getter" {
            call_all_stats = true;
        } else if a == "--call" {
            // `--call FUNC:R0[:R1[:R2[:R3]]],...` (hex): after loading and pokes, call each
            // original Thumb function from a copy of the state and print r0 at return.
            for item in it.next().ok_or("--call FUNC:R0[:R1[:R2[:R3]]],...")?.split(',') {
                let mut f = item.split(':').map(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16));
                let func = f.next().ok_or("--call FUNC:R0")??;
                let mut args = [f.next().ok_or("--call FUNC:R0")??, 0, 0, 0];
                for slot in &mut args[1..] {
                    *slot = f.next().transpose()?.unwrap_or(0);
                }
                if f.next().is_some() {
                    return Err("--call takes at most four arguments".into());
                }
                calls.push((func & !1, args));
            }
        } else if a == "--cond-write" {
            // `--cond-write CADDR:CVAL:ADDR:VALUE:COUNT:STRIDE,...` (hex): at each frame start,
            // when the EWRAM halfword at CADDR equals CVAL, store VALUE into COUNT halfwords
            // from ADDR at STRIDE (a CodeBreaker conditional slide, applied per frame).
            for item in it.next().ok_or("--cond-write CADDR:CVAL:ADDR:VALUE:COUNT:STRIDE,...")?.split(',') {
                let v: Vec<u32> = item.split(':').map(|x| u32::from_str_radix(x, 16)).collect::<Result<_, _>>()?;
                let [ca, cv, at, value, count, stride] = v[..] else {
                    return Err("--cond-write CADDR:CVAL:ADDR:VALUE:COUNT:STRIDE".into());
                };
                if [ca, at].iter().any(|a| a >> 24 != 0x02) {
                    return Err("--cond-write addresses must be in EWRAM".into());
                }
                cond_writes.push((ca, cv as u16, at, value as u16, count, stride));
            }
        } else if a == "--ram-poke" {
            for item in it.next().ok_or("--ram-poke ADDR:BYTE,...")?.split(',') {
                let (at, v) = item.split_once(':').ok_or("--ram-poke ADDR:BYTE")?;
                ram_pokes.push((u32::from_str_radix(at, 16)?, u8::from_str_radix(v, 16)?));
            }
        } else if a == "--allow-usa" {
        } else if a == "--track-raw" {
            track_raw = true;
        } else if a == "--pc-hist" {
            // `--pc-hist N`: print the N most executed Thumb PCs (to locate a stalled loop).
            pc_hist_top = it.next().ok_or("--pc-hist N")?.parse()?;
        } else if a == "--count-calls" {
            // `--count-calls ADDR,...`: count Thumb entries to these addresses per caller.
            for s in it.next().ok_or("--count-calls ADDR,...")?.split(',') {
                count_calls.insert(u32::from_str_radix(s.trim_start_matches("0x"), 16)? & !1);
            }
        } else if a == "--rng-seed" {
            rng_seed = Some(u32::from_str_radix(it.next().ok_or("--rng-seed HEX")?, 16)?);
        } else if a == "--auto-wait" {
            auto_wait = true;
        } else if a == "--save-ram" {
            save_ram = Some(it.next().ok_or("--save-ram PATH")?.clone());
        } else if a == "--save-end" {
            save_end = Some(it.next().ok_or("--save-end PATH")?.clone());
        } else if a == "--abilities" {
            list_abilities = true;
        } else if a == "--summary" {
            summary = true;
        } else if a == "--dump-ram" {
            let spec = it.next().ok_or("--dump-ram START-END")?;
            let (lo, hi) = spec.split_once('-').ok_or("--dump-ram START-END")?;
            dump_ram.push((u32::from_str_radix(lo, 16)?, u32::from_str_radix(hi, 16)?));
        } else if a == "--dump-unit" {
            let spec = it.next().ok_or("--dump-unit START-END")?;
            let (lo, hi) = spec.split_once('-').ok_or("--dump-unit START-END")?;
            let (lo, hi) = (u32::from_str_radix(lo.trim_start_matches("0x"), 16)?, u32::from_str_radix(hi.trim_start_matches("0x"), 16)?);
            if lo >= hi || hi > SLOT_STRIDE {
                return Err("--dump-unit range must lie inside the 0x108-byte slot".into());
            }
            dump_unit = Some((lo, hi));
        } else if a == "--equipment-names" {
            equipment_names = Some(it.next().ok_or("--equipment-names SELECTOR")?.parse()?);
        } else if a == "--track-ticks" {
            track_ticks = true;
        } else if a == "--job-race" {
            job_race = true;
        } else if a == "--track-fields" {
            track_fields = true;
        } else if a == "--set-reg" {
            for item in it.next().ok_or("--set-reg PC:REG:VALUE,... (hex PC and value, decimal register)")?.split(',') {
                let mut parts = item.split(':');
                let (Some(pc), Some(reg), Some(v), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
                    return Err("--set-reg PC:REG:VALUE".into());
                };
                let reg: usize = reg.trim_start_matches('r').parse()?;
                if reg > 12 {
                    return Err("--set-reg register must be 0..12".into());
                }
                set_reg.push((u32::from_str_radix(pc.trim_start_matches("0x"), 16)?, reg,
                    u32::from_str_radix(v.trim_start_matches("0x"), 16)?));
            }
        } else if a == "--reg-at" {
            for item in it.next().ok_or("--reg-at PC:REG,... (hex PC, decimal register)")?.split(',') {
                let (pc, reg) = item.split_once(':').ok_or("--reg-at PC:REG")?;
                let reg: usize = reg.trim_start_matches('r').parse()?;
                if reg > 15 {
                    return Err("--reg-at register must be 0..15".into());
                }
                reg_at.push((u32::from_str_radix(pc.trim_start_matches("0x"), 16)?, reg));
            }
        } else if a == "--dump-candidates" {
            dump_candidates = true;
        } else if a == "--watch-reads" || a == "--watch-writes" {
            if !cfg!(feature = "rom-data-read-audit") {
                return Err("--watch-reads/--watch-writes need --features rom-data-read-audit".into());
            }
            if watch_reads.is_some() {
                return Err("only one --watch-reads or --watch-writes range per run".into());
            }
            let spec = it.next().ok_or("--watch-reads|--watch-writes START-END[:VALUE] (hex, end exclusive)")?;
            let (range, value) = match spec.split_once(':') {
                Some((r, v)) => (r, Some(u32::from_str_radix(v.trim_start_matches("0x"), 16)?)),
                None => (spec.as_str(), None),
            };
            let (lo, hi) = range.split_once('-').ok_or("--watch-reads START-END")?;
            watch_reads = Some((
                u32::from_str_radix(lo.trim_start_matches("0x"), 16)?,
                u32::from_str_radix(hi.trim_start_matches("0x"), 16)?,
                a == "--watch-writes",
                value,
            ));
        } else if a == "--watch-ability-ai" {
            if !cfg!(feature = "rom-data-read-audit") {
                return Err("--watch-ability-ai needs --features rom-data-read-audit".into());
            }
            watch_ai_bytes = true;
        } else if a == "--rom-poke" {
            for item in it.next().ok_or("--rom-poke OFFSET:VALUE,...")?.split(',') {
                let (o, v) = item.split_once(':').ok_or("--rom-poke OFFSET:VALUE")?;
                pokes.push((usize::from_str_radix(o.trim_start_matches("0x"), 16)?, v.parse()?));
            }
        } else if a == "--trace-always" {
            for t in it.next().ok_or("--trace-always HEX,...")?.split(',') {
                traced_always.push(u32::from_str_radix(t.trim_start_matches("0x"), 16)?);
            }
        } else if a == "--trace-calls" {
            for t in it.next().ok_or("--trace-calls HEX,...")?.split(',') {
                traced.push(u32::from_str_radix(t.trim_start_matches("0x"), 16)?);
            }
        } else if a == "--ai-variants" {
            experiments = it.next().ok_or("--ai-variants N")?.parse()?;
        } else if a == "--shots" {
            for f in it.next().ok_or("--shots value")?.split(',') {
                shots.push(f.parse()?);
            }
        } else if a == "--keys" {
            for item in it.next().ok_or("--keys value")?.split(',') {
                let (f, k) = item.split_once(':').ok_or("--keys FRAME:HEX")?;
                keys.push((f.parse()?, u16::from_str_radix(k, 16)?));
            }
        } else {
            states.push(a.clone());
        }
    }
    keys.sort();
    if list_abilities {
        use gba_core::rom_data::metadata52;
        let jobs = metadata52::Catalog::from_rom(&rom)?.decoded;
        let abilities = gba_core::rom_data::metadata28::Catalog::from_rom(&rom)?.decoded;
        let prop = |name| metadata52::property_index(name).unwrap_or(0);
        let word = |at: usize| rom.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        let mut taught: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        for (row, job) in jobs.records.iter().enumerate() {
            let (Some(race), Some(first), Some(last), Some(name)) = (
                job.packed_property(prop("race")),
                job.packed_property(prop("ability_list_start")),
                job.packed_property(prop("ability_list_end")),
                job.packed_property(prop("name_text_id")),
            ) else { continue };
            if first == 0 { continue; }
            let race = race as usize;
            let (Some(start), Some(end)) = (word(RACE_TABLES + 4 * race), word(RACE_TABLES + 4 * race + 4)) else { continue };
            let (start, end) = ((start & 0x01ff_ffff) as usize, (end & 0x01ff_ffff) as usize);
            for index in first..=last {
                let at = start + 8 * index as usize;
                if at + 8 > end { break; }
                // Entry byte 6: 1 action, 2 reaction, 3 support, 4 spell entries, 5 combo.
                if rom.get(at + 6) != Some(&1) { continue; }
                let id = rom.get(at + 4..at + 6).map_or(0, |b| u32::from(u16::from_le_bytes([b[0], b[1]])));
                taught.entry(id).or_default().push(format!("{row}:{}", rom_text(&rom, 1, name)));
            }
        }
        for id in 1..gba_core::rom_data::metadata28::RECORD_COUNT as u32 {
            let at = ABILITY_TABLE + 28 * id as usize;
            let effects: Vec<u8> = rom.get(at + 12..at + 16).map_or(vec![], |b| b.to_vec());
            let name = abilities.lookup(id, 0).map_or(String::new(), |l| rom_text(&rom, 0, l.value()));
            println!("ABILITY {id} {name} | effects {effects:?} | jobs {}", taught.get(&id).map_or(String::new(), |j| j.join(", ")));
        }
    }
    for path in &states {
        let mut m = Machine::new(rom.clone());
        // `boot` starts from power-on (no snapshot), e.g. to reach new-game scenes.
        let bytes = if path == "boot" { Vec::new() } else { std::fs::read(path)? };
        if path != "boot" {
            if let Err(e) = m.load_state(unwrap_slot(&bytes, path)?) {
                println!("STATE {path}: not loaded ({e})");
                continue;
            }
        }
        if summary {
            let view = gba_core::ffta_units::battle_view(&m.bus.ewram, &m.bus.iwram);
            let units: Vec<String> = view
                .units
                .iter()
                .map(|u| format!("{}{}:L{}:J{}", if u.side == gba_core::ffta_units::Side::Clan { "c" } else { "o" }, u.slot, u.level, u.active_job))
                .collect();
            println!("SUMMARY {path} count={:?} {}", view.unit_count, units.join(" "));
        }
        for &(lo, hi) in &dump_ram {
            let bytes: String = (lo..hi).map(|at| format!("{:02x}", peek(&m, at, 1).unwrap_or(0))).collect();
            println!("  RAM {lo:08x} {bytes}");
        }
        if let Some((lo, hi)) = dump_unit {
            for u in gba_core::ffta_units::battle_view(&m.bus.ewram, &m.bus.iwram).units {
                let bytes: String = (lo..hi).map(|o| format!("{:02x}", peek(&m, u.address + o, 1).unwrap_or(0))).collect();
                println!("  DUMP {:08x} job {} race {} {bytes}", u.address, u.active_job,
                    field(&m, u.address, usize::from(unit_stats::stat_index("race").unwrap_or(0))).unwrap_or(0));
            }
        }
        if let Some(selector) = equipment_names {
            let rom = &m.bus.rom;
            let text = |selector: usize, id: u32| rom_text(rom, selector, id);
            let jobs = gba_core::rom_data::metadata52::Catalog::from_rom(rom)?.decoded;
            let job_name = gba_core::rom_data::metadata52::property_index("name_text_id").unwrap_or(0);
            let item_text = |item: u32| {
                let at = (gba_core::rom_data::items::SOURCE_OFFSET + 32 * item) as usize;
                rom.get(at..at + 2).map_or(0, |b| u32::from(u16::from_le_bytes([b[0], b[1]])))
            };
            for u in gba_core::ffta_units::battle_view(&m.bus.ewram, &m.bus.iwram).units {
                let job = jobs.records.get(u.active_job as usize).and_then(|r| r.packed_property(job_name));
                let items: Vec<String> = (0..5)
                    .map(|i| {
                        let id = field(&m, u.address, usize::from(unit_stats::stat_index(&format!("equipped_item_{i}")).unwrap_or(0))).unwrap_or(0);
                        if id == 0 { "-".into() } else { format!("{id}:{}", text(selector, item_text(id))) }
                    })
                    .collect();
                println!("  EQUIP {:08x} job {}:{} | {}", u.address, u.active_job, job.map_or("?".into(), |n| text(1, n)), items.join(" | "));
            }
        }
        if job_race {
            let jobs = gba_core::rom_data::metadata52::Catalog::from_rom(&m.bus.rom)?.decoded;
            let race_of = |row: u32| {
                let p = gba_core::rom_data::metadata52::property_index("race")?;
                jobs.records.get(row as usize)?.packed_property(p)
            };
            let (mut same, mut differ) = (BTreeMap::<&str, u32>::new(), Vec::new());
            for u in gba_core::ffta_units::battle_view(&m.bus.ewram, &m.bus.iwram).units {
                let get = |n| field(&m, u.address, usize::from(unit_stats::stat_index(n).unwrap_or(0)));
                let race = get("race");
                for name in ["active_job", "base_job"] {
                    let job = get(name).unwrap_or(u32::MAX);
                    if race_of(job).is_some() && race_of(job) == race {
                        *same.entry(name).or_default() += 1;
                    } else {
                        differ.push(format!("{:08x} {name} {job} job race {:?} unit race {race:?}", u.address, race_of(job)));
                    }
                }
            }
            let slots: Vec<String> = gba_core::ffta_units::battle_view(&m.bus.ewram, &m.bus.iwram)
                .units
                .iter()
                .map(|u| format!("{}{}", if u.side == gba_core::ffta_units::Side::Clan { "c" } else { "o" }, u.slot))
                .collect();
            println!("JOBRACE {path}: same {same:?} differ {} slots {}", differ.len(), slots.join(","));
            for d in differ.iter().take(12) {
                println!("  JOBRACE differ {d}");
            }
        }
        if call_all_stats {
            // Every stat of every slot in both live arrays, through the original getter,
            // compared with the static layout's direct read.
            let saved = m.save_state()?;
            let (mut agree, mut differ, mut failed) = (0u32, Vec::new(), 0u32);
            let mut per_stat = vec![0u32; STAT_COUNT];
            for base in [0x0200_0080u32, 0x0200_2fc4] {
                for k in 0..24 {
                    let unit = base + k * SLOT_STRIDE;
                    for stat in 0..STAT_COUNT {
                        let direct = field(&m, unit, stat);
                        match call_getter(&mut m, &saved, unit, stat as u32) {
                            Some(v) if Some(v) == direct => {
                                agree += 1;
                                per_stat[stat] += 1;
                            }
                            Some(v) => differ.push(format!(
                                "unit {unit:08x} {} getter {v:#x} direct {direct:x?}",
                                STAT_NAMES[stat]
                            )),
                            None => failed += 1,
                        }
                    }
                }
            }
            m.load_state(&saved)?;
            let covered = per_stat.iter().filter(|&&n| n > 0).count();
            println!(
                "GETTER_ALL {path}: agree {agree} differ {} no_return {failed} stats_covered {covered}/{STAT_COUNT}",
                differ.len()
            );
            for line in differ.iter().take(20) {
                println!("  DIFFER {line}");
            }
            continue;
        }
        if !pokes.is_empty() && experiments > 0 {
            return Err("--rom-poke cannot be combined with --ai-variants (state reloads check the ROM)".into());
        }
        for &(at, value) in &ram_pokes {
            let (mem, mask): (&mut [u8], u32) = match at >> 24 {
                0x02 => (&mut m.bus.ewram, 0x3ffff),
                0x03 => (&mut m.bus.iwram, 0x7fff),
                _ => return Err("--ram-poke address must be in EWRAM or IWRAM".into()),
            };
            mem[(at & mask) as usize] = value;
        }
        if !calls.is_empty() {
            let saved = m.save_state()?;
            for &(func, args) in &calls {
                let shown = args.map(|a| format!("{a:#x}")).join(", ");
                match call_thumb(&mut m, &saved, func, args) {
                    Some(v) => println!("CALL {func:08x}({shown}) = {v:#x}"),
                    None => println!("CALL {func:08x}({shown}) did not return"),
                }
            }
            m.load_state(&saved)?;
        }
        if let Some(seed) = rng_seed {
            poke16(&mut m, gba_core::ffta_units::RNG_STATE, seed as u16);
            poke16(&mut m, gba_core::ffta_units::RNG_STATE + 2, (seed >> 16) as u16);
        }
        // Edits the in-memory ROM copy only, after the state is loaded; the file is untouched.
        for &(at, value) in &pokes {
            *m.bus.rom.get_mut(at).ok_or("--rom-poke offset outside ROM")? = value;
        }
        // Reads of the word holding each ability record's bytes 0x18..0x1b (AI condition,
        // behavior class, priority), with the reading instruction.
        #[cfg(feature = "rom-data-read-audit")]
        let watch = watch_ai_bytes.then(|| {
            gba_core::rom_data::read_audit::SiteCapture::start(
                (0..347u32).map(|i| ABILITY_TABLE as u32 + 28 * i + 0x18),
            )
        });
        #[cfg(feature = "rom-data-read-audit")]
        let read_watch = match watch_reads {
            Some((start, end, write, value)) => Some(gba_core::debug_memory::Capture::start(
                gba_core::debug_memory::Watch { start, end, write, width: None, value },
            )?),
            None => None,
        };
        let start = m.bus.frames;
        let (mut r, mut pending) = (Report::default(), Vec::<Pending>::new());
        let mut evaluating = Vec::<Evaluation>::new();
        let mut tested = BTreeSet::<(u32, u32, u32)>::new();
        let mut priority_pending = Vec::<(u32, u32, u32, bool)>::new();
        let mut trace_pending = Vec::<(u32, u32, u32, u32, u32)>::new();
        let mut always_pending = Vec::<(u32, u32, u32, [u32; 4], u32, String)>::new();
        let mut tracked = BTreeMap::<u32, Vec<Option<u32>>>::new();
        let abilities = if track_fields && !usa_ok { Some(gba_core::rom_data::metadata28::Catalog::from_rom(&m.bus.rom)?.decoded) } else { None };
        let ability_name = |m: &Machine, id: u32| -> String {
            match abilities.as_ref().and_then(|a| a.lookup(id, 0)) {
                Some(l) if id != 0 => rom_text(&m.bus.rom, 0, l.value()),
                _ => String::new(),
            }
        };
        let mut track_lines = 0usize;
        let mut cond_hits = 0u32;
        // CT tick calls: (return, sp, per copy (address, fields before)); outcome counts.
        let mut tick_pending = Vec::<(u32, u32, Vec<(u32, Vec<Option<u32>>, Option<u32>)>)>::new();
        let mut tick_outcomes = BTreeMap::<String, u32>::new();
        for f in 0..frames {
            m.bus.keys = keys.iter().rev().find(|(at, _)| *at <= f).map_or(0x3ff, |k| k.1);
            if auto_wait {
                m.bus.keys = match (f % 12, peek(&m, MENU_CURSOR, 1)) {
                    (0..=3, Some(2)) => 0x3fe,
                    (0..=3, Some(_)) => 0x37f,
                    _ => 0x3ff,
                };
            }
            for &(ca, cv, at, value, count, stride) in &cond_writes {
                let i = (ca & 0x3fffe) as usize;
                if u16::from_le_bytes([m.bus.ewram[i], m.bus.ewram[i + 1]]) == cv {
                    for k in 0..count {
                        let j = ((at + k * stride) & 0x3fffe) as usize;
                        m.bus.ewram[j..j + 2].copy_from_slice(&value.to_le_bytes());
                    }
                    cond_hits += 1;
                }
            }
            m.bus.frame_ready = false;
            let mut steps = 0u64;
            while !m.bus.frame_ready && steps < 5_000_000 {
                let pc = m.cpu.regs[15];
                if m.cpu.thumb() {
                    let (r0, sp) = (m.cpu.regs[0], m.cpu.regs[13]);
                    if let Some(i) = pending.iter().rposition(|p| p.ret == pc && p.sp == sp) {
                        let p = pending.remove(i);
                        r.calls += 1;
                        *r.units.entry(p.unit).or_default() += 1;
                        if p.stat >= STAT_COUNT {
                            r.out_of_range += 1;
                        } else {
                            *r.stats.entry(p.stat).or_default() += 1;
                            match field(&m, p.unit, p.stat) {
                                Some(v) if v == r0 => r.agree += 1,
                                v => {
                                    if r.disagree.len() < 16 {
                                        r.disagree.push(format!(
                                            "unit {:08x} stat {:#04x} getter {r0:#x} direct {v:x?}",
                                            p.unit, p.stat
                                        ));
                                    }
                                }
                            }
                        }
                    }
                    if let Some(i) = tick_pending.iter().rposition(|p| p.0 == pc && p.1 == sp) {
                        let (_, _, before) = tick_pending.remove(i);
                        let ix = |n| usize::from(unit_stats::stat_index(n).unwrap_or(0));
                        for (address, old, effective) in before {
                            let now: Vec<Option<u32>> = (0..STAT_COUNT).map(|s| field(&m, address, s)).collect();
                            let (ct0, ct1) = (old[ix("charge_time")].unwrap_or(0), now[ix("charge_time")].unwrap_or(0));
                            let speed = old[ix("speed")].unwrap_or(0);
                            let delta = ct1 as i64 - ct0 as i64;
                            let outcome = if effective.is_some_and(|e| delta == i64::from(e)) { "ct+=effective".to_string() }
                                else if delta == i64::from(speed) { "ct+=speed".to_string() }
                                else if delta == 0 { "ct unchanged".to_string() }
                                else { format!("ct {ct0}->{ct1} speed {speed}") };
                            *tick_outcomes.entry(outcome).or_default() += 1;
                            let carry = |v: &[Option<u32>]| v[ix("charge_carry")].unwrap_or(0);
                            if track_ticks && track_lines < 50_000 {
                                println!(
                                    "  TICKEV f={f} list={} ct {ct0}->{ct1} speed {speed} carry {}->{} eff {}",
                                    old[ix("battle_list_index")].unwrap_or(0), carry(&old), carry(&now),
                                    effective.map_or(-1, i64::from)
                                );
                                track_lines += 1;
                            }
                            for s in (0..STAT_COUNT).filter(|&s| s != ix("charge_time") && old[s] != now[s]) {
                                *tick_outcomes.entry(format!("also changed {}", STAT_NAMES[s])).or_default() += 1;
                            }
                        }
                    }
                    if let Some(i) = priority_pending.iter().rposition(|p| p.0 == pc && p.1 == sp) {
                        let (_, _, prio, inside) = priority_pending.remove(i);
                        *r.priority_calls.entry((prio, inside, r0)).or_default() += 1;
                    }
                    if let Some(i) = trace_pending.iter().rposition(|p| p.0 == pc && p.1 == sp) {
                        let (_, _, callee, a0, a1) = trace_pending.remove(i);
                        if r.traced_calls.len() < 4000 {
                            *r.traced_calls.entry((callee, a0, a1, r0)).or_default() += 1;
                        }
                    }
                    if let Some(i) = always_pending.iter().rposition(|p| p.0 == pc && p.1 == sp) {
                        let (ret, _, callee, args, h10, rec) = always_pending.remove(i);
                        if r.always_calls.len() < 4000 {
                            let out = [0, 4, 8].map(|o| peek(&m, args[0] + o, 4).unwrap_or(0));
                            *r.always_calls.entry((callee, ret, args, h10, rec, r0, out)).or_default() += 1;
                        }
                    }
                    if dump_candidates && (pc == CANDIDATES_BEFORE || pc == CANDIDATES_AFTER) && r.candidates.len() < 400 {
                        let when = if pc == CANDIDATES_BEFORE { "before" } else { "after" };
                        let frame = m.bus.frames - start;
                        let base = peek(&m, sp + 0x24, 4).unwrap_or(0);
                        let groups = peek(&m, base + CANDIDATE_GROUP_COUNT, 2).unwrap_or(0).min(16);
                        for g in 0..groups {
                            let group = base + g * CANDIDATE_GROUP;
                            let n = peek(&m, group + CANDIDATE_COUNT, 2).unwrap_or(0).min(40);
                            let entries: Vec<String> = (0..n)
                                .map(|k| {
                                    let e = group + 4 + k * 0x14;
                                    let ability = peek(&m, e, 2).unwrap_or(0);
                                    let value = peek(&m, e + 0x0c, 2).unwrap_or(0) as u16 as i16;
                                    let prio = peek(&m, e + 0x10, 1).unwrap_or(0);
                                    let raw: String = (0..0x14)
                                        .map(|o| format!("{:02x}", peek(&m, e + o, 1).unwrap_or(0)))
                                        .collect();
                                    format!("{ability}/{value}/{prio}/{raw}")
                                })
                                .collect();
                            r.candidates.push(format!(
                                "{when} frame {frame} group {g} word0 {:08x} entries {n} [ability/value/prio/raw] {}",
                                peek(&m, group, 4).unwrap_or(0),
                                entries.join(" ")
                            ));
                        }
                    }
                    for &(at, reg, value) in &set_reg {
                        if pc == at {
                            println!("  SETREG frame {} pc {at:08x} r{reg} {:#x} -> {value:#x}", m.bus.frames - start, m.cpu.regs[reg]);
                            m.cpu.regs[reg] = value;
                        }
                    }
                    for &(at, reg) in &reg_at {
                        if pc == at && r.registers.len() < 4000 {
                            *r.registers.entry((at, reg, m.cpu.regs[reg])).or_default() += 1;
                        }
                    }
                    if traced_always.contains(&pc) {
                        let g = &m.cpu.regs;
                        let h10 = peek(&m, g[1].wrapping_add(0x10), 2).unwrap_or(0);
                        // The 0x2C bytes at r2 on entry (the target record for 080AAF2C).
                        let rec: String = (0..0x2c)
                            .map(|o| format!("{:02x}", peek(&m, g[2].wrapping_add(o), 1).unwrap_or(0)))
                            .collect();
                        always_pending.push((g[14] & !1, sp, pc, [g[0], g[1], g[2], g[3]], h10, rec));
                    }
                    if !evaluating.is_empty() && traced.contains(&pc) {
                        trace_pending.push((m.cpu.regs[14] & !1, sp, pc, r0, m.cpu.regs[1]));
                    }
                    if pc == PRIORITY_PREDICATE {
                        priority_pending.push((m.cpu.regs[14] & !1, sp, r0, !evaluating.is_empty()));
                    }
                    if let Some(i) = evaluating.iter().rposition(|e| e.ret == pc && e.sp == sp) {
                        let e = evaluating.remove(i);
                        let entry = r.evaluations.entry(e.key).or_default();
                        entry.0 += 1;
                        entry.1 += u64::from(r0 != 0);
                        entry.2 = r0;
                        if let Some(x) = e.expected {
                            println!("  REPLAY_CHECK {}", if x == r0 { "same" } else { "differs" });
                        }
                    }
                    if pc_hist_top > 0 {
                        *r.pc_hist.entry(pc).or_default() += 1;
                    }
                    if count_calls.contains(&pc) {
                        let frame = m.bus.frames;
                        let e = r.entry_calls.entry((pc, m.cpu.regs[14] & !1)).or_insert((0, frame, frame, BTreeSet::new()));
                        e.0 += 1;
                        e.2 = frame;
                        if e.3.len() < 16 {
                            e.3.insert((m.cpu.regs[0], m.cpu.regs[1]));
                        }
                    }
                    match pc {
                        EVALUATOR => {
                            let ability = m.cpu.regs[2];
                            let (user, target) = (r0, m.cpu.regs[1]);
                            let word = peek(&m, ability, 2).unwrap_or(u32::MAX);
                            *r.action_priority.entry((user, word, peek(&m, ability + 0x10, 1).unwrap_or(u32::MAX))).or_default() += 1;
                            let mut expected = None;
                            if tested.len() < experiments && tested.insert((user, target, word)) {
                                let saved = m.save_state()?;
                                let hp = |name| field(&m, target, unit_stats::stat_index(name).unwrap() as usize);
                                let max_hp = hp("max_hp").unwrap_or(0);
                                let cur_hp = hp("current_hp").unwrap_or(0);
                                let user_mp = field(&m, user, 0x15).unwrap_or(0);
                                let hp_at = target + 0x18;
                                let base = evaluate_variant(&mut m, &saved, |_| {});
                                let below = evaluate_variant(&mut m, &saved, |m| poke16(m, hp_at, (max_hp / 2).saturating_sub(1).max(1) as u16));
                                let half = evaluate_variant(&mut m, &saved, |m| poke16(m, hp_at, ((max_hp + 1) / 2) as u16));
                                let no_mp = evaluate_variant(&mut m, &saved, |m| poke16(m, user + 0x1c, 0));
                                let rec = ABILITY_TABLE + 28 * word as usize;
                                let action: String = (0..20).map(|i| format!("{:02x}", peek(&m, ability + i, 1).unwrap_or(0))).collect();
                                let rom_priority = m.bus.rom.get(rec + AI_PRIORITY).copied();
                                let show = |v: Option<(u32, Vec<u32>)>| v.map_or("-".to_string(), |(r, a)| format!("{r}{a:?}"));
                                let plain = show(evaluate_priority_variant(&mut m, &saved, None, None));
                                let prio0 = show(evaluate_priority_variant(&mut m, &saved, Some((rec + AI_PRIORITY, 0)), None));
                                let prio100 = show(evaluate_priority_variant(&mut m, &saved, Some((rec + AI_PRIORITY, 100)), None));
                                let forced0 = show(evaluate_priority_variant(&mut m, &saved, None, Some(0)));
                                let forced1 = show(evaluate_priority_variant(&mut m, &saved, None, Some(1)));
                                let (cost, class) = m.bus.rom.get(rec..rec + 28).map_or((0, 0), |r| (r[4], r[0x19]));
                                println!(
                                    "  VARIANT user {user:08x} target {target:08x} ability {word} rom_cost {cost} rom_ai_class {class} hp {cur_hp}/{max_hp} mp {user_mp} -> base {base:x?} below_half {below:x?} half {half:x?} mp0 {no_mp:x?} action {action} rom_priority {rom_priority:?} PRIO plain {plain} rom0 {prio0} rom100 {prio100} force0 {forced0} force1 {forced1}"
                                );
                                m.load_state(&saved)?;
                                expected = Some(base.unwrap_or(u32::MAX));
                            }
                            r.ability_pointers.insert(ability);
                            if let Some(ct) = field(&m, r0, 0x23) {
                                r.user_ct.insert((r0, ct as i32));
                            }
                            evaluating.push(Evaluation {
                                ret: m.cpu.regs[14] & !1,
                                sp,
                                key: (r0, m.cpu.regs[1], peek(&m, ability, 2).unwrap_or(u32::MAX), m.cpu.regs[3] & 0xff),
                                ability,
                                expected,
                            });
                        }
                        EFFECT_DISPATCH => {
                            // Index is `*(u16 *)r6 - 1` (checked <= 0x5b before this jump);
                            // several cases share code, so the target alone is ambiguous.
                            let r6 = m.cpu.regs[6];
                            let word = peek(&m, r6, 2).unwrap_or(0);
                            let case = word.wrapping_sub(1) as usize;
                            let slot = (EFFECT_TABLE - 0x0800_0000) as usize + 4 * case;
                            let target = m.bus.rom.get(slot..slot + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
                            *r.effect_cases.entry(if target == Some(r0) { case } else { usize::MAX }).or_default() += 1;
                            let ability = evaluating.last().map_or(0, |e| e.ability);
                            if r.effect_sources.len() < 32 {
                                r.effect_sources.insert((case, r6, word, i64::from(r6) - i64::from(ability)));
                            }
                        }
                        GETTER => pending.push(Pending {
                            ret: m.cpu.regs[14] & !1,
                            sp,
                            unit: r0,
                            stat: (m.cpu.regs[1] & 0xff) as usize,
                        }),
                        CT_TICK => {
                            *r.battle.entry(("ct_tick", r0)).or_default() += 1;
                            if track_fields {
                                let count = peek(&m, r0, 4).unwrap_or(0).min(48);
                                let saved = m.save_state()?;
                                let copies = (0..count)
                                    .map(|k| {
                                        let a = r0 + 4 + k * SLOT_STRIDE;
                                        let fields = (0..STAT_COUNT).map(|s| field(&m, a, s)).collect();
                                        let effective = call_thumb(&mut m, &saved, SPEED_GETTER, [a, 0, 0, 0]);
                                        (a, fields, effective)
                                    })
                                    .collect();
                                m.load_state(&saved)?;
                                tick_pending.push((m.cpu.regs[14] & !1, m.cpu.regs[13], copies));
                            }
                        }
                        TURN_MANAGER => *r.battle.entry(("turn_manager", r0)).or_default() += 1,
                        TURN_DRIVER => *r.battle.entry(("turn_driver", r0)).or_default() += 1,
                        _ => {}
                    }
                    if pending.len() > 64 {
                        pending.remove(0);
                    }
                }
                m.step();
                steps += 1;
                #[cfg(feature = "rom-data-read-audit")]
                if let Some(hit) = read_watch.as_ref().and_then(|c| c.take_hit()) {
                    let key = (pc, m.cpu.regs[14], hit.address, hit.width, hit.write, hit.value);
                    let entry = r.watched_reads.entry(key).or_default();
                    entry.0 += 1;
                    if entry.1 == 0 {
                        entry.1 = m.bus.frames - start;
                    }
                }
            }
            if track_raw {
                let view = gba_core::ffta_units::battle_view(&m.bus.ewram, &m.bus.iwram);
                for u in &view.units {
                    let now: Vec<u8> = (0..SLOT_STRIDE).map(|o| peek(&m, u.address + o, 1).unwrap_or(0) as u8).collect();
                    if let Some(before) = raw_tracked.insert(u.address, now.clone()) {
                        let changed: Vec<String> = (0..now.len())
                            .filter(|&o| before[o] != now[o])
                            .map(|o| format!("{o:02x}:{:02x}->{:02x}", before[o], now[o]))
                            .collect();
                        if !changed.is_empty() && raw_lines < 50_000 {
                            let ability = peek(&m, TURN_COPIES + 0xc, 2).unwrap_or(0);
                            println!("  RAW f={f} addr={:08x} {} ability={ability}:{}", u.address, changed.join(" "), ability_name(&m, ability));
                            raw_lines += 1;
                        }
                    }
                }
            }
            if track_fields {
                // Address-typed stats are pointers into the slot; only loaded values can change.
                // Live units, then the turn struct's copies (`TURN_COPIES`, one per counted unit).
                let view = gba_core::ffta_units::battle_view(&m.bus.ewram, &m.bus.iwram);
                let copies = (0..view.unit_count.unwrap_or(0)).map(|k| (TURN_COPIES + k * SLOT_STRIDE, true));
                let watched: Vec<(u32, bool)> = view.units.iter().map(|u| (u.address, false)).chain(copies).collect();
                for (address, copy) in watched {
                    let now: Vec<Option<u32>> = (0..STAT_COUNT)
                        .map(|s| (STAT_FIELDS[s].1 != Access::Address).then(|| field(&m, address, s)).flatten())
                        .collect();
                    let list = now[usize::from(unit_stats::stat_index("battle_list_index").unwrap_or(0))].unwrap_or(0);
                    let u = (list, address);
                    let kind = if copy { "COPY" } else { "UNIT" };
                    match tracked.insert(address, now.clone()) {
                        None => {
                            let all: Vec<String> = (0..STAT_COUNT)
                                .filter_map(|s| now[s].map(|v| format!("{}={v}", STAT_NAMES[s])))
                                .collect();
                            println!("  {kind} f={f} list={} addr={:08x} {}", u.0, u.1, all.join(" "));
                        }
                        Some(before) => {
                            for s in (0..STAT_COUNT).filter(|&s| before[s] != now[s]) {
                                if track_lines < 50_000 {
                                    let ability = peek(&m, TURN_COPIES + 0xc, 2).unwrap_or(0);
                                    println!(
                                        "  FIELD f={f} list={} addr={:08x} {} {}->{} ability={ability}:{}",
                                        u.0, u.1, STAT_NAMES[s],
                                        before[s].map_or(-1, |v| v as i64), now[s].map_or(-1, |v| v as i64),
                                        ability_name(&m, ability)
                                    );
                                }
                                track_lines += 1;
                            }
                        }
                    }
                }
            }
            if shots.contains(&f) {
                if let Ok(dir) = std::env::var("FFTA_PROBE_PREVIEW_DIR") {
                    let mut ppm = b"P6 240 160 255\n".to_vec();
                    for &c in &m.bus.framebuffer[..240 * 160] {
                        ppm.extend([(c & 31) << 3, (c >> 5 & 31) << 3, (c >> 10 & 31) << 3].map(|v| v as u8));
                    }
                    let _ = std::fs::write(std::path::Path::new(&dir).join(format!("shot-{f}.ppm")), ppm);
                }
            }
        }
        if let Some(out) = &save_end {
            std::fs::write(out, m.save_state()?)?;
        }
        if let Some(out) = &save_ram {
            std::fs::write(out, [&m.bus.ewram[..], &m.bus.iwram[..]].concat())?;
        }
        println!(
            "STATE {path}: frames {start}..{} getter_calls {} agree {} disagree {} out_of_range {} units {}",
            m.bus.frames,
            r.calls,
            r.agree,
            r.disagree.len(),
            r.out_of_range,
            r.units.len()
        );
        if !cond_writes.is_empty() {
            println!("  COND_WRITE frames {cond_hits}");
        }
        for d in &r.disagree {
            println!("  DISAGREE {d}");
        }
        for (outcome, n) in &tick_outcomes {
            println!("  TICK {outcome} x{n}");
        }
        let used: Vec<String> =
            r.stats.iter().map(|(s, n)| format!("{}={n}", STAT_NAMES[*s])).collect();
        println!("  STATS {}", used.join(" "));
        for ((kind, ptr), n) in &r.battle {
            let count = peek(&m, *ptr, 4).unwrap_or(u32::MAX);
            println!("  BATTLE {kind} r0={ptr:08x} calls={n} word0={count}");
        }
        for &(lo, hi) in &dump_ram {
            let bytes: String = (lo..hi).map(|at| format!("{:02x}", peek(&m, at, 1).unwrap_or(0))).collect();
            println!("  RAMEND {lo:08x} {bytes}");
        }
        if pc_hist_top > 0 {
            let mut hot: Vec<(&u32, &u64)> = r.pc_hist.iter().collect();
            hot.sort_by(|a, b| b.1.cmp(a.1));
            for (pc, n) in hot.into_iter().take(pc_hist_top) {
                println!("  PCHIST {pc:08x} {n}");
            }
        }
        for ((entry, lr), (n, first, last, args)) in &r.entry_calls {
            let args: Vec<String> = args.iter().map(|(a, b)| format!("{a:08x}/{b:08x}")).collect();
            println!("  CALLS {entry:08x} lr={lr:08x} calls={n} frames={first}..{last} r0/r1 {}", args.join(" "));
        }
        #[cfg(feature = "rom-data-read-audit")]
        if let Some(capture) = watch {
            let mut sites = BTreeMap::<(Option<u32>, u32, usize), BTreeSet<u32>>::new();
            for read in capture.finish() {
                let rel = read.read.physical_offset.wrapping_sub(ABILITY_TABLE as u32);
                sites
                    .entry((read.instruction.map(|i| i.pc), rel % 28, read.read.length))
                    .or_default()
                    .insert(rel / 28);
            }
            for ((pc, field, len), abilities) in &sites {
                println!(
                    "  AI_BYTE_READ pc {pc:08x?} field {field:#04x} len {len} abilities {} ids {:?}",
                    abilities.len(),
                    abilities
                );
            }
        }
        if let Ok(dir) = std::env::var("FFTA_PROBE_PREVIEW_DIR") {
            let dir = std::path::Path::new(&dir);
            let _ = std::fs::write(dir.join("end-ewram.bin"), &m.bus.ewram);
            let _ = std::fs::write(dir.join("end-iwram.bin"), &m.bus.iwram);
        }
        let total: u64 = r.evaluations.values().map(|v| v.0).sum();
        let accepted: u64 = r.evaluations.values().map(|v| v.1).sum();
        println!(
            "  AI evaluations {total} nonzero {accepted} distinct {} ability_pointers {:x?}",
            r.evaluations.len(),
            r.ability_pointers.iter().take(8).collect::<Vec<_>>()
        );
        println!("  AI effect_cases {:?}", r.effect_cases);
        println!("  AI user_ct {:x?}", r.user_ct);
        for ((user, word, prio), n) in &r.action_priority {
            println!("  ACTION_PRIORITY user {user:08x} ability {word} byte10 {prio} x{n}");
        }
        for ((at, reg, value), n) in &r.registers {
            println!("  REG pc {at:08x} r{reg} {value:08x} x{n}");
        }
        for line in &r.candidates {
            println!("  CANDIDATES {line}");
        }
        for ((pc, lr, addr, width, write, value), (n, first)) in &r.watched_reads {
            let kind = if *write { "WRITE" } else { "READ" };
            println!("  {kind} pc {pc:08x} lr {lr:08x} addr {addr:08x} width {width} value {value:#x} x{n} first frame {first}");
        }
        for ((callee, caller, args, h10, rec, result, out), n) in &r.always_calls {
            println!("  ALWAYS {callee:08x} from {caller:08x} args {args:08x?} r1+0x10 {h10} r2_bytes {rec} -> {result:#x} out {out:08x?} x{n}");
        }
        for ((callee, a0, a1, result), n) in &r.traced_calls {
            println!("  CALL {callee:08x} r0 {a0:#x} r1 {a1:#x} -> {result:#x} x{n}");
        }
        for ((prio, inside, result), n) in &r.priority_calls {
            println!("  PRIORITY arg {prio} in_evaluator {inside} result {result} calls {n}");
        }
        for (case, r6, word, delta) in &r.effect_sources {
            println!("  EFFECT case {case} r6 {r6:08x} word {word} r6-ability {delta}");
        }
        for ((user, target, word, flag), (n, yes, last)) in r.evaluations.iter().take(40) {
            println!("  EVAL user {user:08x} target {target:08x} ability_word {word} flag {flag} calls {n} nonzero {yes} last {last:#x}");
        }
        let battles: BTreeSet<u32> = r.battle.keys().map(|k| k.1).collect();
        let show = |name: &str, unit: u32| {
            let i = STAT_NAMES.iter().position(|&n| n == name).unwrap();
            field(&m, unit, i).map_or("-".into(), |v| (v as i32).to_string())
        };
        for unit in r.units.keys() {
            let slot = battles
                .iter()
                .filter(|&&b| *unit >= b + 4 && (*unit - b - 4) % SLOT_STRIDE == 0)
                .map(|&b| format!(" slot {}@{b:08x}", (*unit - b - 4) / SLOT_STRIDE))
                .collect::<String>();
            println!(
                "  UNIT {unit:08x} calls={}{slot} type={} job={}/{} race={} lv={} hp={}/{} mp={}/{} ct={} speed={} jp={} tile={},{},{} list={}",
                r.units[unit],
                show("unit_type", *unit),
                show("active_job", *unit),
                show("base_job", *unit),
                show("race", *unit),
                show("level", *unit),
                show("current_hp", *unit),
                show("max_hp", *unit),
                show("current_mp", *unit),
                show("max_mp", *unit),
                show("charge_time", *unit),
                show("speed", *unit),
                show("judge_points", *unit),
                show("tile_x", *unit),
                show("tile_y", *unit),
                show("tile_height", *unit),
                show("battle_list_index", *unit),
            );
        }
    }
    Ok(())
}
