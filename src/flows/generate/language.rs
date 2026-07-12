use crate::{
    app::App,
    flows::generate::{GenerateScreen, state::GenerateState},
    interface::{components, popups, style},
    prelude::*,
};

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = style::layout(frame);

    let list = style::list(
        GenerateState::languages()
            .iter()
            .map(|l| ListItem::from(GenerateState::language_name(*l)))
            .collect(),
    );

    frame.render_stateful_widget(
        list.block(style::titled_block("Mnemonic Language", style::color())),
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
        KeyCode::Char('q') => app.popup = popups::quit(),

        _ => {}
    }
}
