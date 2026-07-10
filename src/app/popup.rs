use crate::app::AppAction;
use ratatui::style::Color;

pub enum PopupKind {
    Info,
    Success,
    Warning,
    Error,
}

impl PopupKind {
    pub fn title_and_color(&self) -> (&str, Color) {
        match self {
            Self::Info => ("Information", Color::White),
            Self::Success => ("Success", Color::Green),
            Self::Warning => ("Warning", Color::Yellow),
            Self::Error => ("Error", Color::Red),
        }
    }
}

pub struct Popup {
    pub kind: PopupKind,
    pub message: String,
    pub action: Option<AppAction>,
}
