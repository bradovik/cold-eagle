use crate::{
    app::{App, Flow, buttons::ButtonsState, scroll::ScrollState},
    flows::generate::GenerateScreen,
    interface::{
        buttons, components,
        lines::{self, Status},
        popups, style,
    },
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
}

pub struct EntropySourceScreen {
    pub buttons: ButtonsState,
    pub scroll: ScrollState,
}

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = style::layout(frame);

    let [content_area, buttons_area] =
        Layout::vertical([Constraint::Fill(0), Constraint::Length(3)]).areas(layout.content);

    let text = &Text::from(vec![
        lines::status(Status::Info(Color::White), "Random", false),
        lines::branch("Random", true, false),
    ]);
    components::render_scrollable_text(
        text,
        &mut app.generate.entropy_source_screen.scroll,
        style::titled_block("Entropy Source", style::default_color()),
        content_area,
        frame,
    );

    /*

    Self::Random => "Random (default)",
    Self::Binary => "Binary [0/1] -> 101010011",
    Self::Dice => "Dice [1/6] -> ⚅ ⚁ ⚄ ⚂ ⚄ ⚅ ⚂ ⚃",
    Self::Hex => "Hex [0-9A-F] -> 4187a8bfd9",
    Self::Card => "Card [A-K][♠ ♥ ♦ ♣] -> A♠ K♥ 7♦ 3♣",

    */

    buttons::render(
        &app.generate.entropy_source_screen.buttons,
        buttons_area,
        frame,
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
        KeyCode::Right | KeyCode::Char('l') => app.generate.entropy_source_screen.buttons.next(),
        KeyCode::Left | KeyCode::Char('h') => app.generate.entropy_source_screen.buttons.previous(),
        KeyCode::Enter => app.generate.screen = GenerateScreen::Words,

        KeyCode::Esc | KeyCode::Char('b') => app.current_flow = Flow::Home,
        KeyCode::Char('q') => app.popup = popups::quit(),

        _ => {}
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {}
