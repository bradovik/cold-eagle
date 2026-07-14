use crate::{
    app::{App, Flow},
    flows::generate::GenerateScreen,
    interface::{components, popups, style},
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
            Self::Random => "Random (default)",
            Self::Binary => "Binary [0/1] -> 101010011",
            Self::Dice => "Dice [1/6] -> ⚅ ⚁ ⚄ ⚂ ⚄ ⚅ ⚂ ⚃",
            Self::Hex => "Hex [0-9A-F] -> 4187a8bfd9",
            Self::Card => "Card [A-K][♠ ♥ ♦ ♣] -> A♠ K♥ 7♦ 3♣",
        }
    }
}

pub struct EntropySourceScreen {
    pub list: ListState,
}

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = style::layout(frame);

    let list = style::list(
        EntropySource::ALL
            .iter()
            .map(|e| ListItem::from(e.as_string()))
            .collect(),
    );

    frame.render_stateful_widget(
        list.block(style::titled_block(
            "Entropy Source",
            style::default_color(),
        )),
        layout.content,
        &mut app.generate.words_screen.list,
    );

    components::render_instructions(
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
        KeyCode::Down | KeyCode::Char('j') => app.generate.words_screen.list.select_next(),
        KeyCode::Up | KeyCode::Char('k') => app.generate.words_screen.list.select_previous(),
        KeyCode::Enter => app.generate.screen = GenerateScreen::Words,

        KeyCode::Esc | KeyCode::Char('b') => app.current_flow = Flow::Home,
        KeyCode::Char('q') => app.popup = popups::quit(),

        _ => {}
    }
}
