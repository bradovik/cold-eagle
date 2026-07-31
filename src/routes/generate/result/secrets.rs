use crate::{
    app::App,
    interface::{
        components,
        line::{self, Branch},
        popups::{Popup, PopupKind},
        style::{self, AppLayout},
    },
    prelude::*,
    routes::generate::result::SecretsFocus,
    wallet::Derivation,
};

pub fn render(area: Rect, layout: AppLayout, app: &mut App, frame: &mut Frame) {
    if let Some(derivation) = Derivation::ALL.get(app.generate.result_screen.derivation.focus) {
        let block = style::focused_titled_block(
            Line::from(" Secrets "),
            !app.generate.result_screen.secrets_page.focused,
            style::default_color(),
        );
        let inner = block.inner(area);

        let wallet = &app.generate.wallet.as_ref().unwrap();

        let words: Vec<_> = wallet.bip39_mnemonic.words().collect();
        let mid = words.len().div_ceil(2);
        let focus = &app.generate.result_screen.secrets_page.focus;

        let mut text = Text::default();
        text.push_line(line::selection(
            "Mnemonic",
            matches!(focus, SecretsFocus::Mnemonic),
        ));
        for i in 0..mid {
            let mut spans = vec![Span::raw(format!(
                "{:>2}. {:<width$}",
                i + 1,
                words[i],
                width = words.iter().map(|w| w.len()).max().unwrap_or(0) + 1
            ))];

            if let Some(right) = words.get(i + mid) {
                spans.push(Span::raw(format!("{:>2}. {}", i + mid + 1, right)));
            }

            text.push_line(line::branch(
                if (i + 1) >= mid {
                    Branch::Last
                } else {
                    Branch::Middle
                },
                Line::from(spans).to_string(),
                Color::Yellow,
                false,
            ))
        }
        text.push_line("");
        if !&app.generate.passphrase_screen.text_area.is_empty() {
            text.push_line(line::selection(
                "Passphrase",
                matches!(focus, SecretsFocus::Passphrase),
            ));
            let lines = app.generate.passphrase_screen.text_area.lines();
            for (i, l) in lines.iter().enumerate() {
                let mut is_last = true;
                let line = if lines.len() == 1 {
                    format!(r#""{}""#, l)
                } else if i == 0 {
                    is_last = false;
                    format!(r#""{}"#, l)
                } else if i == app.generate.passphrase_screen.text_area.lines().len() - 1 {
                    format!(r#"{}""#, l)
                } else {
                    is_last = false;
                    l.to_string()
                };

                text.push_line(line::branch(
                    if is_last {
                        Branch::Last
                    } else {
                        Branch::Middle
                    },
                    line,
                    Color::Red,
                    false,
                ));
            }
        } else {
            text.push_line(line::selection(
                "No Passphrase",
                matches!(focus, SecretsFocus::Passphrase),
            ));
        }

        text.push_line("");
        text.push_line(line::selection(
            "BIP32 Root Key",
            matches!(focus, SecretsFocus::BIP32RootKey),
        ));
        text.push_line(line::branch(
            Branch::Last,
            wallet.bip32_root_key(),
            Color::Yellow,
            false,
        ));

        text.push_line("");
        text.push_line(line::selection(
            "Extended Private Key",
            matches!(focus, SecretsFocus::ExtendedPrivKey),
        ));
        text.push_line(line::branch(
            Branch::Last,
            wallet.extended_priv_key(*derivation),
            Color::Yellow,
            false,
        ));

        text.push_line("");
        text.push_line(line::selection(
            "Extended Public Key",
            matches!(focus, SecretsFocus::ExtendedPubKey),
        ));
        text.push_line(line::branch(
            Branch::Last,
            wallet.extended_pub_key(*derivation),
            Color::Blue,
            false,
        ));

        text.push_line("");
        text.push_line(line::selection("Seed", matches!(focus, SecretsFocus::Seed)));
        text.push_line(line::branch(
            Branch::Last,
            wallet.seed(),
            Color::LightYellow,
            false,
        ));

        text.push_line("");
        text.push_line(line::selection(
            "Filtered Entropy",
            matches!(focus, SecretsFocus::FilteredEntropy),
        ));
        text.push_line(line::branch(
            Branch::Last,
            wallet.entropy(),
            Color::LightYellow,
            false,
        ));

        text.push_line("");
        text.push_line(line::selection(
            "Raw Binary",
            matches!(focus, SecretsFocus::RawBinary),
        ));
        text.push_line(line::branch(
            Branch::Last,
            wallet.raw_binary(),
            Color::LightYellow,
            false,
        ));

        text.push_line("");
        text.push_line(line::selection(
            "Fingerprint",
            matches!(focus, SecretsFocus::Fingerprint),
        ));
        text.push_line(line::branch(
            Branch::Last,
            wallet.fingerprint(),
            Color::LightMagenta,
            false,
        ));

        text.push_line("");
        text.push_line(line::selection(
            "Checksum",
            matches!(focus, SecretsFocus::Checksum),
        ));
        text.push_line(line::branch(
            Branch::Last,
            wallet.checksum(),
            Color::LightGreen,
            false,
        ));

        components::scrollable_text(
            &text,
            &mut app.generate.result_screen.secrets_page.scroll,
            block,
            area,
            frame,
        );

        if app.generate.result_screen.secrets_page.focused {
            match app.generate.result_screen.secrets_page.focus {
                SecretsFocus::Mnemonic => {
                    components::render_qr_code(
                        Line::from("Mnemonic"),
                        &wallet.mnemonic(),
                        inner,
                        frame,
                    );
                }
                SecretsFocus::Passphrase => {
                    components::render_qr_code(
                        Line::from("BIP39 Passphrase"),
                        &app.generate.passphrase_screen.text_area.lines().join("\n"),
                        inner,
                        frame,
                    );
                }
                SecretsFocus::BIP32RootKey => {
                    components::render_qr_code(
                        Line::from("BIP32 Root Key"),
                        &wallet.bip32_root_key(),
                        inner,
                        frame,
                    );
                }
                SecretsFocus::ExtendedPrivKey => {
                    components::render_qr_code(
                        Line::from("Extended Private Key"),
                        &wallet.extended_priv_key(*derivation),
                        inner,
                        frame,
                    );
                }
                SecretsFocus::ExtendedPubKey => {
                    components::render_qr_code(
                        Line::from("Extended Public Key"),
                        &wallet.extended_pub_key(*derivation),
                        inner,
                        frame,
                    );
                }
                SecretsFocus::Seed => {
                    components::render_qr_code(Line::from("Seed"), &wallet.seed(), inner, frame);
                }
                SecretsFocus::FilteredEntropy => {
                    components::render_qr_code(
                        Line::from("Entropy"),
                        &wallet.entropy(),
                        inner,
                        frame,
                    );
                }
                SecretsFocus::RawBinary => {
                    components::render_qr_code(
                        Line::from("Raw Binary"),
                        &wallet.raw_binary(),
                        inner,
                        frame,
                    );
                }
                SecretsFocus::Fingerprint => {
                    components::render_qr_code(
                        Line::from("Fingerprint"),
                        &wallet.fingerprint(),
                        inner,
                        frame,
                    );
                }
                SecretsFocus::Checksum => {
                    components::render_qr_code(
                        Line::from("Checksum"),
                        &wallet.checksum(),
                        inner,
                        frame,
                    );
                }
            }
        }

        components::instructions(
            &[
                ["←/→", "Navigate"],
                ["Enter", "QR code"],
                ["c", "Copy value"],
                ["]/[", "Derivation"],
                ["Tab", "Page"],
                ["Esq", "Back"],
                ["q", "Quit"],
            ],
            layout.instructions,
            frame,
        );
    }
}

pub fn key(key_code: KeyCode, app: &mut App) {
    match key_code {
        KeyCode::Down => app.generate.result_screen.secrets_page.scroll.down(),
        KeyCode::Up => app.generate.result_screen.secrets_page.scroll.up(),

        KeyCode::Right | KeyCode::Char('l') => {
            app.generate.result_screen.secrets_page.focus =
                app.generate.result_screen.secrets_page.focus.next();
        }
        KeyCode::Left | KeyCode::Char('h') => {
            app.generate.result_screen.secrets_page.focus =
                app.generate.result_screen.secrets_page.focus.previous();
        }
        KeyCode::Enter => {
            app.generate.result_screen.secrets_page.focused =
                !app.generate.result_screen.secrets_page.focused;
        }

        KeyCode::Char('c') => {
            if let Some(derivation) =
                Derivation::ALL.get(app.generate.result_screen.derivation.focus)
            {
                let wallet = app.generate.wallet.as_ref().unwrap();
                let text = match app.generate.result_screen.secrets_page.focus {
                    SecretsFocus::Mnemonic => wallet.mnemonic(),
                    SecretsFocus::Passphrase => {
                        app.generate.passphrase_screen.text_area.lines().join("\n")
                    }
                    SecretsFocus::BIP32RootKey => wallet.bip32_root_key(),
                    SecretsFocus::ExtendedPrivKey => wallet.extended_priv_key(*derivation),
                    SecretsFocus::ExtendedPubKey => wallet.extended_pub_key(*derivation),
                    SecretsFocus::Seed => wallet.seed(),
                    SecretsFocus::FilteredEntropy => wallet.entropy(),
                    SecretsFocus::RawBinary => wallet.raw_binary(),
                    SecretsFocus::Fingerprint => wallet.fingerprint(),
                    SecretsFocus::Checksum => wallet.checksum(),
                };

                app.clipboard.as_mut().unwrap().set_text(text).unwrap();
                app.popup = Some(Popup::default(PopupKind::Success, "Copied to clipboard!"));
            }
        }

        _ => {}
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
    match mouse_kind {
        MouseEventKind::ScrollDown => app.generate.result_screen.secrets_page.scroll.down(),
        MouseEventKind::ScrollUp => app.generate.result_screen.secrets_page.scroll.up(),

        _ => {}
    }
}
