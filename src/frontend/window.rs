use crate::chip8::display::{Display, HEIGHT, WIDTH};
use minifb::{Window, WindowOptions};

const DEFAULT_SCALE: usize = 30;
const DEFAULT_FG: u32 = 0x00FFFFFF;
const DEFAULT_BG: u32 = 0x00000000;

pub struct Screen {
    window: Window,
    buff: Vec<u32>,
    scale: usize,
    fg: u32,
    bg: u32,
}

impl Screen {
    pub fn new(scale: usize, fg: u32, bg: u32) -> Self {
        let width = scale * WIDTH;
        let height = scale * HEIGHT;

        Self {
            window: Window::new(
                "CHIP8_SCREEN",
                width,
                height,
                WindowOptions {
                    resize: true,
                    ..WindowOptions::default()
                },
            )
            .expect("unable to open window"),
            buff: vec![bg; width * height],
            scale,
            fg,
            bg,
        }
    }

    pub fn is_open(&self) -> bool {
        self.window.is_open()
    }

    pub fn window(&self) -> &Window {
        &self.window
    }

    pub fn draw(&mut self, display: &Display) {
        let width = WIDTH * self.scale;
        let height = HEIGHT * self.scale;
        let buff = display.get_buff();

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let colour = if buff[y * WIDTH + x] {
                    self.fg
                } else {
                    self.bg
                };
                for px_y in 0..self.scale {
                    for px_x in 0..self.scale {
                        let sx = x * self.scale + px_x;
                        let sy = y * self.scale + px_y;
                        self.buff[sy * width + sx] = colour;
                    }
                }
            }
        }
        self.window
            .update_with_buffer(&self.buff, width, height)
            .expect("unable to update window");
    }
}

impl Default for Screen {
    fn default() -> Self {
        Self::new(DEFAULT_SCALE, DEFAULT_FG, DEFAULT_BG)
    }
}
