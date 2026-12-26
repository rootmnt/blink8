#[derive(Debug, PartialEq)]
pub enum Chip8Error {
    Memory(MemoryError),
    UnknownOpcode(u16),
    StackUnderflow,
    StackOverflow,
}

impl From<MemoryError> for Chip8Error {
    fn from(e: MemoryError) -> Self {
        Chip8Error::Memory(e)
    }
}

#[derive(Debug, PartialEq)]
pub enum MemoryError {
    RomTooLarge,
    FontTooLarge,
    BadAddress,
}
