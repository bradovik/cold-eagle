use crate::{
    app::App,
    interface::{components, layout, popups, scroll::ScrollState, style},
    prelude::*,
};

#[derive(PartialEq, Clone, Copy)]
pub enum EntropySource {
    Random,
    Binary,
    Dice,
    Hex,
    Card,
}
impl EntropySource {
    pub const ALL: &'static [EntropySource] = &[
        Self::Random,
        Self::Binary,
        Self::Dice,
        Self::Hex,
        Self::Card,
    ];

    pub fn as_string(&self) -> &'static str {
        match self {
            Self::Random => "Random (CSPRNG)",
            Self::Binary => "Coin [0/1]",
            Self::Dice => "Dice [1-6]",
            Self::Hex => "Hex [0-9, A-F]",
            Self::Card => "Card [A-K, ♠ ♥ ♦ ♣]",
        }
    }
}

pub struct EntropySourceScreen {
    pub entropy_source_state: ListState,
    pub scroll: ScrollState,
}
impl EntropySourceScreen {
    pub fn new() -> Self {
        Self {
            entropy_source_state: ListState::default().with_selected(Some(0)),
            scroll: ScrollState {
                offset: 0,
                max_offset: 0,
            },
        }
    }
}

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = layout::layout(frame);

    frame.render_stateful_widget(
        style::list(
            EntropySource::ALL
                .iter()
                .map(|i: &EntropySource| ListItem::from(i.as_string()))
                .collect(),
        )
        .block(style::titled_block(
            Line::from("Entropy Source"),
            style::ACCENT,
        )),
        layout.content,
        &mut app.generate.entropy_source_screen.entropy_source_state,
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
        KeyCode::Down | KeyCode::Char('j') => app
            .generate
            .entropy_source_screen
            .entropy_source_state
            .select_next(),
        KeyCode::Up | KeyCode::Char('k') => app
            .generate
            .entropy_source_screen
            .entropy_source_state
            .select_previous(),
        KeyCode::Enter => app.generate.screen.select_next(),
        KeyCode::Esc | KeyCode::Char('b') => app.generate.screen.select_previous(),

        KeyCode::Char('q') => app.popup = popups::quit(),
        _ => {}
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
    match mouse_kind {
        MouseEventKind::ScrollDown => app.generate.entropy_source_screen.scroll.down(),
        MouseEventKind::ScrollUp => app.generate.entropy_source_screen.scroll.up(),

        _ => {}
    }
}
