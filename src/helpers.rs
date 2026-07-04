use crate::prelude::*;

pub fn normalize(key_code: KeyCode) -> KeyCode {
    match key_code {
        KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
        other => other,
    }
}
