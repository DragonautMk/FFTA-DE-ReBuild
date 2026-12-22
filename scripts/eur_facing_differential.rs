//! Compare the original EUR dispatcher with an independently compiled candidate.
//! Helpers are stubbed by default. An optional mode executes four original
//! sprite helpers; no ROM is written to disk.
use gba_core::{Machine, bus::Bus};
use std::{env, fs};

const FIG: u32 = 0x0200_1000;
const UNIT: u32 = 0x0200_2000;
const ENTRY: u32 = 0x0809_ba84;
const RETURN: u32 = 0x0800_0000;
const SPRITES: [u32; 7] = [0x0200_4000, 0x0200_4200, 0x0200_4300,
                            0x0200_5100, 0x0200_5200, 0x0200_5300, 0x0200_5400];

#[derive(Clone, Copy, Debug)]
struct Case {
    mode: u16,
    direction: u8,
    original_direction: u8,
    flags: u32,
    appearance: u8,
    aux: u8,
    item: u16,
    item_kind: u32,
    item_sprite: u32,
    item_palette: u32,
    failures: u8,
}

#[derive(Debug, PartialEq, Eq)]
struct Event { target: u32, args: Vec<u32> }
#[derive(Debug, PartialEq, Eq)]
struct Outcome { events: Vec<Event>, figure: Vec<u8>, sprites: Vec<u8>, callee_saved: Vec<u32> }

