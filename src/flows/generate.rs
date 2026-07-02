use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};

use crate::prelude::*;

#[derive(Copy, Clone, PartialEq)]
pub enum ResultScreen {
    Secrets,
    Addresses,
}
impl ResultScreen {
    const ALL: &'static [ResultScreen] = &[Self::Secrets, Self::Addresses];

    pub fn index(&self) -> usize {
        Self::ALL.iter().position(|e| e == self).unwrap()
    }
    pub fn previous(&self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
    pub fn next(&self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub fn as_string(&self) -> &'static str {
        match self {
            Self::Secrets => "Secrets",
            Self::Addresses => "Addresses",
        }
    }
}

pub enum Screen {
    Words,
    Language,
    Passphrase,
    Result(ResultScreen),
}

#[derive(Copy, Clone, PartialEq)]
pub enum SecretsFocused {
    BIP39Mnemonic,
    BIP39Passphrase,
    BIP32RootKey,
    BIP39Seed,
    FilteredEntropy,
    Fingerprint,
    BinaryChecksum,
}
impl SecretsFocused {
    const ALL: &'static [SecretsFocused] = &[
        Self::BIP39Mnemonic,
        Self::BIP39Passphrase,
        Self::BIP32RootKey,
        Self::BIP39Seed,
        Self::FilteredEntropy,
        Self::Fingerprint,
        Self::BinaryChecksum,
    ];

    pub fn index(&self) -> usize {
        Self::ALL.iter().position(|e| e == self).unwrap()
    }
    pub fn previous(&self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
    pub fn next(&self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }
}

pub struct SecretsState {
    pub focused: SecretsFocused,
    pub showing_qr_code: bool,
}

pub fn words(app: &mut App, frame: &mut Frame) {
    let layout = patterns::layout(frame.area());

    components::render_navigation(&app.generate.navigation, ">", 2, layout.navigation, frame);

    let list = patterns::list(
        GenerateFlow::words()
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
            ["j/k", "next/previous"],
            ["enter", "select"],
            ["b", "back"],
            ["q", "quit"],
        ],
        layout.instructions,
        frame,
    );
}

pub fn language(app: &mut App, frame: &mut Frame) {
    let layout = patterns::layout(frame.area());

    components::render_navigation(&app.generate.navigation, ">", 3, layout.navigation, frame);

    let list = patterns::list(
        GenerateFlow::languages()
            .iter()
            .map(|l| ListItem::from(GenerateFlow::language_name(*l)))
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
            ["j/k", "next/previous"],
            ["enter", "select"],
            ["b", "back"],
            ["q", "quit"],
        ],
        layout.instructions,
        frame,
    );
}

pub fn passphrase(app: &mut App, frame: &mut Frame) {
    let layout = patterns::layout(frame.area());

    let notes = Text::from(vec![
        Line::from(message::info(
            "Use letters, numbers, symbols and spaces for more security",
            Color::Yellow,
            false,
        )),
        Line::from(message::info(
            "Uppercase, lowercase and spaces are significant",
            Color::Yellow,
            false,
        )),
        Line::from(message::info(
            "A different passphrase generates different addresses",
            Color::Yellow,
            false,
        )),
        Line::from(message::error(
            "Without the exact passphrase, the wallet cannot be recovered",
            false,
        )),
    ]);

    let [notes_area, input_area] = Layout::default()
        .constraints([
            Constraint::Length(notes.iter().len() as u16 + 2),
            Constraint::Min(0),
        ])
        .areas(layout.content);

    components::render_navigation(&app.generate.navigation, ">", 4, layout.navigation, frame);

    components::render_text(
        &notes,
        Alignment::Left,
        patterns::titled_block("Notes"),
        notes_area,
        frame,
    );

    components::render_input(
        "No passphrase - leave blank if you don't want a passphrase",
        &mut app.generate.passphrase,
        app.generate.editing_passphrase,
        patterns::titled_block("BIP39 Passphrase (optional)").padding(patterns::content_padding()),
        input_area,
        frame,
    );

    components::render_instructions(
        &[
            ["e", "edit"],
            ["esq", "exit"],
            ["enter", "confirm and generate"],
            ["b", "back"],
            ["q", "quit"],
        ],
        layout.instructions,
        frame,
    );
}

