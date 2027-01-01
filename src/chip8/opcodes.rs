use super::Chip8;
use super::error::Chip8Error;

pub fn execute(cpu: &mut Chip8, instruction: u16) -> Result<(), Chip8Error> {
    let n1 = instruction >> 12;
    let x = usize::from((instruction >> 8) & 0xF);
    let y = usize::from((instruction >> 4) & 0xF);
    let n = instruction & 0xF;
    let nn = instruction & 0xFF;
    let nnn = instruction & 0xFFF;

    match (n1, x, y, n) {
        (0x0, 0x0, 0xE, 0x0) => cpu.display.clear(),
        (0x0, 0x0, 0xE, 0xE) => {
            if let Some(addr) = cpu.stack.pop() {
                cpu.pc = addr;
            } else {
                return Err(Chip8Error::StackUnderflow);
            }
        }
        (0x1, _, _, _) => cpu.pc = nnn,
        (0x2, _, _, _) => {
            if cpu.stack.len() >= 16 {
                return Err(Chip8Error::StackOverflow);
            }
            cpu.stack.push(cpu.pc);
            cpu.pc = nnn;
        }
        (0xB, _, _, _) => {
            if cpu.quacks.jump_uses_vx {
                cpu.pc = nnn + cpu.v[x] as u16;
            } else {
                cpu.pc = nnn + cpu.v[0] as u16;
            }
        }
        (0x3, _, _, _) => {
            if cpu.v[x] == nn as u8 {
                cpu.pc += 2;
            }
        }
        (0x4, _, _, _) => {
            if cpu.v[x] != nn as u8 {
                cpu.pc += 2;
            }
        }
        (0x5, _, _, 0x0) => {
            if cpu.v[x] == cpu.v[y] {
                cpu.pc += 2;
            }
        }
        (0x9, _, _, 0x0) => {
            if cpu.v[x] != cpu.v[y] {
                cpu.pc += 2;
            }
        }
        (0x6, _, _, _) => cpu.v[x] = nn as u8,
        (0x7, _, _, _) => cpu.v[x] = cpu.v[x].wrapping_add(nn as u8),
        (0x8, _, _, 0x0) => cpu.v[x] = cpu.v[y],
        (0x8, _, _, 0x1) => cpu.v[x] |= cpu.v[y],
        (0x8, _, _, 0x2) => cpu.v[x] &= cpu.v[y],
        (0x8, _, _, 0x3) => cpu.v[x] ^= cpu.v[y],
        (0x8, _, _, 0x4) => {
            let (sum, carry) = cpu.v[x].overflowing_add(cpu.v[y]);
            cpu.v[x] = sum;
            cpu.v[0xF] = carry as u8;
        }
        (0x8, _, _, 0x5) => subtract(cpu, x, y, true),
        (0x8, _, _, 0x6) => shift(cpu, x, y, false),
        (0x8, _, _, 0xE) => shift(cpu, x, y, true),
        (0x8, _, _, 0x7) => subtract(cpu, x, y, false),
        (0xA, _, _, _) => cpu.i = nnn,
        (0xC, _, _, _) => cpu.v[x] = nn as u8 & rand::random::<u8>(),
        (0xD, _, _, _) => {
            cpu.v[0xF] = u8::from(cpu.display.draw_sprite(
                cpu.v[x] as usize,
                cpu.v[y] as usize,
                cpu.memory.read_slice(cpu.i, n as usize)?,
            ));
        }
        (0xE, _, 0x9, 0xE) => {
            if cpu.keypad.is_pressed(cpu.v[x]) {
                cpu.pc += 2;
            }
        }
        (0xE, _, 0xA, 0x1) => {
            if !cpu.keypad.is_pressed(cpu.v[x]) {
                cpu.pc += 2;
            }
        }
        (0xF, _, 0x0, 0xA) => match cpu.waiting_key {
            Some(key) if !cpu.keypad.is_pressed(key) => {
                cpu.v[x] = key;
                cpu.waiting_key = None;
            }
            Some(_) => cpu.pc -= 2,
            None => {
                cpu.waiting_key = cpu.keypad.get_pressed_key();
                cpu.pc -= 2;
            }
        },
        (0xF, _, 0x0, 0x7) => cpu.v[x] = cpu.timers.get_delay_timer(),
        (0xF, _, 0x1, 0x5) => cpu.timers.set_delay_timer(cpu.v[x]),
        (0xF, _, 0x1, 0x8) => cpu.timers.set_sound_timer(cpu.v[x]),
        (0xF, _, 0x1, 0xE) => {
            if cpu.quacks.add_i_overflow {
                cpu.v[0xF] = u8::from(cpu.i.wrapping_add(cpu.v[x] as u16) > 0x0FFF);
            }
            cpu.i = cpu.i.wrapping_add(cpu.v[x] as u16);
        }
        (0xF, _, 0x2, 0x9) => cpu.i = cpu.memory.font_addr(cpu.v[x]),
        (0xF, _, 0x3, 0x3) => {
            cpu.memory.write(cpu.i, cpu.v[x] / 100)?;
            cpu.memory.write(cpu.i + 1, (cpu.v[x] / 10) % 10)?;
            cpu.memory.write(cpu.i + 2, cpu.v[x] % 10)?;
        }
        (0xF, _, 0x5, 0x5) => {
            for i in 0..=x {
                cpu.memory.write(cpu.i + i as u16, cpu.v[i])?;
            }
            if cpu.quacks.load_store_inc_i {
                cpu.i += (x as u16) + 1;
            }
        }
        (0xF, _, 0x6, 0x5) => {
            for i in 0..=x {
                cpu.v[i] = cpu.memory.read(cpu.i + i as u16)?;
            }
            if cpu.quacks.load_store_inc_i {
                cpu.i += (x as u16) + 1;
            }
        }
        (0x0, 0xB, 0xE, 0xE) => cpu.display.fill(),
        (0x0, 0x0, 0xF, 0xD) => cpu.exit = true,
        _ => return Err(Chip8Error::UnknownOpcode(instruction)),
    };
    Ok(())
}

