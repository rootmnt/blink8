#[derive(Default)]
pub struct Timers {
    delay: u8,
    sound: u8,
}

impl Timers {
    pub fn new() -> Self {
        Self { delay: 0, sound: 0 }
    }

    pub fn tick(&mut self) {
        self.delay = self.delay.saturating_sub(1);
        self.sound = self.sound.saturating_sub(1);
    }

    pub fn get_delay_timer(&self) -> u8 {
        self.delay
    }

    pub fn set_delay_timer(&mut self, value: u8) {
        self.delay = value;
    }

    pub fn set_sound_timer(&mut self, value: u8) {
        self.sound = value;
    }

    pub fn is_beeping(&self) -> bool {
        self.sound > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_zero_and_silent() {
        let t = Timers::new();
        assert_eq!(t.get_delay_timer(), 0);
        assert!(!t.is_beeping());
    }

    #[test]
    fn ticks_down_and_stops_at_zero() {
        let mut t = Timers::new();
        t.set_delay_timer(1);
        t.set_sound_timer(2);
        t.tick();
        assert_eq!(t.get_delay_timer(), 0);
        assert!(t.is_beeping());
        t.tick();
        t.tick();
        assert_eq!(t.get_delay_timer(), 0);
        assert!(!t.is_beeping());
    }
}
