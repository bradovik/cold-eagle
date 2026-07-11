pub mod language;
pub mod passphrase;
pub mod result;
pub mod state;
pub mod words;

use crate::{app::App, helpers, prelude::*};

pub enum GenerateScreen {
    Words,
    Language,
    Passphrase,
    Result(result::Screen),
}

pub fn render(frame: &mut Frame, app: &mut App) {
    match &app.generate.screen {
        GenerateScreen::Words => words::render(app, frame),
        GenerateScreen::Language => language::render(app, frame),
        GenerateScreen::Passphrase => passphrase::render(app, frame),
        GenerateScreen::Result(_) => result::render(app, frame),
    }
}

pub fn key(app: &mut App, key: KeyEvent) {
    let key_code = helpers::normalize(key.code);

    match &app.generate.screen {
        GenerateScreen::Words => words::key(key_code, app),
        GenerateScreen::Language => language::key(key_code, app),
        GenerateScreen::Passphrase => passphrase::key(key, app),
        GenerateScreen::Result(_) => result::key(key_code, app),
    }
}

pub fn mouse(app: &mut App, mouse: MouseEvent) {
    if let Some(screen) = result::Screen::ALL.get(app.generate.screens_buttons.focus) {
        match screen {
            result::Screen::Secrets => result::secrets::mouse(mouse.kind, app),
            result::Screen::Addresses => result::addresses::mouse(mouse.kind, app),
        }
    }
}
