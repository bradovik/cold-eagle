pub mod mnemonic;
pub mod state;

use crate::{app::App, prelude::*};

pub enum ImportScreen {
    Secret,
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

pub fn render(frame: &mut Frame, app: &mut App) {
    match &app.import.screen {
        ImportScreen::Secret => mnemonic::render(app, frame),
        _ => {}
    }
}

pub fn key(key: KeyEvent, app: &mut App) {
    match &app.import.screen {
        ImportScreen::Secret => mnemonic::key(key, app),
        _ => {}
    }
}

pub fn mouse(mouse: MouseEvent, _app: &mut App) {
    match mouse.kind {
        _ => {}
    }
}
