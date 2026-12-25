pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 32;

pub struct Display {
    buff: [bool; WIDTH * HEIGHT],
}

impl Display {
    pub fn new() -> Self {
        Self {
            buff: [false; WIDTH * HEIGHT],
        }
    }

    pub fn fill(&mut self) {
        //flashu-banguh
        self.buff.fill(true);
    }

    pub fn clear(&mut self) {
        self.buff.fill(false);
    }

    pub fn get_buff(&self) -> &[bool; WIDTH * HEIGHT] {
        &self.buff
    }

    pub fn draw_sprite(&mut self, x: usize, y: usize, sprite: &[u8]) -> bool {
        let start_x = x % WIDTH;
        let start_y = y % HEIGHT;

        let mut collision = false;

        for (row, &byte) in sprite.iter().enumerate() {
            let py = start_y + row;
            if py >= HEIGHT {
                break;
            }
            for col in 0..8 {
                let px = start_x + col;
                if px >= WIDTH {
                    break;
                }
                let bit = (byte >> (7 - col)) & 1;
                if bit == 1 {
                    let index = py * WIDTH + px;
                    if self.buff[index] {
                        collision = true;
                    }
                    self.buff[index] ^= true;
                }
            }
        }
        collision
    }
}

//tests :)))
#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(d: &Display, x: usize, y: usize) -> bool {
        d.get_buff()[y * WIDTH + x]
    }

    fn lit(d: &Display) -> usize {
        d.get_buff().iter().filter(|&&p| p).count()
    }

    #[test]
    fn new_display_is_blank() {
        assert_eq!(lit(&Display::new()), 0);
    }

    #[test]
    fn fill_and_clear() {
        let mut d = Display::new();
        d.fill();
        assert_eq!(lit(&d), WIDTH * HEIGHT);
        d.clear();
        assert_eq!(lit(&d), 0);
    }

    #[test]
    fn draws_msb_first_across_rows() {
        let mut d = Display::new();
        assert!(!d.draw_sprite(2, 3, &[0b1000_0001, 0b0100_0000]));
        assert!(pixel(&d, 2, 3));
        assert!(pixel(&d, 9, 3));
        assert!(pixel(&d, 3, 4));
        assert_eq!(lit(&d), 3);
    }

    #[test]
    fn redraw_erases_and_reports_collision() {
        let mut d = Display::new();
        d.draw_sprite(0, 0, &[0xFF]);
        assert!(d.draw_sprite(0, 0, &[0xFF]));
        assert_eq!(lit(&d), 0);
    }

    #[test]
    fn zero_bits_leave_pixels_alone() {
        let mut d = Display::new();
        d.draw_sprite(0, 0, &[0xF0]);
        assert!(!d.draw_sprite(0, 0, &[0x0F]));
        assert_eq!(lit(&d), 8);
    }

    #[test]
    fn start_position_wraps() {
        let mut d = Display::new();
        d.draw_sprite(WIDTH + 1, HEIGHT + 2, &[0x80]);
        assert!(pixel(&d, 1, 2));
        assert_eq!(lit(&d), 1);
    }

    #[test]
    fn clips_at_right_edge() {
        let mut d = Display::new();
        d.draw_sprite(WIDTH - 4, 0, &[0xFF]);
        assert_eq!(lit(&d), 4);
        assert!((WIDTH - 4..WIDTH).all(|x| pixel(&d, x, 0)));
    }

    #[test]
    fn clips_at_bottom_edge() {
        let mut d = Display::new();
        d.draw_sprite(0, HEIGHT - 1, &[0x80, 0x80]);
        assert!(pixel(&d, 0, HEIGHT - 1));
        assert!(!pixel(&d, 0, 0));
        assert_eq!(lit(&d), 1);
    }
}
