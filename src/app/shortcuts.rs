use crate::model::{KeyBinding, ShortcutAction, ShortcutSettings};
use eframe::egui::{self, Key};

/// Konversi nama string tombol ke `egui::Key` tanpa alokasi heap.
pub fn name_to_egui_key(name: &str) -> Option<Key> {
    if name.len() == 1 {
        return match name.as_bytes()[0].to_ascii_uppercase() {
            b'A' => Some(Key::A),
            b'B' => Some(Key::B),
            b'C' => Some(Key::C),
            b'D' => Some(Key::D),
            b'E' => Some(Key::E),
            b'F' => Some(Key::F),
            b'G' => Some(Key::G),
            b'H' => Some(Key::H),
            b'I' => Some(Key::I),
            b'J' => Some(Key::J),
            b'K' => Some(Key::K),
            b'L' => Some(Key::L),
            b'M' => Some(Key::M),
            b'N' => Some(Key::N),
            b'O' => Some(Key::O),
            b'P' => Some(Key::P),
            b'Q' => Some(Key::Q),
            b'R' => Some(Key::R),
            b'S' => Some(Key::S),
            b'T' => Some(Key::T),
            b'U' => Some(Key::U),
            b'V' => Some(Key::V),
            b'W' => Some(Key::W),
            b'X' => Some(Key::X),
            b'Y' => Some(Key::Y),
            b'Z' => Some(Key::Z),
            b'0' => Some(Key::Num0),
            b'1' => Some(Key::Num1),
            b'2' => Some(Key::Num2),
            b'3' => Some(Key::Num3),
            b'4' => Some(Key::Num4),
            b'5' => Some(Key::Num5),
            b'6' => Some(Key::Num6),
            b'7' => Some(Key::Num7),
            b'8' => Some(Key::Num8),
            b'9' => Some(Key::Num9),
            _ => None,
        };
    }

    const TABLE: &[(&str, Key)] = &[
        ("NUM0", Key::Num0),
        ("NUM1", Key::Num1),
        ("NUM2", Key::Num2),
        ("NUM3", Key::Num3),
        ("NUM4", Key::Num4),
        ("NUM5", Key::Num5),
        ("NUM6", Key::Num6),
        ("NUM7", Key::Num7),
        ("NUM8", Key::Num8),
        ("NUM9", Key::Num9),
        ("F1", Key::F1),
        ("F2", Key::F2),
        ("F3", Key::F3),
        ("F4", Key::F4),
        ("F5", Key::F5),
        ("F6", Key::F6),
        ("F7", Key::F7),
        ("F8", Key::F8),
        ("F9", Key::F9),
        ("F10", Key::F10),
        ("F11", Key::F11),
        ("F12", Key::F12),
        ("DELETE", Key::Delete),
        ("DEL", Key::Delete),
        ("BACKSPACE", Key::Backspace),
        ("SPACE", Key::Space),
        ("ENTER", Key::Enter),
        ("TAB", Key::Tab),
        ("DOWN", Key::ArrowDown),
        ("ARROWDOWN", Key::ArrowDown),
        ("LEFT", Key::ArrowLeft),
        ("ARROWLEFT", Key::ArrowLeft),
        ("RIGHT", Key::ArrowRight),
        ("ARROWRIGHT", Key::ArrowRight),
        ("UP", Key::ArrowUp),
        ("ARROWUP", Key::ArrowUp),
        ("PAGEUP", Key::PageUp),
        ("PAGEDOWN", Key::PageDown),
        ("HOME", Key::Home),
        ("END", Key::End),
        ("INSERT", Key::Insert),
    ];

    TABLE
        .iter()
        .find(|(k, _)| name.eq_ignore_ascii_case(k))
        .map(|(_, key)| *key)
}

