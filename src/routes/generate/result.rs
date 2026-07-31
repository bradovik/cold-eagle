pub mod addresses;
pub mod secrets;

use ratatui::widgets::TableState;

use crate::{
    app::App,
    interface::{
        buttons,
        buttons::{Button, ButtonsState},
        popups::{self, Popup},
        scroll::ScrollState,
        style,
    },
    prelude::*,
    wallet::Derivation,
};

#[derive(Copy, Clone, PartialEq)]
pub enum SecretsFocus {
    Mnemonic,
    Passphrase,
    BIP32RootKey,
    ExtendedPrivKey,
    ExtendedPubKey,
    Seed,
    FilteredEntropy,
    RawBinary,
    Fingerprint,
    Checksum,
}
impl SecretsFocus {
    const ALL: &'static [SecretsFocus] = &[
        Self::Mnemonic,
        Self::Passphrase,
        Self::BIP32RootKey,
        Self::ExtendedPrivKey,
        Self::ExtendedPubKey,
        Self::Seed,
        Self::FilteredEntropy,
        Self::RawBinary,
        Self::Fingerprint,
        Self::Checksum,
    ];

    pub fn selected(&self) -> usize {
        Self::ALL.iter().position(|e| e == self).unwrap_or(0)
    }
    pub fn previous(&self) -> Self {
        Self::ALL[(self.selected() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
    pub fn next(&self) -> Self {
        Self::ALL[(self.selected() + 1) % Self::ALL.len()]
    }
}

pub struct SecretsPage {
    pub scroll: ScrollState,
    pub focus: SecretsFocus,
    pub focused: bool,
}

pub struct AddressesPage {
    pub page_index: u32,
    pub table: TableState,
    pub focused: bool,
    pub focused_scroll: ScrollState,
}

pub struct ResultScreen {
    pub derivation: ButtonsState,
    pub pages: ButtonsState,
    pub secrets_page: SecretsPage,
    pub addresses_page: AddressesPage,
}
impl ResultScreen {
    pub fn new() -> Self {
        Self {
            derivation: ButtonsState {
                list: Derivation::ALL
                    .iter()
                    .map(|d| Button {
                        icon: None,
                        text: d.as_string(),
                        color: style::default_color(),
                    })
                    .collect(),
                focus: 0,
            },
            pages: ButtonsState {
                list: vec![
                    Button {
                        icon: None,
                        text: "Secrets",
                        color: style::default_color(),
                    },
                    Button {
                        icon: None,
                        text: "Addresses",
                        color: style::default_color(),
                    },
                ],
                focus: 0,
            },
            secrets_page: SecretsPage {
                scroll: ScrollState {
                    offset: 0,
                    max_offset: 0,
                },
                focus: SecretsFocus::Mnemonic,
                focused: false,
            },
            addresses_page: AddressesPage {
                page_index: 0,
                table: TableState::default().with_selected(Some(0)),
                focused: false,
                focused_scroll: ScrollState {
                    offset: 0,
                    max_offset: 0,
                },
            },
        }
    }
}

#[derive(PartialEq, Copy, Clone)]
pub enum Page {
    Secrets,
    Addresses,
}
impl Page {
    pub const ALL: &'static [Page] = &[Self::Secrets, Self::Addresses];

    pub fn selected(&self) -> usize {
        Self::ALL.iter().position(|e| e == self).unwrap()
    }
    pub fn previous(&self) -> Self {
        Self::ALL[(self.selected() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
    pub fn next(&self) -> Self {
        Self::ALL[(self.selected() + 1) % Self::ALL.len()]
    }
}

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = style::layout(frame);

    let [derivations_area, screens_area, body_area] = Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .areas(layout.content);

    buttons::render(
        &app.generate.result_screen.derivation,
        derivations_area,
        frame,
    );
    buttons::render(&app.generate.result_screen.pages, screens_area, frame);

    match app.generate.result_screen.pages.focus {
        0 => secrets::render(body_area, layout, app, frame),
        1 => addresses::render(body_area, layout, app, frame),
        _ => {}
    }
}

pub fn key(key_code: KeyCode, app: &mut App) {
    match key_code {
        KeyCode::Char(']') => app.generate.result_screen.derivation.next(),
        KeyCode::Char('[') => app.generate.result_screen.derivation.previous(),

        KeyCode::Tab | KeyCode::Char('l') => app.generate.result_screen.pages.next(),

        KeyCode::Esc | KeyCode::Char('b') => {
            app.popup = Some(Popup::confirm(
                popups::PopupKind::Warning,
                "Data loss if you back. Proceed?!",
                |app| app.generate.screen = super::GenerateScreen::Passphrase,
            ))
        }
        KeyCode::Char('q') => app.popup = popups::quit(),

        _other => match app.generate.result_screen.pages.focus {
            0 => secrets::key(key_code, app),
            1 => addresses::key(key_code, app),
            _ => {}
        },
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
    match app.generate.result_screen.pages.focus {
        0 => secrets::mouse(mouse_kind, app),
        1 => addresses::mouse(mouse_kind, app),

        _ => {}
    }
}
