use crate::{
    app::App,
    interface::{components, popups, style},
    prelude::*,
    screens::generate::{GenerateScreen, GenerateState},
};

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

    let list = style::list(
        GenerateState::languages()
            .iter()
            .map(|l| ListItem::from(GenerateState::language_name(*l)))
            .collect(),
    );

    frame.render_stateful_widget(
        list.block(style::titled_block(
            Line::from(" Mnemonic Language "),
            style::default_color(),
        )),
        layout.content,
        &mut app.generate.language_screen.list,
    );

    components::instructions(
        &[
            ["↑/↓", "Navigate"],
            ["Enter", "Select"],
            ["Esq", "Back"],
            ["q", "Quit"],
        ],
        layout.instructions,
        frame,
    );
}

pub fn key(key_code: KeyCode, app: &mut App) {
    match key_code {
        KeyCode::Down | KeyCode::Char('j') => app.generate.language_screen.list.select_next(),
        KeyCode::Up | KeyCode::Char('k') => app.generate.language_screen.list.select_previous(),
        KeyCode::Enter => app.generate.screen = GenerateScreen::Passphrase,

        KeyCode::Esc | KeyCode::Char('b') => app.generate.screen = GenerateScreen::Words,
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
