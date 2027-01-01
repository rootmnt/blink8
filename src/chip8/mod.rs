pub mod display;
pub mod error;
pub mod keypad;
pub mod memory;
mod opcodes;
pub mod timers;

use display::Display;
use error::Chip8Error;
use keypad::Keypad;
use memory::Memory;
use timers::Timers;

#[derive(Debug, Clone, Copy)]
pub struct Quacks {
    pub shift_uses_vy: bool,    // true = COSMAC VIP (8XY6/8XYE), false = modern
    pub jump_uses_vx: bool,     // false = BNNN (VIP), true = BXNN (modern)
    pub load_store_inc_i: bool, // true = VIP (I += x + 1), false = modern
    pub add_i_overflow: bool,   // false = VIP, true = Amiga (Spacefight 2091!)
}

impl Quacks {
    pub fn vip() -> Self {
        Self {
            shift_uses_vy: true,
            jump_uses_vx: false,
            load_store_inc_i: true,
            add_i_overflow: false,
        }
    }

    pub fn modern() -> Self {
        Self {
            shift_uses_vy: false,
            jump_uses_vx: true,
            load_store_inc_i: false,
            add_i_overflow: true,
        }
    }
}

impl Default for Quacks {
    fn default() -> Self {
        Self::vip()
    }
}

pub struct Chip8 {
    pub memory: Memory,
    pub display: Display,
    pub keypad: Keypad,
    pub timers: Timers,
    pub quacks: Quacks,
    pub exit: bool,
    waiting_key: Option<u8>,
    v: [u8; 16],
    i: u16,
    pc: u16,
    stack: Vec<u16>,
}

impl Chip8 {
    pub fn new() -> Self {
        Self {
            memory: Memory::new(),
            display: Display::new(),
            keypad: Keypad::new(),
            timers: Timers::new(),
            quacks: Quacks::vip(),
            exit: false,
            waiting_key: None,
            v: [0; 16],
            i: 0,
            pc: 0x200,
            stack: Vec::new(),
        }
    }

    pub fn step(&mut self) -> Result<(), Chip8Error> {
        let bytes = self.memory.read_slice(self.pc, 2)?;
        self.pc += 2;
        let inst = u16::from_be_bytes([bytes[0], bytes[1]]);
        opcodes::execute(self, inst)
    }
}

impl Default for Chip8 {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_fetches_and_executes() {
        let mut c = Chip8::new();
        c.memory.load_rom(Some(&[0x6A, 0x05])).unwrap();
        c.step().unwrap();
        assert_eq!((c.v[0xA], c.pc), (5, 0x202));
    }

    #[test]
    fn step_reports_errors() {
        let mut c = Chip8::new();
        c.memory.load_rom(Some(&[0xFF, 0xFF])).unwrap();
        assert_eq!(c.step(), Err(Chip8Error::UnknownOpcode(0xFFFF)));
        c.pc = 0xFFF;
        assert!(matches!(c.step(), Err(Chip8Error::Memory(_))));
    }
}
