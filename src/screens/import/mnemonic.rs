use crate::{
    app::App,
    helpers,
    interface::{
        components,
        line::{self, Status},
        popups, style,
    },
    prelude::*,
    screens::import::ImportScreen,
};

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = style::layout(frame);

    let notes = Text::from(vec![
        line::status(
            Status::Info(Color::Yellow),
            "Uppercase, lowercase and spaces are significant",
            false,
        ),
        line::status(
            Status::Info(Color::Yellow),
            "A different passphrase generates different addresses",
            false,
        ),
        line::status(
            Status::Error,
            "Without the exact passphrase, the wallet cannot be recovered",
            false,
        ),
    ]);

    let [notes_area, input_area] = Layout::default()
        .constraints([
            Constraint::Length(notes.iter().len() as u16 + 2),
            Constraint::Min(0),
        ])
        .areas(layout.content);

    frame.render_widget(
        Paragraph::new(notes).block(style::bordered_block(
            Padding::horizontal(1),
            Borders::ALL,
            Color::DarkGray,
        )),
        notes_area,
    );

    components::render_input(
        "stay thought control melt...",
        &mut app.import.secret,
        app.import.secret_focused,
        style::titled_block(
            Line::from("Secret - Mnemonic / Xpriv / Xpub..."),
            style::default_color(),
        ),
        input_area,
        frame,
    );

    if app.import.secret_focused {
        components::instructions(&[["Esq", "leave"]], layout.instructions, frame);
    } else {
        components::instructions(
            &[
                ["e", "Edit"],
                ["Enter", "Continue"],
                ["Esq", "Back"],
                ["q", "Quit"],
            ],
            layout.instructions,
            frame,
        );
    }
}

pub fn key(key: KeyEvent, app: &mut App) {
    let key_code = helpers::normalize(key.code);

    if app.import.secret_focused {
        match key_code {
            KeyCode::Esc => {
                app.import.secret.cancel_selection();
                app.import.secret_focused = false;
            }

            KeyCode::Char('a') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.import.secret.select_all();
            }

            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.clipboard
                    .as_mut()
                    .unwrap()
                    .set_text(app.import.secret.lines().join("\n"))
                    .unwrap();
            }

            KeyCode::Char('x') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.clipboard
                    .as_mut()
                    .unwrap()
                    .set_text(app.import.secret.lines().join("\n"))
                    .unwrap();
                app.import.secret.clear();
            }

            KeyCode::Char('v') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.import
                    .secret
                    .insert_str(app.clipboard.as_mut().unwrap().get_text().unwrap());
            }

            _ => {
                app.import.secret.input(key);
            }
        }
    } else {
        match key_code {
            KeyCode::Char('e') => app.import.secret_focused = true,

            KeyCode::Enter => app.import.screen = ImportScreen::Passphrase,

            KeyCode::Esc | KeyCode::Char('b') => app.current_flow = Route::Home,
            KeyCode::Char('q') => app.popup = popups::quit(),

            _ => {}
        }
    }
}
