use crate::{flows::import, interface::patterns, prelude::*, wallet::Wallet};

pub struct ImportState {
    pub screen: import::Screen,
    pub wallet: Option<Wallet>,
    pub mnemonic: TextArea<'static>,
    pub entropy: ListState,
    pub passphrase: TextArea<'static>,
    pub editing_passphrase: bool,
}
impl ImportState {
    pub fn new() -> Self {
        Self {
            screen: import::Screen::Mnemonic,
            wallet: None,
            mnemonic: TextArea::default(),
            entropy: patterns::list_state(),
            passphrase: TextArea::default(),
            editing_passphrase: false,
        }
    }
}
