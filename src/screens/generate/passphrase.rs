use crate::{
    helpers,
    interface::{
        components, layout,
        popups::{self, Popup, PopupKind},
        scroll::ScrollState,
        style,
    },
    prelude::*,
    screens::generate::{language::Language, result::ResultScreen, words::Words},
    wallet::Wallet,
};

pub struct PassphraseScreen {
    pub scroll: ScrollState,
    pub focused: bool,
    pub text_area: TextArea<'static>,
}
impl PassphraseScreen {
    pub fn new() -> Self {
        Self {
            scroll: ScrollState {
                offset: 0,
                max_offset: 0,
            },
            focused: false,
            text_area: TextArea::default(),
        }
    }
}

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = layout::layout(frame);

    let notes = Text::from(vec![
        Line::from(
            "A passphrase is an optional secret that adds an extra layer of protection to your wallet.",
        ),
        Line::from("Your mnemonic combined with a passphrase generates a unique wallet."),
        Line::from("Leave this field empty if you do not want to use a passphrase."),
        Line::default(),
        Line::from(vec![
            Span::raw("[!]").yellow().bold(),
            Span::raw(" Important").bold(),
        ]),
        Line::from("• Passphrases are case-sensitive."),
        Line::from("• Spaces and line breaks are significant."),
        Line::from("• Every different passphrase generates a different wallet."),
        Line::from("• An incorrect passphrase will not produce an error."),
        Line::from("• Both your mnemonic and exact passphrase are required for recovery."),
        Line::from("• Keep a secure backup of your passphrase, separate from your mnemonic."),
    ]);

    let [notes_area, input_area] = Layout::default()
        .constraints([Constraint::Length(8), Constraint::Min(0)])
        .areas(layout.content);

    components::scrollable_text(
        &notes,
        &mut app.generate.passphrase_screen.scroll,
        style::titled_block("Notes", style::FOREGROUND),
        notes_area,
        frame,
    );

    components::render_input(
        "Enter a passphrase or leave blank",
        &mut app.generate.passphrase_screen.text_area,
        app.generate.passphrase_screen.focused,
        style::focused_titled_block(
            "Passphrase (optional)",
            app.generate.passphrase_screen.focused,
            style::ACCENT,
        ),
        input_area,
        frame,
    );

    if app.generate.passphrase_screen.focused {
        components::instructions(
            &[["Enter", "Insert line break"], ["Esq", "Done"]],
            layout.instructions,
            frame,
        );
    } else {
        components::instructions(
            &[
                ["E", "Edit"],
                ["Enter", "Generate Wallet"],
                ["Esq", "Back"],
                ["Q", "Quit"],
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
                let Some(clipboard) = app.clipboard.as_mut() else {
                    app.popup = Some(Popup::default(
                        PopupKind::Error,
                        "Clipboard not available".to_string(),
                    ));
                    return;
                };

                let Ok(text) = clipboard.get_text() else {
                    app.popup = Some(Popup::default(
                        PopupKind::Error,
                        "Failed to read from clipboard".to_string(),
                    ));
                    return;
                };

                app.generate.passphrase_screen.text_area.insert_str(text);
            }

            _ => {
                app.generate.passphrase_screen.text_area.input(key);
            }
        }

        return;
    }

    match key_code {
        KeyCode::Down => app.generate.passphrase_screen.scroll.down(),
        KeyCode::Up => app.generate.passphrase_screen.scroll.up(),

        KeyCode::Char('e') => app.generate.passphrase_screen.focused = true,

        KeyCode::Enter => {
            match Wallet::generate(
                *app.generate
                    .language_screen
                    .list
                    .selected()
                    .and_then(|i| Language::ALL.get(i))
                    .unwrap_or(&Language::English),
                app.generate
                    .words_screen
                    .list_state
                    .selected()
                    .and_then(|i| Words::ALL.get(i))
                    .unwrap_or(&Words::Words12)
                    .as_usize(),
                &app.generate.passphrase_screen.text_area.lines().join("\n"),
            ) {
                Ok(w) => app.generate.wallet = Some(w),
                Err(err) => {
                    app.popup = Some(Popup::default(PopupKind::Error, err.to_string()));
                }
            }

            app.generate.result_screen = ResultScreen::new();
            app.generate.screen.select_next();
        }
        KeyCode::Esc | KeyCode::Char('b') => app.generate.screen.select_previous(),

        KeyCode::Char('q') => app.popup = popups::quit(),

        _ => {}
    }
}

pub fn mouse(mouse: MouseEvent, app: &mut App) {
    match mouse.kind {
        MouseEventKind::ScrollDown => app.generate.passphrase_screen.scroll.down(),
        MouseEventKind::ScrollUp => app.generate.passphrase_screen.scroll.up(),
        _ => {}
    }
}
