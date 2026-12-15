use crate::{
    interface::{components, popups, style},
    prelude::*,
    screens::generate::GenerateState,
};

pub type Language = bip39::Language;
pub trait LanguageExt {
    fn as_str(&self) -> &'static str;
}
impl LanguageExt for Language {
    fn as_str(&self) -> &'static str {
        match self {
            Language::English => "English (recommended)",
            Language::SimplifiedChinese => "中文(简体)",
            Language::TraditionalChinese => "中文(繁體)",
            Language::Czech => "Čeština",
            Language::French => "Français",
            Language::Italian => "Italiano",
            Language::Japanese => "日本語",
            Language::Korean => "한국어",
            Language::Portuguese => "Português",
            Language::Spanish => "Español",
        }
    }
}

pub struct LanguageScreen {
    pub list: ListState,
}
impl LanguageScreen {
    pub fn new() -> Self {
        Self {
            list: ListState::default().with_selected(Some(0)),
        }
    }
}

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = style::layout(frame);

    frame.render_stateful_widget(
        style::list(
            GenerateState::languages()
                .iter()
                .map(|l| ListItem::from(l.as_str()))
                .collect(),
        )
        .block(style::titled_block(
            Line::from("Mnemonic Language"),
            style::default_color(),
        )),
        layout.content,
        &mut app.generate.language_screen.list,
    );

    components::instructions(
        &[
            ["J/K", "Navigate"],
            ["Enter", "Select"],
            ["Esq", "Back"],
            ["Q", "Quit"],
        ],
        layout.instructions,
        frame,
    );
}

pub fn key(key_code: KeyCode, app: &mut App) {
    match key_code {
        KeyCode::Down | KeyCode::Char('j') => app.generate.language_screen.list.select_next(),
        KeyCode::Up | KeyCode::Char('k') => app.generate.language_screen.list.select_previous(),
        KeyCode::Enter => app.generate.screen.select_next(),
        KeyCode::Esc | KeyCode::Char('b') => app.generate.screen.select_previous(),

        KeyCode::Char('q') => app.popup = popups::quit(),

        _ => {}
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
    match mouse_kind {
        MouseEventKind::ScrollDown => app.generate.language_screen.list.select_next(),
        MouseEventKind::ScrollUp => app.generate.language_screen.list.select_previous(),

        _ => {}
    }
}
