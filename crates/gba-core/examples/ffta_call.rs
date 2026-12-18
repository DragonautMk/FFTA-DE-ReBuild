//! Private diagnostic: calls original Thumb functions of a saved state, many times, so that rules written anew can be
//! compared with them. Never writes a ROM, save or state.
//!
//! Usage: ffta_call ROM STATE < COMMANDS. All numbers are hexadecimal, one command a line:
//!
//! - `reset`: back to the saved state
//! - `w ADDR BYTES`: writes memory
//! - `r ADDR LENGTH`: prints memory
//! - `d ADDR OFFSET LENGTH`: the same from the address stored there
//! - `f FRAMES KEYS`: plays frames with these keys held, as in the keypad register (3ff is none)
//! - `p FILE`: writes the picture on the screen as PPM
//! - `c FUNCTION R0 R1 R2 R3 [STACK ...]`: calls it in System mode without interrupts and prints R0
use gba_core::{ffta_rom, Machine};
use gba_core::bus::Bus;
use std::io::BufRead;

const RETURN: u32 = 0x0800_0000;
const STEPS: u32 = 20_000_000;

fn core_state(bytes: &[u8]) -> &[u8] {
    // A desktop slot starts with its magic, the length of the core state, the hash of its preview and the preview.
    const PREFIX: usize = 48 + 240 * 160 * 4;
    if !bytes.starts_with(b"FFTA-SL") {
        return bytes;
    }
    let length = u64::from_le_bytes(bytes[8..16].try_into().unwrap_or_default()) as usize;
    bytes.get(PREFIX..PREFIX + length).unwrap_or(bytes)
}

fn call(m: &mut Machine, args: &[u32]) -> Result<u32, String> {
    let (&function, args) = args.split_first().ok_or("c FUNCTION R0 R1 R2 R3 [STACK ...]")?;
    m.cpu.set_cpsr((m.cpu.cpsr & !0x1f) | 0x1f | 0x80 | 0x20);
    let stack = args.get(4..).unwrap_or_default();
    let before = m.cpu.regs[13];
    m.cpu.regs[13] = (before - 4 * stack.len() as u32) & !7;
    for (i, value) in stack.iter().enumerate() {
        m.bus.write32(m.cpu.regs[13] + 4 * i as u32, *value);
    }
    for i in 0..4 {
        m.cpu.regs[i] = args.get(i).copied().unwrap_or(0);
    }
    m.cpu.regs[14] = RETURN | 1;
    m.cpu.regs[15] = function & !1;
    for _ in 0..STEPS {
        m.step();
        if m.cpu.regs[15] == RETURN {
            m.cpu.regs[13] = before;
            return Ok(m.cpu.regs[0]);
        }
    }
    Err(format!("{function:08x} did not return"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let [_, rom, state] = &args[..] else { return Err("usage: ffta_call ROM STATE < COMMANDS".into()) };
    let rom = std::fs::read(rom)?;
    if ffta_rom::version(&rom).is_none() {
        return Err("not the game's ROM".into());
    }
    let bytes = std::fs::read(state)?;
    let mut m = Machine::new(rom);
    m.load_state(core_state(&bytes))?;
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let words: Vec<&str> = line.split_whitespace().collect();
        let numbers = |from: usize| -> Result<Vec<u32>, _> {
            words.iter().skip(from).map(|w| u32::from_str_radix(w, 16)).collect()
        };
        match words.first().copied() {
            Some("reset") => m.load_state(core_state(&bytes))?,
            Some("w") if words.len() == 3 => {
                let at = u32::from_str_radix(words[1], 16)?;
                for i in 0..words[2].len() / 2 {
                    m.bus.write8(at + i as u32, u8::from_str_radix(&words[2][2 * i..2 * i + 2], 16)?);
                }
            }
            Some("r") => {
                let [at, length] = numbers(1)?[..] else { return Err("r ADDR LENGTH".into()) };
                let text: String = (at..at + length).map(|a| format!("{:02x}", m.bus.read8(a))).collect();
                println!("{text}");
            }
            Some("d") => {
                let [pointer, offset, length] = numbers(1)?[..] else { return Err("d ADDR OFFSET LENGTH".into()) };
                let at = m.bus.read32(pointer).wrapping_add(offset);
                let text: String = (at..at + length).map(|a| format!("{:02x}", m.bus.read8(a))).collect();
                println!("{text}");
            }
            Some("f") => {
                let [frames, keys] = numbers(1)?[..] else { return Err("f FRAMES KEYS".into()) };
                m.bus.keys = keys as u16;
                for _ in 0..frames {
                    m.bus.frame_ready = false;
                    for _ in 0..STEPS {
                        m.step();
                        if m.bus.frame_ready {
                            break;
                        }
                    }
                }
            }
            Some("p") if words.len() == 2 => {
                let mut image = b"P6 240 160 255\n".to_vec();
                for &color in &m.bus.framebuffer[..240 * 160] {
                    image.extend([color & 31, color >> 5 & 31, color >> 10 & 31].map(|v| (v << 3) as u8));
                }
                std::fs::write(words[1], image)?;
            }
            Some("c") => println!("{:08x}", call(&mut m, &numbers(1)?)?),
            _ => return Err(format!("unknown command: {line}").into()),
        }
    }
    Ok(())
}
