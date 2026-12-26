use chip8::Chip8;

pub fn execute(cpu: &mut Chip8, instruction: u16) -> Result<(), Chip8Error> {
    let n1 = instruction >> 12;
    let x = (instruction >> 8) & 0xF;
    let y = (instruction >> 4) & 0xF;
    let n = instruction & 0xF;
    let nn = instruction & 0xFF;
    let nnn = instruction & 0xFFF;

    match (n1, x, y, n) {
        (0x8, _, _, 0x6) => shift(cpu, x as usize, y as usize, false),
        (0x8, _, _, 0xE) => shift(cpu, x as usize, y as usize, true),
        (0x8, _, _, 0x7) => subtract(cpu, x as usize, y as usize, false),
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
        (0xF, _, 0x0, 0xA) => {
            if let Some(key) = cpu.keypad.get_pressed_key() {
                cpu.v[x] = key;
            } else {
                cpu.pc -= 2;
            }
        }
        (0xF, _, 0x0, 0x7) => cpu.v[x] = cpu.timers.get_delay_timer(),
        (0xF, _, 0x1, 0x5) => cpu.timers.set_delay_timer(cpu.v[x]),
        (0xF, _, 0x1, 0x8) => cpu.timers.set_sound_timer(cpu.v[x]),
        (0xF, _, 0x1, 0xE) => {
            if cpu.quack.add_i_overflow {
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
            if cpu.quack.memory_increments_i {
                cpu.i += (x as u16) + 1;
            }
        }
        (0xF, _, 0x6, 0x5) => {
            for i in 0..=x {
                cpu.v[i] = cpu.memory.read(cpu.i + i as u16)?;
            }
            if cpu.quack.memory_increments_i {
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
    if cpu.quack.shift_uses_vy {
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
