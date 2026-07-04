pub mod state;

use crate::{app::App, prelude::*};

pub enum Screen {
    Mnemonic,
    Passphrase,
    Derivation,
    Result,
}
pub enum AddressType {
    P2PKH,
    P2SH,
    P2WPKH,
    P2TR,
}

pub fn render(_frame: &mut Frame, app: &mut App) {
    match &app.import.screen {
        _ => {}
    }
}

pub fn key(key: KeyEvent, app: &mut App) {}
