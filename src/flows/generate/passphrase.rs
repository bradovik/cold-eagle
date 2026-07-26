use crate::{
    app::{
        App,
        popup::{Popup, PopupKind},
    },
    flows::generate::{GenerateScreen, result::SecretsFocus},
    helpers,
    interface::{
        components,
        lines::{self, Status},
        popups, style,
    },
    prelude::*,
    wallet::Wallet,
};

pub struct PassphraseScreen {
    pub focused: bool,
    pub text_area: TextArea<'static>,
}
impl PassphraseScreen {
    pub fn new() -> Self {
        Self {
            focused: false,
            text_area: TextArea::default(),
        }
    }
}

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
        Paragraph::new(notes).block(style::titled_block(Line::from(" Notes "), Color::DarkGray)),
        notes_area,
    );

    components::render_input(
        "No passphrase - leave blank if you don't want a passphrase",
        &mut app.generate.passphrase_screen.text_area,
        app.generate.passphrase_screen.focused,
        style::focused_titled_block(
            Line::from(" BIP39 Passphrase (optional) "),
            app.generate.passphrase_screen.focused,
            style::default_color(),
        ),
        input_area,
        frame,
    );

    if app.generate.passphrase_screen.focused {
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

    if app.generate.passphrase_screen.focused {
        match key_code {
            KeyCode::Esc => {
                app.generate.passphrase_screen.text_area.cancel_selection();
                app.generate.passphrase_screen.focused = false;
            }

            KeyCode::Char('a') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.generate.passphrase_screen.text_area.select_all();
            }

            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.clipboard
                    .as_mut()
                    .unwrap()
                    .set_text(app.generate.passphrase_screen.text_area.lines().join("\n"))
                    .unwrap();
            }

            KeyCode::Char('x') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.clipboard
                    .as_mut()
                    .unwrap()
                    .set_text(app.generate.passphrase_screen.text_area.lines().join("\n"))
                    .unwrap();
                app.generate.passphrase_screen.text_area.clear();
            }

            KeyCode::Char('v') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                app.generate
                    .passphrase_screen
                    .text_area
                    .insert_str(app.clipboard.as_mut().unwrap().get_text().unwrap());
            }

            _ => {
                app.generate.passphrase_screen.text_area.input(key);
            }
        }
    } else {
        match key_code {
            KeyCode::Char('e') => app.generate.passphrase_screen.focused = true,

            KeyCode::Enter => {
                match Wallet::generate(
                    app.generate.selected_language(),
                    app.generate.selected_words(),
                    &app.generate.passphrase_screen.text_area.lines().join("\n"),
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

                app.generate.screen = GenerateScreen::Result;

                app.generate.result_screen.derivation.focus = 3;
                app.generate.result_screen.pages.focus = 0;

                app.generate.result_screen.secrets_page.focus = SecretsFocus::Mnemonic;
                app.generate.result_screen.secrets_page.focused = false;

                app.generate.result_screen.addresses_page.page_index = 0;
                app.generate.result_screen.addresses_page.focused = false;
            }

            KeyCode::Esc | KeyCode::Char('b') => app.generate.screen = GenerateScreen::Language,
            KeyCode::Char('q') => app.popup = popups::quit(),

            _ => {}
        }
    }
}
