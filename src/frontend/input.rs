use crate::chip8::keypad::Keypad;
use minifb::{Key, KeyRepeat, Window};

pub enum Action {
    Quit,
    Help,
    TogglePreset,
    ToggleShift,
    ToggleJump,
    ToggleLoadStore,
    ToggleOverflow,
}

const KEY_MAP: [(Key, u8); 16] = [
    (Key::Key1, 0x1),
    (Key::Key2, 0x2),
    (Key::Key3, 0x3),
    (Key::Key4, 0xC),
    (Key::Q, 0x4),
    (Key::W, 0x5),
    (Key::E, 0x6),
    (Key::R, 0xD),
    (Key::A, 0x7),
    (Key::S, 0x8),
    (Key::D, 0x9),
    (Key::F, 0xE),
    (Key::Z, 0xA),
    (Key::X, 0x0),
    (Key::C, 0xB),
    (Key::V, 0xF),
];

const ACTION_MAP: [(Key, Action); 7] = [
    (Key::Escape, Action::Quit),
    (Key::Slash, Action::Help),
    (Key::M, Action::TogglePreset),
    (Key::H, Action::ToggleShift),
    (Key::J, Action::ToggleJump),
    (Key::K, Action::ToggleLoadStore),
    (Key::L, Action::ToggleOverflow),
];

pub fn poll(window: &Window, keypad: &mut Keypad) -> Vec<Action> {
    for &(k, chip8_k) in &KEY_MAP {
        keypad.set_key(chip8_k, window.is_key_down(k));
    }

    let mut actions = Vec::new();
    for (k, act) in ACTION_MAP {
        if window.is_key_pressed(k, KeyRepeat::No) {
            actions.push(act);
        }
    }
    actions
}

//tests :)))
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_cosmac_keypad() {
        use Key::*;
        // host keys in the order of CHIP-8 keys 0x0..=0xF
        let keys = [X, Key1, Key2, Key3, Q, W, E, A, S, D, Z, C, Key4, R, F, V];
        for (chip8_key, key) in keys.into_iter().enumerate() {
            assert!(KEY_MAP.contains(&(key, chip8_key as u8)));
        }
    }

    #[test]
    fn hotkeys_map_to_actions() {
        assert!(matches!(
            ACTION_MAP,
            [
                (Key::Escape, Action::Quit),
                (Key::Slash, Action::Help),
                (Key::M, Action::TogglePreset),
                (Key::H, Action::ToggleShift),
                (Key::J, Action::ToggleJump),
                (Key::K, Action::ToggleLoadStore),
                (Key::L, Action::ToggleOverflow),
            ]
        ));
    }

    #[test]
    fn hotkeys_do_not_clash_with_keypad() {
        for (hotkey, _) in ACTION_MAP {
            assert!(KEY_MAP.iter().all(|&(k, _)| k != hotkey));
        }
    }
}
