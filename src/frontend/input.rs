use crate::chip8::keypad::Keypad;
use minifb::Window;

pub enum Action {
    Quit,
    Help,
    TogglePreset,
    ToggleShift,
    ToggleJump,
    ToggleLoadStore,
    ToggleOverflow,
}

pub fn poll(_window: &Window, _keypad: &mut Keypad) -> Vec<Action> {
    Vec::new()
}
