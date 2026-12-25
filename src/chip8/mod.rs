pub mod display;
pub mod error;
pub mod keypad;
pub mod memory;
mod opcodes;
pub mod timers;

use display::Display;
use keypad::Keypad;
use memory::Memory;
use timers::Timers;

pub struct Chip8 {
    pub memory: Memory,
    pub display: Display,
    pub keypad: Keypad,
    pub timers: Timers,
    v: [u8; 16],
    i: u16,
    pc: u16,
    stack: Vec<u16>,
}
