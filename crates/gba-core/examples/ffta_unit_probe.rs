//! Private diagnostic: runs EUR save states in the interpreter and observes the original
//! unit-stat getter and turn functions (DREF-10). Compares every getter result with a direct
//! RAM read through `rom_data::unit_stats::STAT_FIELDS`. Never writes a ROM, save or state.
//!
//! Usage: ffta_unit_probe ROM FRAMES STATE... [--keys FRAME:HEX,...]
//! `--keys` holds KEYINPUT (active-low, 0x3ff = released) from the given relative frame on.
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
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let rom = std::fs::read(args.get(1).ok_or("ROM")?)?;
    if ffta_rom::digest(&rom) != ffta_rom::EUROPE_SHA256 {
        return Err("EUR ROM required".into());
    }
    let frames: u64 = args.get(2).ok_or("FRAMES")?.parse()?;
    let mut keys: Vec<(u64, u16)> = vec![(0, 0x3ff)];
    let mut states = Vec::new();
    let mut it = args[3..].iter();
    while let Some(a) = it.next() {
        if a == "--keys" {
            for item in it.next().ok_or("--keys value")?.split(',') {
                let (f, k) = item.split_once(':').ok_or("--keys FRAME:HEX")?;
                keys.push((f.parse()?, u16::from_str_radix(k, 16)?));
            }
        } else {
            states.push(a.clone());
        }
    }
    keys.sort();
    for path in &states {
        let mut m = Machine::new(rom.clone());
        let bytes = std::fs::read(path)?;
        if let Err(e) = m.load_state(unwrap_slot(&bytes, path)?) {
            println!("STATE {path}: not loaded ({e})");
            continue;
        }
        let start = m.bus.frames;
        let (mut r, mut pending) = (Report::default(), Vec::<Pending>::new());
        for f in 0..frames {
            m.bus.keys = keys.iter().rev().find(|(at, _)| *at <= f).map_or(0x3ff, |k| k.1);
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
                    match pc {
                        GETTER => pending.push(Pending {
                            ret: m.cpu.regs[14] & !1,
                            sp,
                            unit: r0,
                            stat: (m.cpu.regs[1] & 0xff) as usize,
                        }),
                        CT_TICK => *r.battle.entry(("ct_tick", r0)).or_default() += 1,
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
            }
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
        for d in &r.disagree {
            println!("  DISAGREE {d}");
        }
        let used: Vec<String> =
            r.stats.iter().map(|(s, n)| format!("{}={n}", STAT_NAMES[*s])).collect();
        println!("  STATS {}", used.join(" "));
        for ((kind, ptr), n) in &r.battle {
            let count = peek(&m, *ptr, 4).unwrap_or(u32::MAX);
            println!("  BATTLE {kind} r0={ptr:08x} calls={n} word0={count}");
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