fn subtract(cpu: &mut Chip8, x: usize, y: usize, five: bool) {
    let (result, not_borrow) = if five {
        let (res, borrow) = cpu.v[x].overflowing_sub(cpu.v[y]);
        (res, !borrow)
    } else {
        let (res, borrow) = cpu.v[y].overflowing_sub(cpu.v[x]);
        (res, !borrow)
    };

    cpu.v[x] = result;
    cpu.v[0xF] = u8::from(not_borrow);
}

fn shift(cpu: &mut Chip8, x: usize, y: usize, left: bool) {
    if cpu.quacks.shift_uses_vy {
        cpu.v[x] = cpu.v[y];
    }

    let flag = if left {
        let msb = (cpu.v[x] >> 7) & 0x1;
        cpu.v[x] <<= 1;
        msb
    } else {
        let lsb = cpu.v[x] & 0x1;
        cpu.v[x] >>= 1;
        lsb
    };

    cpu.v[0xF] = flag;
}

#[cfg(test)]
mod tests {
    use super::super::Quacks;
    use super::*;

    fn run(c: &mut Chip8, ops: &[u16]) {
        for &op in ops {
            execute(c, op).unwrap();
        }
    }

    #[test]
    fn reverse_subtract() {
        let mut c = Chip8::new();
        c.v[0] = 1;
        c.v[1] = 3;
        run(&mut c, &[0x8017]);
        assert_eq!((c.v[0], c.v[0xF]), (2, 1));
    }

    #[test]
    fn shifts_follow_quacks() {
        let mut c = Chip8::new();
        c.v[1] = 0x81;
        run(&mut c, &[0x8016]);
        assert_eq!((c.v[0], c.v[0xF]), (0x40, 1));
        c.quacks = Quacks::modern();
        c.v[0] = 0x81;
        run(&mut c, &[0x801E]);
        assert_eq!((c.v[0], c.v[0xF]), (0x02, 1));
    }

    #[test]
    fn set_index() {
        let mut c = Chip8::new();
        run(&mut c, &[0xA300]);
        assert_eq!(c.i, 0x300);
    }

