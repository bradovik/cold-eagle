use crate::{
    app::{App, Flow, popup},
    flows::generate::{GenerateScreen, state::GenerateState},
    interface::{components, patterns},
    prelude::*,
};

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = patterns::layout(frame.area());

    components::render_navigation(&app.generate.navigation, ">", 2, layout.navigation, frame);

    let list = patterns::list(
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
        list.block(patterns::titled_block("Mnemonic Words").padding(patterns::content_padding())),
        layout.content,
        &mut app.generate.words_list,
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
        KeyCode::Down | KeyCode::Char('j') => app.generate.words_list.select_next(),
        KeyCode::Up | KeyCode::Char('k') => app.generate.words_list.select_previous(),
        KeyCode::Enter => app.generate.screen = GenerateScreen::Language,

        KeyCode::Esc | KeyCode::Char('b') => app.current_flow = Flow::Home,
        KeyCode::Char('q') => app.popup = popup::quit(),

        _ => {}
    }
}
