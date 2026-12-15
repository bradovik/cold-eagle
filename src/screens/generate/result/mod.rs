pub mod addresses;
pub mod secrets;

use crate::{
    app::App,
    interface::{
        popups::{self, Popup},
        scroll::ScrollState,
        style,
    },
    prelude::*,
    wallet::Derivation,
};
use ratatui::widgets::TableState;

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
    pub derivation: Derivation,
    pub view: ResultView,

    pub secrets_page: SecretsPage,
    pub addresses_page: AddressesPage,
}
impl ResultScreen {
    pub fn new() -> Self {
        Self {
            derivation: Derivation::BIP84,
            view: ResultView::Secrets,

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
pub enum ResultView {
    Secrets,
    Addresses,
}
impl ResultView {
    pub const ALL: &'static [ResultView] = &[Self::Secrets, Self::Addresses];

    pub fn as_string(&self) -> &'static str {
        match self {
            Self::Secrets => "Secrets",
            Self::Addresses => "Addresses",
        }
    }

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
    let result: &mut ResultScreen = &mut app.generate.result_screen;

    let [header_area, tabs_area, content_area] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Min(0),
    ])
    .areas(layout.content);

    let derivation_tabs = style::tabs(
        Derivation::ALL
            .iter()
            .map(|d| Line::from(d.as_string()))
            .collect(),
    )
    .select(result.derivation.selected());
    let screen_tabs = style::tabs(
        ResultView::ALL
            .iter()
            .map(|d| Line::from(d.as_string()))
            .collect(),
    )
    .select(result.view.selected());

    frame.render_widget(
        derivation_tabs.block(style::titled_block(
            Line::from("Derivation"),
            style::border_color(false),
        )),
        header_area,
    );
    frame.render_widget(
        screen_tabs.block(style::titled_block(
            Line::from("Screen"),
            style::border_color(false),
        )),
        tabs_area,
    );

    match result.view {
        ResultView::Secrets => secrets::render(content_area, layout, app, frame),
        ResultView::Addresses => addresses::render(content_area, layout, app, frame),
    }
}

pub fn key(key_code: KeyCode, app: &mut App) {
    let result = &mut app.generate.result_screen;

    match key_code {
        KeyCode::Char('[') => {
            result.derivation = result.derivation.previous();
        }
        KeyCode::Char(']') => {
            result.derivation = result.derivation.next();
        }

        KeyCode::Tab => {
            result.view = result.view.next();
        }

        KeyCode::Esc | KeyCode::Char('b') | KeyCode::BackTab => {
            app.popup = Some(Popup::confirm(
                popups::PopupKind::Warning,
                "This generated wallet is loss if you back. Proceed?!",
                |app| app.generate.screen.select_previous(),
            ))
        }
        KeyCode::Char('q') => app.popup = popups::quit(),

        _other => match key_code {
            _other => match result.view {
                ResultView::Secrets => secrets::key(key_code, app),
                ResultView::Addresses => addresses::key(key_code, app),
            },
        },
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
    match ResultView::ALL.get(app.generate.result_screen.view.selected()) {
        Some(ResultView::Secrets) => secrets::mouse(mouse_kind, app),
        Some(ResultView::Addresses) => addresses::mouse(mouse_kind, app),
        None => {}
    }
}
