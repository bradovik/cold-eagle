use crate::{
    interface::{components, popups, style},
    prelude::*,
};

pub enum Words {
    Words12,
    Words15,
    Words18,
    Words21,
    Words24,
}
impl Words {
    pub const ALL: &[Self] = &[
        Self::Words12,
        Self::Words15,
        Self::Words18,
        Self::Words21,
        Self::Words24,
    ];

    pub fn as_usize(&self) -> usize {
        match &self {
            Self::Words12 => 12,
            Self::Words15 => 15,
            Self::Words18 => 18,
            Self::Words21 => 21,
            Self::Words24 => 24,
        }
    }
    pub fn as_string(&self) -> &'static str {
        match &self {
            Self::Words12 => "12 words (recommended)",
            Self::Words15 => "15 words",
            Self::Words18 => "18 words",
            Self::Words21 => "21 words",
            Self::Words24 => "24 words",
        }
    }
}

pub struct WordsScreen {
    pub list_state: ListState,
}
impl WordsScreen {
    pub fn new() -> Self {
        Self {
            list_state: ListState::default().with_selected(Some(0)),
        }
    }
}

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = style::layout(frame);

    let list = style::list(
        Words::ALL
            .iter()
            .map(|w| ListItem::from(w.as_string()))
            .collect(),
    );

    frame.render_stateful_widget(
        list.block(style::titled_block(
            Line::from("Mnemonic Words"),
            style::default_color(),
        )),
        layout.content,
        &mut app.generate.words_screen.list_state,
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
        KeyCode::Down | KeyCode::Char('j') => app.generate.words_screen.list_state.select_next(),
        KeyCode::Up | KeyCode::Char('k') => app.generate.words_screen.list_state.select_previous(),

        KeyCode::Enter => app.generate.screen.select_next(),
        KeyCode::Esc | KeyCode::Char('b') => app.screen = AppScreen::Home,

        KeyCode::Char('q') => app.popup = popups::quit(),
        _ => {}
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
    match mouse_kind {
        MouseEventKind::ScrollDown => app.generate.words_screen.list_state.select_next(),
        MouseEventKind::ScrollUp => app.generate.words_screen.list_state.select_previous(),

        _ => {}
    }
}
