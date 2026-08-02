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
    pub focus: Focus,
    pub derivation_list: ListState,
    pub view_list: ListState,
    pub secrets_page: SecretsPage,
    pub addresses_page: AddressesPage,
}
impl ResultScreen {
    pub fn new() -> Self {
        Self {
            focus: Focus::Derivation,
            derivation_list: ListState::default().with_selected(Some(3)),
            view_list: ListState::default().with_selected(Some(0)),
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

#[derive(PartialEq, Copy, Clone)]
pub enum Focus {
    Derivation,
    View,
    Body,
}
impl Focus {
    pub const ALL: &'static [Focus] = &[Self::Derivation, Self::View, Self::Body];

    pub fn selected(&self) -> usize {
        Self::ALL.iter().position(|e| e == self).unwrap()
    }
    pub fn select_next(&mut self) {
        *self = Self::ALL[(self.selected() + 1) % Self::ALL.len()];
    }
    pub fn select_previous(&mut self) {
        *self = Self::ALL[(self.selected() + Self::ALL.len() - 1) % Self::ALL.len()];
    }
}

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = style::layout(frame);
    let result = &mut app.generate.result_screen;

    let [list_area, body_area] = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(20), Constraint::Min(0)])
        .areas(layout.content);
    let [top_area, bottom_area] = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Min(0)])
        .areas(list_area);

    let derivation_list = style::list(
        Derivation::ALL
            .iter()
            .map(|d| ListItem::from(d.as_string()))
            .collect(),
    );
    let screen_list = style::list(
        ResultView::ALL
            .iter()
            .map(|d| ListItem::from(d.as_string()))
            .collect(),
    );

    frame.render_stateful_widget(
        derivation_list.block(style::focused_titled_block(
            Line::from("Derivation"),
            result.focus == Focus::Derivation,
            style::default_color(),
        )),
        top_area,
        &mut result.derivation_list,
    );
    frame.render_stateful_widget(
        screen_list.block(style::focused_titled_block(
            Line::from("Screen"),
            result.focus == Focus::View,
            style::default_color(),
        )),
        bottom_area,
        &mut result.view_list,
    );

    if let Some(view) =
        ResultView::ALL.get(app.generate.result_screen.view_list.selected().unwrap_or(0))
    {
        match view {
            ResultView::Secrets => secrets::render(body_area, layout, app, frame),
            ResultView::Addresses => addresses::render(body_area, layout, app, frame),
        }
    }
}

pub fn key(key_code: KeyCode, app: &mut App) {
    let result = &mut app.generate.result_screen;

    match key_code {
        KeyCode::Char('q') => app.popup = popups::quit(),

        _other => match result.focus {
            Focus::Derivation => match key_code {
                KeyCode::Down | KeyCode::Char('j') => result.derivation_list.select_next(),
                KeyCode::Up | KeyCode::Char('k') => result.derivation_list.select_previous(),

                KeyCode::Enter | KeyCode::Tab => result.focus.select_next(),
                KeyCode::BackTab => result.focus.select_previous(),

                KeyCode::Esc | KeyCode::Char('b') => {
                    app.popup = Some(Popup::confirm(
                        popups::PopupKind::Warning,
                        "This generated wallet is loss if you back. Proceed?!",
                        |app| app.generate.screen.select_previous(),
                    ))
                }
                _ => {}
            },
            Focus::View => match key_code {
                KeyCode::Down | KeyCode::Char('j') => result.view_list.select_next(),
                KeyCode::Up | KeyCode::Char('k') => result.view_list.select_previous(),

                KeyCode::Enter | KeyCode::Tab => result.focus.select_next(),
                KeyCode::Esc | KeyCode::Char('b') | KeyCode::BackTab => {
                    result.focus.select_previous()
                }
                _ => {}
            },
            Focus::Body => match key_code {
                KeyCode::Tab => result.focus.select_next(),
                KeyCode::Esc | KeyCode::Char('b') | KeyCode::BackTab => {
                    result.focus.select_previous()
                }

                _other => {
                    if let Some(view) =
                        ResultView::ALL.get(result.view_list.selected().unwrap_or(0))
                    {
                        match view {
                            ResultView::Secrets => secrets::key(key_code, app),
                            ResultView::Addresses => addresses::key(key_code, app),
                        }
                    }
                }
            },
        },
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
    match ResultView::ALL.get(app.generate.result_screen.view_list.selected().unwrap_or(0)) {
        Some(ResultView::Secrets) => secrets::mouse(mouse_kind, app),
        Some(ResultView::Addresses) => addresses::mouse(mouse_kind, app),
        None => {}
    }
}