pub fn result(app: &mut App, frame: &mut Frame) {
    let layout = patterns::layout(frame.area());

    let [derivations_area, pages_area, body_area] = Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .areas(layout.content);

    components::render_navigation(&app.generate.navigation, ">", 5, layout.navigation, frame);

    let derivations: Vec<&str> = Derivation::ALL.iter().map(|d| d.as_string()).collect();
    let derivation_tabs = patterns::tabs(&derivations, "|").select(app.generate.derivation.index());
    let pages: Vec<&str> = ResultScreen::ALL.iter().map(|d| d.as_string()).collect();
    let page_tabs = patterns::tabs(&pages, "|").select(app.generate.result_screen.index());

    if app.generate.focus == None {
        match &app.generate.result_screen {
            ResultScreen::Secrets => render_secrets(body_area, layout, app, frame),
            ResultScreen::Addresses => render_addresses(body_area, layout, app, frame),
        }
    } else {
        components::render_instructions(
            &[
                ["tab|l/h", "next/previous"],
                ["enter", "select"],
                ["b", "back"],
                ["q", "quit"],
            ],
            layout.instructions,
            frame,
        );
    };

    let mut derivation_block = patterns::titled_block("Derivation Path");
    if app.generate.focus == Some(Focus::Derivation) {
        derivation_block = derivation_block.border_style(patterns::color());
    };
    frame.render_widget(derivation_tabs.block(derivation_block), derivations_area);

    let mut pages_block = patterns::titled_block("Pages");
    if app.generate.focus == Some(Focus::Page) {
        pages_block = pages_block.border_style(patterns::color());
    };
    frame.render_widget(page_tabs.block(pages_block), pages_area);
}

