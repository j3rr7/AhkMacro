use enigo::Key;

pub fn map_str_to_key(s: &str) -> Option<Key> {
    match s {
        // Modifiers
        "ControlLeft" | "ControlRight" | "Control" => Some(Key::Control),
        "ShiftLeft" | "ShiftRight" | "Shift" => Some(Key::Shift),
        "Alt" | "AltGr" => Some(Key::Alt),
        "MetaLeft" | "MetaRight" | "Meta" => Some(Key::Meta),
        
        // Navigation & Action
        "Tab" => Some(Key::Tab),
        "Return" => Some(Key::Return),
        "Escape" => Some(Key::Escape),
        "Space" => Some(Key::Space),
        "Backspace" => Some(Key::Backspace),
        "Delete" => Some(Key::Delete),
        "Insert" => Some(Key::Insert),
        "Home" => Some(Key::Home),
        "End" => Some(Key::End),
        "PageUp" => Some(Key::PageUp),
        "PageDown" => Some(Key::PageDown),
        "UpArrow" => Some(Key::UpArrow),
        "DownArrow" => Some(Key::DownArrow),
        "LeftArrow" => Some(Key::LeftArrow),
        "RightArrow" => Some(Key::RightArrow),
        
        // F-Keys
        "F1" => Some(Key::F1), "F2" => Some(Key::F2), "F3" => Some(Key::F3),
        "F4" => Some(Key::F4), "F5" => Some(Key::F5), "F6" => Some(Key::F6),
        "F7" => Some(Key::F7), "F8" => Some(Key::F8), "F9" => Some(Key::F9),
        "F10" => Some(Key::F10), "F11" => Some(Key::F11), "F12" => Some(Key::F12),

        // Symbols/Punctuation (rdev format)
        "SemiColon" => Some(Key::Unicode(';')),
        "Equal" => Some(Key::Unicode('=')),
        "Comma" => Some(Key::Unicode(',')),
        "Minus" => Some(Key::Unicode('-')),
        "Dot" => Some(Key::Unicode('.')),
        "Slash" => Some(Key::Unicode('/')),
        "BackQuote" => Some(Key::Unicode('`')),
        "LeftBracket" => Some(Key::Unicode('[')),
        "BackSlash" => Some(Key::Unicode('\\')),
        "RightBracket" => Some(Key::Unicode(']')),
        "Quote" => Some(Key::Unicode('\'')),

        // Alphanumeric
        s if s.starts_with("Key") => {
            s.get(3..).and_then(|c| c.chars().next()).map(|c| Key::Unicode(c.to_ascii_lowercase()))
        },
        // Keypad/Numpad
        s if s.starts_with("Kp") => {
            match s {
                "KpPlus" => Some(Key::Unicode('+')),
                "KpMinus" => Some(Key::Unicode('-')),
                "KpMultiply" => Some(Key::Unicode('*')),
                "KpDivide" => Some(Key::Unicode('/')),
                "KpEnter" => Some(Key::Return),
                _ => s.get(2..).and_then(|c| c.chars().next()).map(Key::Unicode)
            }
        }
        
        _ => None,
    }
}