    #[test]
    fn keys() {
        let mut c = Chip8::new();
        c.v[0] = 7;
        run(&mut c, &[0xE09E]);
        assert_eq!(c.pc, 0x200);
        run(&mut c, &[0xE0A1]);
        assert_eq!(c.pc, 0x202);
        run(&mut c, &[0xF10A]);
        assert_eq!(c.pc, 0x200);
        c.keypad.set_key(7, true);
        c.pc = 0x202;
        run(&mut c, &[0xF10A]);
        assert_eq!((c.v[1], c.pc), (0, 0x200));

        c.keypad.set_key(7, false);
        c.pc = 0x202;
        run(&mut c, &[0xF10A]);
        assert_eq!((c.v[1], c.pc), (7, 0x202));
    }

    #[test]
    fn index_font_bcd_and_timers() {
        let mut c = Chip8::new();
        c.v[0] = 156;
        run(&mut c, &[0xA300, 0xF033]);
        assert_eq!(c.memory.read_slice(0x300, 3).unwrap(), [1, 5, 6]);
        run(&mut c, &[0xF01E]);
        assert_eq!(c.i, 0x39C);
        c.v[0] = 10;
        run(&mut c, &[0xF029]);
        assert_eq!(c.i, 0x050 + 50);
        run(&mut c, &[0xF015, 0xF018, 0xF107]);
        assert_eq!(c.v[1], 10);
    }

    #[test]
    fn index_overflow_flag() {
        let mut c = Chip8::new();
        c.quacks = Quacks::modern();
        c.v[0] = 2;
        run(&mut c, &[0xAFFF, 0xF01E]);
        assert_eq!((c.i, c.v[0xF]), (0x1001, 1));
    }

    #[test]
    fn store_and_load_registers() {
        for quacks in [Quacks::vip(), Quacks::modern()] {
            let mut c = Chip8::new();
            c.quacks = quacks;
            (c.v[0], c.v[1]) = (1, 2);
            run(&mut c, &[0xA300, 0xF155]);
            assert_eq!(c.memory.read_slice(0x300, 2).unwrap(), [1, 2]);
            assert_eq!(
                c.i,
                if quacks.load_store_inc_i {
                    0x302
                } else {
                    0x300
                }
            );
            (c.v[0], c.v[1]) = (0, 0);
            run(&mut c, &[0xA300, 0xF165]);
            assert_eq!((c.v[0], c.v[1]), (1, 2));
        }
    }

    #[test]
    fn draw_and_collision() {
        let mut c = Chip8::new();
        c.memory.write(0x300, 0x80).unwrap();
        run(&mut c, &[0xA300, 0xD011]);
        assert!(c.display.get_buff()[0]);
        assert_eq!(c.v[0xF], 0);
        run(&mut c, &[0xD011]);
        assert!(!c.display.get_buff()[0]);
        assert_eq!(c.v[0xF], 1);
    }

    #[test]
    fn custom_opcodes() {
        let mut c = Chip8::new();
        run(&mut c, &[0x0BEE]);
        assert!(c.display.get_buff().iter().all(|&p| p));
        run(&mut c, &[0x00FD]);
        assert!(c.exit);
    }

    #[test]
    fn random_is_masked_and_unknown_is_rejected() {
        let mut c = Chip8::new();
        run(&mut c, &[0xC00F]);
        assert!(c.v[0] <= 0x0F);
        assert_eq!(
            execute(&mut c, 0x5001),
            Err(Chip8Error::UnknownOpcode(0x5001))
        );
    }

    #[test]
    fn clear_screen() {
        let mut c = Chip8::new();
        c.display.fill();
        run(&mut c, &[0x00E0]);
        assert!(c.display.get_buff().iter().all(|&p| !p));
    }

    #[test]
    fn jump() {
        let mut c = Chip8::new();
        run(&mut c, &[0x1ABC]);
        assert_eq!(c.pc, 0xABC);
    }

    #[test]
    fn call_and_return() {
        let mut c = Chip8::new();
        run(&mut c, &[0x2300]);
        assert_eq!(c.pc, 0x300);
        run(&mut c, &[0x00EE]);
        assert_eq!(c.pc, 0x200);
    }