pub fn render_secrets(area: Rect, layout: patterns::Layout, app: &mut App, frame: &mut Frame) {
    let block = patterns::titled_block("Mnemonic Secrets").padding(patterns::content_padding());
    let inner = block.inner(area);

    let wallet = &app.generate.wallet.as_ref().unwrap();

    let words: Vec<_> = wallet.bip39_mnemonic.words().collect();
    let mid = words.len().div_ceil(2);
    let mut text = Text::default();

    let focused = &app.generate.secrets.focused;

    text.push_line(Line::from(message::parent(
        "BIP39 Mnemonic",
        Color::Yellow,
        matches!(focused, SecretsFocused::BIP39Mnemonic),
    )));
    for i in 0..mid {
        let mut spans = vec![Span::raw(format!(
            "{:>2}. {:<width$}",
            i + 1,
            words[i],
            width = words.iter().map(|w| w.len()).max().unwrap_or(0) + 2
        ))];

        if let Some(right) = words.get(i + mid) {
            spans.push(Span::raw(format!("{:>2}. {}", i + mid + 1, right)));
        }

        text.push_line(Line::from(message::child(
            Line::from(spans).to_string(),
            false,
            (i + 1) >= mid,
        )))
    }
    text.push_line("");
    if !&app.generate.passphrase.is_empty() {
        text.push_line(message::parent(
            "BIP39 Passphrase",
            Color::Yellow,
            matches!(focused, SecretsFocused::BIP39Passphrase),
        ));
        let lines = app.generate.passphrase.lines();
        for (i, l) in lines.iter().enumerate() {
            let mut is_last = true;
            let line = if lines.len() == 1 {
                format!(r#""{}""#, l)
            } else if i == 0 {
                is_last = false;
                format!(r#""{}"#, l)
            } else if i == app.generate.passphrase.lines().len() - 1 {
                format!(r#"{}""#, l)
            } else {
                is_last = false;
                l.to_string()
            };

            text.push_line(message::child(line, false, is_last));
        }
    } else {
        text.push_line(message::parent(
            "BIP39 Passphrase: No configured",
            Color::Green,
            matches!(focused, SecretsFocused::BIP39Passphrase),
        ));
    }

    text.push_line("");
    text.push_line(message::parent(
        "BIP32 Root Key",
        Color::Yellow,
        matches!(focused, SecretsFocused::BIP32RootKey),
    ));
    text.push_line(message::child(wallet.root_key(), false, true));

    text.push_line("");
    text.push_line(message::parent(
        "BIP39 Seed",
        Color::Yellow,
        matches!(focused, SecretsFocused::BIP39Seed),
    ));
    text.push_line(message::child(wallet.seed(), false, true));

    text.push_line("");
    text.push_line(message::parent(
        "Filtered Entropy",
        Color::Yellow,
        matches!(focused, SecretsFocused::FilteredEntropy),
    ));
    text.push_line(message::child(wallet.entropy(), false, true));

    text.push_line("");
    text.push_line(message::parent(
        "Fingerprint",
        Color::Green,
        matches!(focused, SecretsFocused::Fingerprint),
    ));
    text.push_line(message::child(wallet.fingerprint(), false, true));

    text.push_line("");
    text.push_line(message::parent(
        "Binary Checksum",
        Color::Green,
        matches!(focused, SecretsFocused::BinaryChecksum),
    ));
    text.push_line(message::child(wallet.checksum(), false, true));

    components::render_scrollable_text(&text, &mut app.generate.details_scroll, block, area, frame);

    if app.generate.secrets.showing_qr_code {
        match app.generate.secrets.focused {
            SecretsFocused::BIP39Mnemonic => {
                components::render_qr_code("BIP39 Mnemonic", &wallet.mnemonic(), inner, frame);
            }
            SecretsFocused::BIP39Passphrase => {
                components::render_qr_code(
                    "BIP39 Passphrase",
                    &app.generate.passphrase.lines().join("\n"),
                    inner,
                    frame,
                );
            }
            SecretsFocused::BIP32RootKey => {
                components::render_qr_code("BIP32 Root Key", &&wallet.root_key(), inner, frame);
            }
            SecretsFocused::BIP39Seed => {
                components::render_qr_code("BIP39 Seed", &wallet.seed(), inner, frame);
            }
            SecretsFocused::FilteredEntropy => {
                components::render_qr_code("Filtered Entropy", &wallet.entropy(), inner, frame);
            }
            SecretsFocused::Fingerprint => {
                components::render_qr_code("Fingerprint", &wallet.fingerprint(), inner, frame);
            }
            SecretsFocused::BinaryChecksum => {
                components::render_qr_code("Binary Checksum", &wallet.checksum(), inner, frame);
            }
        }
    }

    components::render_instructions(
        &[
            ["tab|l/h", "next/previous"],
            ["enter", "qr code"],
            ["c", "copy selection"],
            ["b", "back"],
            ["q", "quit"],
        ],
        layout.instructions,
        frame,
    );
}

pub fn render_addresses(area: Rect, layout: patterns::Layout, app: &mut App, frame: &mut Frame) {
    let block = patterns::block().padding(patterns::content_padding());
    //let inner = block.inner(area);

    frame.render_widget(block, area);

    let [address_area, details_area] = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            if app.generate.show_details {
                Constraint::Percentage(60)
            } else {
                Constraint::Min(0)
            },
            if app.generate.show_details {
                Constraint::Percentage(40)
            } else {
                Constraint::Length(0)
            },
        ])
        .areas(area);

    let wallet = app.generate.wallet.as_ref().unwrap();
    let page = app.generate.addresses_page;
    let list = patterns::list(
        wallet
            .addresses(&app.generate.derivation, 0 + (page * 25), 25)
            .iter()
            .map(|addr| {
                let address = addr.address.to_string();
                let parts = &address.split_at(&address.len() - 4);
                let start_str = parts.0.to_string();
                let end_str = parts.1.to_string();
                ListItem::new(Line::from(vec![
                    Span::raw(format!(
                        "{:<20}",
                        format!("m/{}", app.generate.derivation.path(addr.index))
                    )),
                    Span::from(start_str),
                    Span::from(end_str).bold(),
                ]))
            })
            .collect(),
    );

    frame.render_stateful_widget(
        list.block(
            patterns::titled_block(format!(
                "Addresses [page {}]",
                app.generate.addresses_page + 1
            ))
            .padding(patterns::content_padding()),
        ),
        address_area,
        &mut app.generate.addresses_list,
    );

    if app.generate.show_details {
        frame.render_widget(
            patterns::titled_block("Details").padding(patterns::content_padding()),
            details_area,
        );
    }

    components::render_instructions(
        &[
            ["tab|j/k", "next/previous"],
            ["l/h", "switch pages"],
            ["enter", "details"],
            ["b", "back"],
            ["q", "quit"],
        ],
        layout.instructions,
        frame,
    );
}

pub fn render(frame: &mut Frame, app: &mut App) {
    match &app.generate.screen {
        Screen::Words => words(app, frame),
        Screen::Language => language(app, frame),
        Screen::Passphrase => passphrase(app, frame),
        Screen::Result(_) => result(app, frame),
    }
}

/* { Events } */

pub fn key(app: &mut App, key: KeyEvent) {
    let key_code = match key.code {
        KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
        other => other,
    };

    match &app.generate.screen {
        Screen::Words => match key_code {
            KeyCode::Down | KeyCode::Char('j') => app.generate.words_list.select_next(),
            KeyCode::Up | KeyCode::Char('k') => app.generate.words_list.select_previous(),

            KeyCode::Enter => app.generate.screen = Screen::Language,

            KeyCode::Char('b') => app.current_flow = Flow::Home,
            KeyCode::Char('q') => app.quit = true,

            _ => {}
        },

        Screen::Language => match key_code {
            KeyCode::Down | KeyCode::Char('j') => app.generate.languages_list.select_next(),
            KeyCode::Up | KeyCode::Char('k') => app.generate.languages_list.select_previous(),

            KeyCode::Enter => app.generate.screen = Screen::Passphrase,

            KeyCode::Char('b') => app.generate.screen = Screen::Words,
            KeyCode::Char('q') => app.quit = true,

            _ => {}
        },

        Screen::Passphrase => {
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
                        match wallet::Wallet::generate(
                            app.generate.selected_language(),
                            app.generate.selected_words(),
                            &app.generate.passphrase.lines().join("\n"),
                        ) {
                            Ok(w) => app.generate.wallet = Some(w),
                            Err(err) => {
                                app.error = Some(err.to_string());
                            }
                        }

                        app.generate.screen = Screen::Result(ResultScreen::Secrets);
                        app.generate.focus = Some(Focus::Derivation);
                    }

                    KeyCode::Char('b') => app.generate.screen = Screen::Language,
                    KeyCode::Char('q') => app.quit = true,

                    _ => {}
                }
            }
        }

        Screen::Result(_) => match app.generate.focus {
            Some(Focus::Derivation) => match key_code {
                KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                    app.generate.derivation = app.generate.derivation.next();
                }
                KeyCode::Left | KeyCode::Char('h') => {
                    app.generate.derivation = app.generate.derivation.previous();
                }
                KeyCode::Enter => app.generate.focus = Some(Focus::Page),

                KeyCode::Char('b') => app.generate.screen = Screen::Passphrase,
                KeyCode::Char('q') => app.quit = true,

                _ => {}
            },

            Some(Focus::Page) => match key_code {
                KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                    app.generate.result_screen = app.generate.result_screen.next()
                }
                KeyCode::Left | KeyCode::Char('h') => {
                    app.generate.result_screen = app.generate.result_screen.previous()
                }
                KeyCode::Enter => app.generate.focus = None,

                KeyCode::Char('b') => app.generate.focus = Some(Focus::Derivation),
                KeyCode::Char('q') => app.quit = true,

                _ => {}
            },

            None => match app.generate.result_screen {
                ResultScreen::Secrets => match key_code {
                    KeyCode::Up => {
                        app.generate.details_scroll.offset =
                            app.generate.details_scroll.offset.saturating_sub(1);
                    }
                    KeyCode::Down => {
                        if app.generate.details_scroll.offset
                            < app.generate.details_scroll.max_offset
                        {
                            app.generate.details_scroll.offset += 1;
                        }
                    }

                    KeyCode::Left | KeyCode::Char('h') => {
                        app.generate.secrets.focused = app.generate.secrets.focused.previous();
                    }
                    KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                        app.generate.secrets.focused = app.generate.secrets.focused.next();
                    }
                    KeyCode::Enter => {
                        app.generate.secrets.showing_qr_code =
                            !app.generate.secrets.showing_qr_code;
                    }

                    KeyCode::Char('c') => {
                        let wallet = app.generate.wallet.as_ref().unwrap();
                        let text = match app.generate.secrets.focused {
                            SecretsFocused::BIP39Mnemonic => wallet.mnemonic(),
                            SecretsFocused::BIP39Passphrase => {
                                app.generate.passphrase.lines().join("\n")
                            }
                            SecretsFocused::BIP32RootKey => wallet.root_key(),
                            SecretsFocused::BIP39Seed => wallet.seed(),
                            SecretsFocused::FilteredEntropy => wallet.entropy(),
                            SecretsFocused::Fingerprint => wallet.fingerprint(),
                            SecretsFocused::BinaryChecksum => wallet.checksum(),
                        };

                        app.clipboard.as_mut().unwrap().set_text(text).unwrap();
                    }

                    KeyCode::Char('b') => app.generate.focus = Some(Focus::Page),
                    KeyCode::Char('q') => app.quit = true,

                    _ => {}
                },

                ResultScreen::Addresses => match key_code {
                    KeyCode::Down | KeyCode::Char('j') => app.generate.addresses_list.select_next(),
                    KeyCode::Up | KeyCode::Char('k') => {
                        app.generate.addresses_list.select_previous()
                    }

                    KeyCode::Right | KeyCode::Char('l') => app.generate.addresses_page += 1,
                    KeyCode::Left | KeyCode::Char('h') => {
                        app.generate.addresses_page = app.generate.addresses_page.saturating_sub(1)
                    }
                    KeyCode::Enter => app.generate.show_details = !app.generate.show_details,

                    KeyCode::Char('b') => app.generate.focus = Some(Focus::Page),
                    KeyCode::Char('q') => app.quit = true,

                    _ => {}
                },
            },
        },
    }
}

pub fn mouse(app: &mut App, mouse: MouseEvent) {
    match &app.generate.result_screen {
        ResultScreen::Secrets => match mouse.kind {
            MouseEventKind::ScrollUp => {
                app.generate.details_scroll.offset =
                    app.generate.details_scroll.offset.saturating_sub(1);
            }
            MouseEventKind::ScrollDown => {
                if app.generate.details_scroll.offset < app.generate.details_scroll.max_offset {
                    app.generate.details_scroll.offset += 1;
                }
            }

            _ => {}
        },

        ResultScreen::Addresses => match mouse.kind {
            MouseEventKind::ScrollUp => {
                //app.home.scroll.offset = app.generate.derivation_scroll.offset.saturating_sub(1);
            }
            MouseEventKind::ScrollDown => {
                //if app.home.scroll.offset < app.home.scroll.max_offset {
                //    app.home.scroll.offset += 1;
                //}
            }

            _ => {}
        },
    }
}
