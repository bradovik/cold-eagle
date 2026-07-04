use crate::{
    app::{App, popup},
    flows::generate::{GenerateScreen, state::GenerateState},
    interface::{components, patterns},
    prelude::*,
};

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = patterns::layout(frame.area());

    components::render_navigation(&app.generate.navigation, ">", 2, layout.navigation, frame);

    let list = patterns::list(
        GenerateState::languages()
            .iter()
            .map(|l| ListItem::from(GenerateState::language_name(*l)))
            .collect(),
    );

    frame.render_stateful_widget(
        list.block(
            patterns::titled_block("Mnemonic Language").padding(patterns::content_padding()),
        ),
        layout.content,
        &mut app.generate.languages_list,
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
        KeyCode::Down | KeyCode::Char('j') => app.generate.languages_list.select_next(),
        KeyCode::Up | KeyCode::Char('k') => app.generate.languages_list.select_previous(),
        KeyCode::Enter => app.generate.screen = GenerateScreen::Passphrase,

        KeyCode::Esc | KeyCode::Char('b') => app.generate.screen = GenerateScreen::Words,
        KeyCode::Char('q') => app.popup = popup::quit(),

        _ => {}
    }
}
