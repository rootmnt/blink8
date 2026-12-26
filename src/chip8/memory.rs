use super::error::MemoryError;
const DEFAULT_ROM: &[u8] = include_bytes!("../../roms/rom.ch8");
const DEFAULT_FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

pub const FONT_ADDR: usize = 0x050;
pub const ROM_ADDR: usize = 0x200;

pub struct Memory {
    mem: [u8; 4096],
}

impl Memory {
    pub fn new() -> Self {
        let mut mem = [0; 4096];
        mem[FONT_ADDR..FONT_ADDR + DEFAULT_FONT.len()].copy_from_slice(&DEFAULT_FONT);
        Self { mem }
    }

    pub fn load_font(&mut self, font: Option<&[u8]>) -> Result<(), MemoryError> {
        let f = font.unwrap_or(&DEFAULT_FONT);
        self.mem[..0x200]
            .get_mut(FONT_ADDR..FONT_ADDR + f.len())
            .ok_or(MemoryError::FontTooLarge)?
            .copy_from_slice(f);
        Ok(())
    }

    pub fn load_rom(&mut self, rom: Option<&[u8]>) -> Result<(), MemoryError> {
        let rom = rom.unwrap_or(&DEFAULT_ROM);
        self.mem
            .get_mut(ROM_ADDR..ROM_ADDR + rom.len())
            .ok_or(MemoryError::RomTooLarge)?
            .copy_from_slice(rom);
        Ok(())
    }

    pub fn read(&self, addr: u16) -> Result<u8, MemoryError> {
        self.mem
            .get(addr as usize)
            .copied()
            .ok_or(MemoryError::BadAddress)
    }

    pub fn read_slice(&self, addr: u16, len: usize) -> Result<&[u8], MemoryError> {
        self.mem
            .get(addr as usize..addr as usize + len)
            .ok_or(MemoryError::BadAddress)
    }

    pub fn write(&mut self, addr: u16, val: u8) -> Result<(), MemoryError> {
        *self
            .mem
            .get_mut(addr as usize)
            .ok_or(MemoryError::BadAddress)? = val;
        Ok(())
    }

    pub fn font_addr(&self, digit: u8) -> u16 {
        FONT_ADDR as u16 + u16::from(digit & 0x0F) * 5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_loads_font() {
        let m = Memory::new();
        assert_eq!(m.read(FONT_ADDR as u16), Ok(DEFAULT_FONT[0]));
    }

    #[test]
    fn rom_loads_at_0x200() {
        let mut m = Memory::new();
        m.load_rom(Some(&[0xAB, 0xCD])).unwrap();
        assert_eq!(m.read(0x200), Ok(0xAB));
        assert_eq!(m.read(0x201), Ok(0xCD));
    }

    #[test]
    fn no_rom_loads_default() {
        let mut m = Memory::new();
        m.load_rom(None).unwrap();
        assert_eq!(m.read(0x200), Ok(DEFAULT_ROM[0]));
    }

    #[test]
    fn rom_size_limit() {
        let mut m = Memory::new();
        assert_eq!(m.load_rom(Some(&[0; 3584])), Ok(()));
        assert_eq!(m.load_rom(Some(&[0; 3585])), Err(MemoryError::RomTooLarge));
    }

    #[test]
    fn font_addr_uses_low_nibble() {
        let m = Memory::new();
        assert_eq!(m.font_addr(0x0), 0x050);
        assert_eq!(m.font_addr(0x1F), 0x050 + 15 * 5);
    }

    #[test]
    fn read_slice_bounds() {
        let m = Memory::new();
        assert_eq!(m.read_slice(0xFFE, 2).map(|s| s.len()), Ok(2));
        assert_eq!(m.read_slice(0xFFF, 2), Err(MemoryError::BadAddress));
    }

    #[test]
    fn font_too_large() {
        let mut m = Memory::new();
        let font = [0; 0x200];
        assert_eq!(m.load_font(Some(&font)), Err(MemoryError::FontTooLarge));
    }

    #[test]
    fn read_and_write_bounds() {
        let mut m = Memory::new();
        m.write(0xFFF, 7).unwrap();
        assert_eq!(m.read(0xFFF), Ok(7));
        assert_eq!(m.read(0x1000), Err(MemoryError::BadAddress));
        assert_eq!(m.write(0x1000, 7), Err(MemoryError::BadAddress));
    }
}
