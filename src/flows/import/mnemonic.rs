use crate::{
    app::{App, Flow, popup},
    flows::import::ImportScreen,
    helpers,
    interface::{
        components,
        lines::{self, Status},
        patterns,
    },
    prelude::*,
};

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = patterns::layout(frame.area());

    components::render_navigation(&app.import.navigation, ">", 4, layout.navigation, frame);

    let notes = Text::from(vec![
        lines::status(
            Status::Info(Color::Yellow),
            "Uppercase, lowercase and spaces are significant",
            false,
        ),
        lines::status(
            Status::Info(Color::Yellow),
            "A different passphrase generates different addresses",
            false,
        ),
        lines::status(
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

    components::render_text(
        &notes,
        Alignment::Left,
        patterns::block(),
        notes_area,
        frame,
    );

    components::render_input(
        "stay thought control melt...",
        &mut app.import.secret,
        app.import.secret_focused,
        patterns::titled_block("Secret - Mnemonic / Xpriv / Xpub...")
            .padding(patterns::content_padding()),
        input_area,
        frame,
    );

    if app.import.secret_focused {
        components::render_instructions(&[["Esq", "leave"]], layout.instructions, frame);
    } else {
        components::render_instructions(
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

            KeyCode::Esc | KeyCode::Char('b') => app.current_flow = Flow::Home,
            KeyCode::Char('q') => app.popup = popup::quit(),

            _ => {}
        }
    }
}
