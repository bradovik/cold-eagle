use crate::{
    app::App,
    flows::generate::{GenerateScreen, GenerateState},
    interface::{components, popups, style},
    prelude::*,
};

pub struct WordsScreen {
    pub list: ListState,
}
impl WordsScreen {
    pub fn new() -> Self {
        Self {
            list: ListState::default().with_selected(Some(0)),
        }
    }
}

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = style::layout(frame);

    let list = style::list(
        GenerateState::words()
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let mut text = format!("{} words", w);

                if i == 0 {
                    text.push_str(" (recommended)");
                };

                ListItem::from(text)
            })
            .collect(),
    );

    frame.render_stateful_widget(
        list.block(style::titled_block(
            Line::from(" Mnemonic Words "),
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
        KeyCode::Enter => app.generate.screen = GenerateScreen::Language,

        KeyCode::Esc | KeyCode::Char('b') => app.generate.screen = GenerateScreen::EntropySource,
        KeyCode::Char('q') => app.popup = popups::quit(),

        _ => {}
    }
}