/// Konversi `egui::Key` ke representasi nama string yang seragam.
pub fn egui_key_to_name(key: Key) -> Option<&'static str> {
    match key {
        Key::A => Some("A"),
        Key::B => Some("B"),
        Key::C => Some("C"),
        Key::D => Some("D"),
        Key::E => Some("E"),
        Key::F => Some("F"),
        Key::G => Some("G"),
        Key::H => Some("H"),
        Key::I => Some("I"),
        Key::J => Some("J"),
        Key::K => Some("K"),
        Key::L => Some("L"),
        Key::M => Some("M"),
        Key::N => Some("N"),
        Key::O => Some("O"),
        Key::P => Some("P"),
        Key::Q => Some("Q"),
        Key::R => Some("R"),
        Key::S => Some("S"),
        Key::T => Some("T"),
        Key::U => Some("U"),
        Key::V => Some("V"),
        Key::W => Some("W"),
        Key::X => Some("X"),
        Key::Y => Some("Y"),
        Key::Z => Some("Z"),
        Key::Num0 => Some("0"),
        Key::Num1 => Some("1"),
        Key::Num2 => Some("2"),
        Key::Num3 => Some("3"),
        Key::Num4 => Some("4"),
        Key::Num5 => Some("5"),
        Key::Num6 => Some("6"),
        Key::Num7 => Some("7"),
        Key::Num8 => Some("8"),
        Key::Num9 => Some("9"),
        Key::F1 => Some("F1"),
        Key::F2 => Some("F2"),
        Key::F3 => Some("F3"),
        Key::F4 => Some("F4"),
        Key::F5 => Some("F5"),
        Key::F6 => Some("F6"),
        Key::F7 => Some("F7"),
        Key::F8 => Some("F8"),
        Key::F9 => Some("F9"),
        Key::F10 => Some("F10"),
        Key::F11 => Some("F11"),
        Key::F12 => Some("F12"),
        Key::Delete => Some("Delete"),
        Key::Backspace => Some("Backspace"),
        Key::Space => Some("Space"),
        Key::Enter => Some("Enter"),
        Key::Tab => Some("Tab"),
        Key::ArrowDown => Some("Down"),
        Key::ArrowLeft => Some("Left"),
        Key::ArrowRight => Some("Right"),
        Key::ArrowUp => Some("Up"),
        Key::PageUp => Some("PageUp"),
        Key::PageDown => Some("PageDown"),
        Key::Home => Some("Home"),
        Key::End => Some("End"),
        Key::Insert => Some("Insert"),
        _ => None,
    }
}

/// Memeriksa apakah suatu aksi dipicu berdasarkan konfigurasi shortcut aktif dan input frame egui.
pub fn is_action_triggered(
    action: ShortcutAction,
    settings: &ShortcutSettings,
    input: &egui::InputState,
) -> bool {
    let binding = settings.get(action);
    let Some(target_key) = name_to_egui_key(&binding.key) else {
        return false;
    };

    if !input.key_pressed(target_key) {
        return false;
    }

    let is_ctrl = input.modifiers.command || input.modifiers.ctrl;
    let is_alt = input.modifiers.alt;
    let is_shift = input.modifiers.shift;

    binding.ctrl == is_ctrl && binding.alt == is_alt && binding.shift == is_shift
}

/// Mendeteksi penekanan tombol baru saat pengguna dalam mode rebinding keyboard shortcut.
pub fn capture_rebinding_key(input: &egui::InputState) -> Option<KeyBinding> {
    for event in &input.raw.events {
        if let egui::Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } = event
        {
            // Abaikan tombol escape (digunakan untuk pembatalan)
            if *key == Key::Escape {
                continue;
            }

            if let Some(name) = egui_key_to_name(*key) {
                let is_ctrl = modifiers.command || modifiers.ctrl;
                return Some(KeyBinding::new(
                    name,
                    is_ctrl,
                    modifiers.alt,
                    modifiers.shift,
                ));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_name_and_egui_key_bidirectional() {
        assert_eq!(name_to_egui_key("P"), Some(Key::P));
        assert_eq!(name_to_egui_key("delete"), Some(Key::Delete));
        assert_eq!(name_to_egui_key("F6"), Some(Key::F6));
        assert_eq!(name_to_egui_key("0"), Some(Key::Num0));
        assert_eq!(name_to_egui_key("unknown_key_xyz"), None);

        assert_eq!(egui_key_to_name(Key::P), Some("P"));
        assert_eq!(egui_key_to_name(Key::Delete), Some("Delete"));
        assert_eq!(egui_key_to_name(Key::F6), Some("F6"));
        assert_eq!(egui_key_to_name(Key::Num0), Some("0"));
    }
}
