pub struct Keypad {
    keys: [bool; 16],
}

impl Keypad {
    pub fn new() -> Self {
        Self { keys: [false; 16] }
    }

    pub fn set_key(&mut self, key: u8, pressed: bool) {
        if key < 16 {
            self.keys[key as usize] = pressed;
        }
    }

    pub fn is_pressed(&self, key: u8) -> bool {
        self.keys[(key & 0x0F) as usize]
    }

    pub fn get_pressed_key(&self) -> Option<u8> {
        self.keys
            .iter()
            .position(|&pressed| pressed)
            .map(|i| i as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_and_release() {
        let mut k = Keypad::new();
        assert_eq!(k.get_pressed_key(), None);
        k.set_key(0xA, true);
        assert!(k.is_pressed(0xA));
        assert_eq!(k.get_pressed_key(), Some(0xA));
        k.set_key(0xA, false);
        assert!(!k.is_pressed(0xA));
    }

    #[test]
    fn out_of_range_keys() {
        let mut k = Keypad::new();
        k.set_key(16, true);
        assert_eq!(k.get_pressed_key(), None);
        k.set_key(1, true);
        assert!(k.is_pressed(0x11));
    }
}