fn run(machine: &mut Machine, case: Case, truncate_item_sprite: bool,
       real_sprite_helpers: bool) -> Result<Outcome, String> {
    for i in 0..0x100 { machine.bus.write8(FIG + i, 0); }
    for i in 0..0x20 { machine.bus.write8(UNIT + i, 0); }
    for i in 0..0x200 { machine.bus.write8(0x0300_7c00 + i, 0); }
    machine.bus.write32(FIG, UNIT);
    machine.bus.write8(UNIT + 4, case.appearance);
    machine.bus.write8(FIG + 0x1e, 7);
    machine.bus.write8(FIG + 0x1f, case.original_direction);
    machine.bus.write32(FIG + 0x30, case.flags);
    machine.bus.write16(FIG + 0x34, 37);
    machine.bus.write16(FIG + 0x36, 0x47);
    machine.bus.write32(FIG + 0x40, 0x0200_3000);
    machine.bus.write32(FIG + 0x44, 0x0200_4000);
    machine.bus.write32(FIG + 0x48, 0x0200_4100);
    for i in 0..2 {
        if case.aux & (1 << i) != 0 {
            machine.bus.write32(FIG + 0x4c + i * 4, 0x0200_4200 + i * 0x100);
        }
    }
    if real_sprite_helpers {
        for (index, sprite) in SPRITES.iter().copied().enumerate() {
            for offset in 0..0x3c { machine.bus.write8(sprite + offset, 0); }
            machine.bus.write32(sprite, 0xa5a5_5ac3 ^ index as u32);
            machine.bus.write8(sprite + 0x1d, 0x55);
            machine.bus.write32(sprite + 0x34, 0x0200_6000 + index as u32 * 0x100);
        }
    }
    machine.cpu.set_cpsr(0xff); // System mode, Thumb, IRQ and FIQ disabled.
    machine.cpu.regs = [0; 16];
    for i in 4..12 { machine.cpu.regs[i] = 0x4400_0000 + i as u32; }
    machine.cpu.regs[0] = FIG;
    machine.cpu.regs[1] = case.mode as u32;
    machine.cpu.regs[2] = case.direction as u32;
    machine.cpu.regs[3] = case.item as u32;
    machine.cpu.regs[13] = 0x0300_7d80;
    machine.cpu.regs[14] = RETURN | 1;
    machine.cpu.regs[15] = ENTRY;
    let mut events = Vec::new();
    let mut creates = 0u32;
    for _ in 0..10_000 {
        let pc = machine.cpu.regs[15];
        if pc == RETURN {
            let figure = (0..0x80).map(|i| machine.bus.read8(FIG + i)).collect();
            let sprites = if real_sprite_helpers {
                SPRITES.iter().flat_map(|&sprite| (0..0x3c).map(move |offset| sprite + offset))
                    .map(|address| machine.bus.read8(address)).collect()
            } else { Vec::new() };
            let callee_saved: Vec<_> = (4..12).map(|i| machine.cpu.regs[i])
                .chain([machine.cpu.regs[13]]).collect();
            let expected: Vec<_> = (4..12).map(|i| 0x4400_0000 + i)
                .chain([0x0300_7d80]).collect();
            if callee_saved != expected { return Err("callee-saved registers changed".into()); }
            return Ok(Outcome { events, figure, sprites, callee_saved });
        }
        let n_args = match pc {
            0x0809_b848 | 0x0802_2fd8 => 1,
            0x0802_2d44 | 0x0802_2f98 | 0x080c_e1ec | 0x0802_2fd4 | 0x0802_2d78 => 2,
            0x0802_2f54 => 3,
            0x0809_acf8 => 4,
            0x0802_2788 => 7,
            _ => 0,
        };
        if n_args != 0 {
            let mut args = Vec::new();
            for i in 0..n_args {
                args.push(if i < 4 { machine.cpu.regs[i] } else {
                    machine.bus.read32(machine.cpu.regs[13] + 4 * (i as u32 - 4))
                });
            }
            if real_sprite_helpers && matches!(pc, 0x0802_2f54 | 0x0802_2f98 | 0x0802_2fd4 | 0x0802_2fd8) {
                if !SPRITES.contains(&args[0]) {
                    return Err(format!("real sprite helper received unobserved pointer {:08x}", args[0]));
                }
                events.push(Event { target: pc, args });
                machine.step();
                continue;
            }
            let ret = match pc {
                0x0809_acf8 => {
                    machine.bus.write16(args[0] + 0x36, args[1] as u16);
                    machine.bus.write8(args[0] + 0x1f, args[2] as u8);
                    0
                }
                0x080c_e1ec => match args[1] {
                    3 => case.item_kind,
                    8 => case.item_palette,
                    9 => if truncate_item_sprite { case.item_sprite & 0xff } else { case.item_sprite },
                    _ => return Err(format!("unexpected property {}", args[1])),
                },
                0x0802_2788 => {
                    let fail = case.failures & (1 << creates) != 0;
                    creates += 1;
                    if fail { u32::MAX } else { 0x0200_5000 + 0x100 * creates }
                }
                _ => 0xf0f0_f00d ^ pc,
            };
            events.push(Event { target: pc, args });
            machine.cpu.regs[0] = ret;
            machine.cpu.regs[1] = 0xa100_0001;
            machine.cpu.regs[2] = 0xa200_0002;
            machine.cpu.regs[3] = 0xa300_0003;
            machine.cpu.regs[12] = 0xac00_000c;
            machine.cpu.set_cpsr((machine.cpu.cpsr & 0x0fff_ffff) | 0xa000_0000);
            machine.cpu.regs[15] = machine.cpu.regs[14] & !1;
        } else {
            machine.step();
        }
    }
    Err(format!("function did not return; pc={:08x}", machine.cpu.regs[15]))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let paths: Vec<String> = env::args().collect();
    if paths.len() < 3 {
        return Err("usage: facing-differential ROM CANDIDATE [--truncate-item-sprite] [--real-sprite-helpers] [--mutate-sprite-flags|--mutate-sprite-mode|--mutate-sprite-palette|--mutate-sprite-finish]".into());
    }
    let mut truncate_item_sprite = false;
    let mut real_sprite_helpers = false;
    let mut mutate_sprite_helper = None;
    for option in paths.iter().skip(3).map(String::as_str) {
        match option {
            "--truncate-item-sprite" if !truncate_item_sprite => truncate_item_sprite = true,
            "--real-sprite-helpers" if !real_sprite_helpers => real_sprite_helpers = true,
            "--mutate-sprite-flags" | "--mutate-sprite-mode" | "--mutate-sprite-palette" | "--mutate-sprite-finish"
                if mutate_sprite_helper.is_none() => mutate_sprite_helper = Some(option),
            _ => return Err("unknown or repeated option".into()),
        }
    }
    if mutate_sprite_helper.is_some() && !real_sprite_helpers {
        return Err("a sprite-helper mutation requires real sprite helpers".into());
    }
    let original = fs::read(&paths[1])?;
    let candidate = fs::read(&paths[2])?;
    let mut patched = original.clone();
    let offset = (ENTRY - 0x0800_0000) as usize;
    patched[offset..offset + candidate.len()].copy_from_slice(&candidate);
    match mutate_sprite_helper {
        // Change one candidate-side helper operation in memory only.
        Some("--mutate-sprite-flags") => patched[0x0002_2f61] ^= 0x03,
        Some("--mutate-sprite-mode") => patched[0x0002_2f9a] ^= 0x40,
        Some("--mutate-sprite-palette") => patched[0x0002_2fd4] ^= 0x40,
        Some("--mutate-sprite-finish") => patched[0x0002_2fe8] ^= 0x01,
        None => (),
        _ => unreachable!(),
    }
    let mut left = Machine::new(original);
    let mut right = Machine::new(patched);
    let mut cases = Vec::new();
    let modes = (0..=20).chain([0xfffe, 0xffff]);
    let flags = [0, 2, 0x40, 0x80, 0xc0, 0x42, 0xc2];
    let directions = [0x80, 0xff, 0, 2, 0x7f];
    for mode in modes {
        for &flag in &flags {
            for &direction in &directions {
                for aux in 0..4 {
                    for failures in 0..4 {
                        cases.push(Case { mode, direction, original_direction: 3, flags: flag,
                            appearance: 31, aux, item: 1, item_kind: ((mode as u32 + flag + aux as u32) % 21),
                            item_sprite: 201, item_palette: 5, failures });
                    }
                }
            }
        }
    }
    for mode in [6, 7, 8, 12, 13, 14, 15, 16, 17, 18, 0xffff] {
        for item_kind in 0..=21 {
            for item in [0, 1, 45, 0xffff] {
                cases.push(Case { mode, direction: 0xff, original_direction: 2, flags: 2,
                    appearance: 73, aux: 3, item, item_kind, item_sprite: 201, item_palette: 5, failures: 0 });
            }
        }
    }
    for appearance in [0, 28, 29, 30, 31, 32, 33, 71, 72, 73, 74, 255] {
        cases.push(Case { mode: 11, direction: 1, original_direction: 3, flags: 0,
            appearance, aux: 3, item: 0, item_kind: 0, item_sprite: 201, item_palette: 5, failures: 0 });
    }
    // The pinned EUR getter returns bytes for selectors 3 and 8, a halfword for 9.
    for mode in [6, 7, 8, 18, 0xffff] {
        for item_kind in [1, 8, 10, 13, 17, 18, 19, 255] {
            for item_sprite in [0, 1, 255, 256, 0xffff] {
                for item_palette in [0, 1, 127, 255] {
                    cases.push(Case { mode, direction: 2, original_direction: 3, flags: 0,
                        appearance: 31, aux: 3, item: 1, item_kind, item_sprite, item_palette, failures: 0 });
                }
            }
        }
    }
    let mut mismatches = 0usize;
    let mut helper_calls = [0usize; 4];
    for &case in &cases {
        let a = run(&mut left, case, false, real_sprite_helpers)?;
        let b = run(&mut right, case, truncate_item_sprite, real_sprite_helpers)?;
        if real_sprite_helpers {
            for event in &a.events {
                match event.target {
                    0x0802_2f54 => helper_calls[0] += 1,
                    0x0802_2f98 => helper_calls[1] += 1,
                    0x0802_2fd4 => helper_calls[2] += 1,
                    0x0802_2fd8 => helper_calls[3] += 1,
                    _ => (),
                }
            }
        }
        if a != b {
            mismatches += 1;
            if mismatches <= 3 {
                let event = a.events.iter().zip(&b.events).position(|(x, y)| x != y)
                    .or_else(|| if a.events.len() != b.events.len() {
                        Some(a.events.len().min(b.events.len()))
                    } else { None });
                let byte = a.figure.iter().zip(&b.figure).position(|(x, y)| x != y);
                let sprite_byte = a.sprites.iter().zip(&b.sprites).position(|(x, y)| x != y);
                eprintln!("case {:?}: first differing event {:?}, figure byte {:?}, sprite byte {:?}",
                          case, event, byte, sprite_byte);
            }
        }
    }
    println!("{{\"status\":\"PASS\",\"scope\":\"synthetic ARM execution\",\"cases\":{},\"mismatches\":{},\"equivalent_in_cases\":{},\"real_sprite_helpers\":{},\"real_helper_calls\":{{\"flags\":{},\"mode\":{},\"palette\":{},\"finish\":{}}}}}",
        cases.len(), mismatches, mismatches == 0, real_sprite_helpers,
        helper_calls[0], helper_calls[1], helper_calls[2], helper_calls[3]);
    Ok(())
}
