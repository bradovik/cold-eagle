use crate::prelude::*;

pub enum Screen {
    EnterMnemonic,
    EnterPassphrase,
    SelectDerivation,
    ShowAddresses,
}
pub enum AddressType {
    P2PKH,
    P2SH,
    P2WPKH,
    P2TR,
}

const _TABS: &[&str] = &[""];

/* { Events } */

pub fn render(_frame: &mut Frame, app: &mut App) {
    match &app.import.screen {
        _ => {}
    }
}

//pub fn key(app: &mut App, key: KeyEvent) {}
