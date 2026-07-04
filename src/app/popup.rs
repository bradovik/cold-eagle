use crate::app::{AppAction, popup};
pub enum PopupKind {
    Info,
    Success,
    Warning,
    Error,
}
pub struct Popup {
    pub kind: PopupKind,
    pub message: String,
    pub action: Option<AppAction>,
}

pub fn copied() -> Option<Popup> {
    Some(Popup {
        kind: PopupKind::Success,
        message: String::from("Copied to clipboard!"),
        action: None,
    })
}

pub fn leave_with_warning(action: AppAction) -> Option<Popup> {
    Some(Popup {
        kind: popup::PopupKind::Warning,
        message: String::from("Data loss if you back. Proceed?"),
        action: Some(action),
    })
}

pub fn quit() -> Option<Popup> {
    Some(Popup {
        kind: PopupKind::Info,
        message: String::from("Do you want to leave the program?"),
        action: Some(AppAction::Quit),
    })
}
