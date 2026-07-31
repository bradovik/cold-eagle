use crate::{prelude::*, screens::import::ImportScreen, wallet::Wallet};

pub struct ImportState {
    pub screen: ImportScreen,
    pub navigation: &'static [&'static str],

    pub secret_focused: bool,
    pub secret: TextArea<'static>,

    pub wallet: Option<Wallet>,
    pub entropy: ListState,
    pub passphrase: TextArea<'static>,
    pub editing_passphrase: bool,
}
impl ImportState {
    pub fn new() -> Self {
        Self {
            screen: ImportScreen::Secret,
            navigation: &["Import", "Passphrase"],
            secret_focused: false,
            secret: TextArea::default(),
            entropy: ListState::default().with_selected(Some(0)),
            passphrase: TextArea::default(),
            editing_passphrase: false,
            wallet: None,
        }
    }
}