    #[test]
    fn stack_errors() {
        let mut c = Chip8::new();
        assert_eq!(execute(&mut c, 0x00EE), Err(Chip8Error::StackUnderflow));
        run(&mut c, &[0x2300; 16]);
        assert_eq!(execute(&mut c, 0x2300), Err(Chip8Error::StackOverflow));
    }

    #[test]
    fn jump_with_offset() {
        let mut c = Chip8::new();
        (c.v[0], c.v[3]) = (1, 2);
        c.quacks.jump_uses_vx = false;
        run(&mut c, &[0xB300]);
        assert_eq!(c.pc, 0x301);
        c.quacks.jump_uses_vx = true;
        run(&mut c, &[0xB300]);
        assert_eq!(c.pc, 0x302);
    }

    #[test]
    fn skips() {
        // v0 = 5, v1 = 5, v2 = 6
        let cases = [
            (0x3005, true),
            (0x3006, false),
            (0x4006, true),
            (0x4005, false),
            (0x5010, true),
            (0x5020, false),
            (0x9020, true),
            (0x9010, false),
        ];
        for (op, skips) in cases {
            let mut c = Chip8::new();
            (c.v[0], c.v[1], c.v[2]) = (5, 5, 6);
            run(&mut c, &[op]);
            assert_eq!(c.pc, if skips { 0x202 } else { 0x200 }, "{op:04X}");
        }
    }

    #[test]
    fn load_and_add_immediate() {
        let mut c = Chip8::new();
        c.v[0xF] = 7;
        run(&mut c, &[0x60FF, 0x7002]);
        assert_eq!((c.v[0], c.v[0xF]), (1, 7));
    }

    #[test]
    fn copy_and_logic() {
        let cases = [
            (0x8010, 0x0A),
            (0x8011, 0x0E),
            (0x8012, 0x08),
            (0x8013, 0x06),
        ];
        for (op, expected) in cases {
            let mut c = Chip8::new();
            (c.v[0], c.v[1]) = (0x0C, 0x0A);
            run(&mut c, &[op]);
            assert_eq!(c.v[0], expected, "{op:04X}");
        }
    }

    #[test]
    fn add_sets_carry() {
        for (a, b, sum, carry) in [(1, 2, 3, 0), (0xFF, 2, 1, 1)] {
            let mut c = Chip8::new();
            (c.v[0], c.v[1]) = (a, b);
            run(&mut c, &[0x8014]);
            assert_eq!((c.v[0], c.v[0xF]), (sum, carry));
        }
    }

    #[test]
    fn subtract_sets_not_borrow() {
        for (a, b, diff, flag) in [(5, 3, 2, 1), (3, 3, 0, 1), (3, 5, 254, 0)] {
            let mut c = Chip8::new();
            (c.v[0], c.v[1]) = (a, b);
            run(&mut c, &[0x8015]);
            assert_eq!((c.v[0], c.v[0xF]), (diff, flag));
        }
    }

    #[test]
    fn wait_key_halts_while_timers_run() {
        let mut c = Chip8::new();
        c.memory.load_rom(Some(&[0xF1, 0x0A])).unwrap();
        c.timers.set_delay_timer(5);
        c.step().unwrap();
        c.timers.tick();
        c.step().unwrap();
        assert_eq!((c.pc, c.timers.get_delay_timer()), (0x200, 4));
    }

    #[test]
    fn flag_wins_when_vf_is_destination() {
        let mut c = Chip8::new();
        (c.v[0xF], c.v[1]) = (10, 5);
        run(&mut c, &[0x8F14]);
        assert_eq!(c.v[0xF], 0);
    }

    #[test]
    fn index_add_leaves_vf_alone_without_quirk() {
        let mut c = Chip8::new();
        (c.v[0], c.v[0xF]) = (2, 7);
        run(&mut c, &[0xAFFF, 0xF01E]);
        assert_eq!((c.i, c.v[0xF]), (0x1001, 7));
    }

    #[test]
    fn draw_past_memory_is_an_error() {
        let mut c = Chip8::new();
        c.i = 0xFFF;
        assert!(matches!(
            execute(&mut c, 0xD012),
            Err(Chip8Error::Memory(_))
        ));
    }
}
