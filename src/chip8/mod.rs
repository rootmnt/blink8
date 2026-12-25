mod display;
mod error;
mod keypad;
mod memory;
mod opcodes;
mod timers;

pub struct Chip8 {
    pub memory: Memory,
    pub display: Display,
    pub keypad: Keypad,
    pub timers: Timers,
    v: [u8; 16],
    i: u16,
    pc: u16,
    stack: [u16; 16],
}
