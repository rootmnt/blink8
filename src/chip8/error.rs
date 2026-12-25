#[derive(Debug, PartialEq)]
pub enum MemoryError {
    RomTooLarge,
    FontTooLarge,
    BadAddress,
}
