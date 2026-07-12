use crate::{
    app::{
        App,
        popup::{Popup, PopupKind},
    },
    flows::generate::{self, GenerateScreen, state::Focus},
    helpers,
    interface::{
        components,
        lines::{self, Status},
        popups, style,
    },
    prelude::*,
    wallet::Wallet,
};

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = style::layout(frame);

    let notes = Text::from(vec![
        lines::status(
            Status::Info(Color::default()),
            "Uppercase, lowercase and spaces are significant",
            false,
        ),
        lines::status(
            Status::Info(Color::default()),
            "A different passphrase generates different addresses",
            false,
        ),
        lines::status(
            Status::Info(Color::Yellow),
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
        Paragraph::new(notes).block(style::titled_block("Notes", Color::DarkGray)),
        notes_area,
    );

    components::render_input(
        "No passphrase - leave blank if you don't want a passphrase",
        &mut app.generate.passphrase,
        app.generate.editing_passphrase,
        style::focused_titled_block(
            "BIP39 Passphrase (optional)",
            app.generate.editing_passphrase,
            style::color(),
        ),
        input_area,
        frame,
    );

    if app.generate.editing_passphrase {
        components::render_instructions(&[["Esq", "leave"]], layout.instructions, frame);
    } else {
        components::render_instructions(
            &[
                ["e", "Edit"],
                ["Enter", "Generate"],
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

    if app.generate.editing_passphrase {
        match key_code {
            KeyCode::Esc => {
                app.generate.passphrase.cancel_selection();
                app.generate.editing_passphrase = false;
            }

            KeyCode::Char('a') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.generate.passphrase.select_all();
            }

            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.clipboard
                    .as_mut()
                    .unwrap()
                    .set_text(app.generate.passphrase.lines().join("\n"))
                    .unwrap();
            }

            KeyCode::Char('x') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.clipboard
                    .as_mut()
                    .unwrap()
                    .set_text(app.generate.passphrase.lines().join("\n"))
                    .unwrap();
                app.generate.passphrase.clear();
            }

            KeyCode::Char('v') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.generate
                    .passphrase
                    .insert_str(app.clipboard.as_mut().unwrap().get_text().unwrap());
            }

            _ => {
                app.generate.passphrase.input(key);
            }
        }
    } else {
        match key_code {
            KeyCode::Char('e') => app.generate.editing_passphrase = true,

            KeyCode::Enter => {
                match Wallet::generate(
                    app.generate.selected_language(),
                    app.generate.selected_words(),
                    &app.generate.passphrase.lines().join("\n"),
                ) {
                    Ok(w) => app.generate.wallet = Some(w),
                    Err(err) => {
                        app.popup = Some(Popup {
                            kind: PopupKind::Error,
                            message: err.to_string(),
                            action: None,
                        });
                    }
                }

                app.generate.screen = GenerateScreen::Result(generate::result::Screen::Secrets);
                app.generate.focus = Some(Focus::Derivation);
            }

            KeyCode::Esc | KeyCode::Char('b') => app.generate.screen = GenerateScreen::Language,
            KeyCode::Char('q') => app.popup = popups::quit(),

            _ => {}
        }
    }
}
