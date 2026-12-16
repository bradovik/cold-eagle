use crate::{
    app::App,
    interface::{
        components,
        layout::AppLayout,
        popups::{Popup, PopupKind},
        style::{self},
    },
    prelude::*,
    screens::generate::result::SecretsFocus,
};

pub fn render(area: Rect, layout: AppLayout, app: &mut App, frame: &mut Frame) {
    let derivation = app.generate.result_screen.derivation;

    let block = style::titled_block(Line::from("Secrets"), style::ACCENT);

    let wallet = &app.generate.wallet.as_ref().unwrap();

    let words: Vec<_> = wallet.bip39_mnemonic.words().collect();
    let mid = words.len().div_ceil(2);
    let focus = &app.generate.result_screen.secrets_page.focus;

    let mut text = Text::default();

    let style = if matches!(focus, SecretsFocus::Mnemonic) {
        Style::default().reversed()
    } else {
        Style::default()
    };
    text.push_line(Line::from("Mnemonic").style(style).bold());
    for i in 0..mid {
        let mut spans = vec![Span::raw(format!(
            "{:2}. {:<width$}",
            i + 1,
            words[i],
            width = words.iter().take(mid).map(|w| w.len()).max().unwrap_or(0) + 2
        ))];

        if let Some(right) = words.get(i + mid) {
            spans.push(Span::raw(format!("{:2}. {}", i + mid + 1, right)));
        }

        text.push_line(Line::from(spans).style(style))
    }
    text.push_line("");
    if !&app.generate.passphrase_screen.text_area.is_empty() {
        let style = if matches!(focus, SecretsFocus::Passphrase) {
            Style::default().reversed()
        } else {
            Style::default()
        };

        text.push_line(Line::from("Passphrase").style(style).bold());
        let lines = app.generate.passphrase_screen.text_area.lines();
        for (i, l) in lines.iter().enumerate() {
            let line = if lines.len() == 1 {
                format!(r#""{}""#, l)
            } else if i == 0 {
                format!(r#""{}"#, l)
            } else if i == app.generate.passphrase_screen.text_area.lines().len() - 1 {
                format!(r#"{}""#, l)
            } else {
                l.to_string()
            };

            text.push_line(Line::from(line).style(style));
        }
    } else {
        let style = if matches!(focus, SecretsFocus::Passphrase) {
            Style::default().reversed()
        } else {
            Style::default()
        };

        text.push_line(Line::from("No Passphrase").style(style).bold());
    }

    let fields = [
        (
            SecretsFocus::BIP32RootKey,
            "BIP32 Root Key",
            wallet.bip32_root_key(),
        ),
        (
            SecretsFocus::ExtendedPrivKey,
            "Extended Private Key",
            wallet.extended_priv_key(derivation),
        ),
        (
            SecretsFocus::ExtendedPubKey,
            "Extended Public Key",
            wallet.extended_pub_key(derivation),
        ),
        (SecretsFocus::Seed, "Seed", wallet.seed()),
        (
            SecretsFocus::FilteredEntropy,
            "Filtered Entropy",
            wallet.entropy(),
        ),
        (SecretsFocus::RawBinary, "Raw Binary", wallet.raw_binary()),
        (
            SecretsFocus::Fingerprint,
            "Fingerprint",
            wallet.fingerprint(),
        ),
        (SecretsFocus::Checksum, "Checksum", wallet.checksum()),
    ];

    for (field, title, value) in fields {
        let style = if *focus == field {
            Style::default().reversed()
        } else {
            Style::default()
        };

        text.push_line("");
        text.push_line(Line::from(title).style(style).bold());
        text.push_line(Line::from(value).style(style));
    }

    components::scrollable_text(
        &text,
        &mut app.generate.result_screen.secrets_page.scroll,
        block,
        area,
        frame,
    );

    components::instructions(
        &[
            ["J/K", "Navigate"],
            ["Enter", "QR code"],
            ["C", "Copy value"],
            ["]/[", "Derivation"],
            ["Tab", "Page"],
            ["Esq", "Back"],
            ["Q", "Quit"],
        ],
        layout.instructions,
        frame,
    );

    if app.generate.result_screen.secrets_page.focused {
        match app.generate.result_screen.secrets_page.focus {
            SecretsFocus::Mnemonic => {
                components::render_qr_code(Line::from("Mnemonic"), &wallet.mnemonic(), frame);
            }
            SecretsFocus::Passphrase => {
                components::render_qr_code(
                    Line::from("BIP39 Passphrase"),
                    &app.generate.passphrase_screen.text_area.lines().join("\n"),
                    frame,
                );
            }
            SecretsFocus::BIP32RootKey => {
                components::render_qr_code(
                    Line::from("BIP32 Root Key"),
                    &wallet.bip32_root_key(),
                    frame,
                );
            }
            SecretsFocus::ExtendedPrivKey => {
                components::render_qr_code(
                    Line::from("Extended Private Key"),
                    &wallet.extended_priv_key(derivation),
                    frame,
                );
            }
            SecretsFocus::ExtendedPubKey => {
                components::render_qr_code(
                    Line::from("Extended Public Key"),
                    &wallet.extended_pub_key(derivation),
                    frame,
                );
            }
            SecretsFocus::Seed => {
                components::render_qr_code(Line::from("Seed"), &wallet.seed(), frame);
            }
            SecretsFocus::FilteredEntropy => {
                components::render_qr_code(Line::from("Entropy"), &wallet.entropy(), frame);
            }
            SecretsFocus::RawBinary => {
                components::render_qr_code(Line::from("Raw Binary"), &wallet.raw_binary(), frame);
            }
            SecretsFocus::Fingerprint => {
                components::render_qr_code(Line::from("Fingerprint"), &wallet.fingerprint(), frame);
            }
            SecretsFocus::Checksum => {
                components::render_qr_code(Line::from("Checksum"), &wallet.checksum(), frame);
            }
        }
    }
}

pub fn key(key_code: KeyCode, app: &mut App) {
    if app.generate.result_screen.secrets_page.focused {
        match key_code {
            KeyCode::Esc | KeyCode::Enter | KeyCode::Backspace => {
                app.generate.result_screen.secrets_page.focused = false;
            }
            _ => {}
        }
        return;
    }

    match key_code {
        KeyCode::Down => app.generate.result_screen.secrets_page.scroll.down(),
        KeyCode::Up => app.generate.result_screen.secrets_page.scroll.up(),

        KeyCode::Char('j') => {
            app.generate.result_screen.secrets_page.focus =
                app.generate.result_screen.secrets_page.focus.next();
        }
        KeyCode::Char('k') => {
            app.generate.result_screen.secrets_page.focus =
                app.generate.result_screen.secrets_page.focus.previous();
        }
        KeyCode::Enter => app.generate.result_screen.secrets_page.focused = true,

        KeyCode::Char('c') => {
            let derivation = app.generate.result_screen.derivation;

            let wallet = app.generate.wallet.as_ref().unwrap();
            let text = match app.generate.result_screen.secrets_page.focus {
                SecretsFocus::Mnemonic => wallet.mnemonic(),
                SecretsFocus::Passphrase => {
                    app.generate.passphrase_screen.text_area.lines().join("\n")
                }
                SecretsFocus::BIP32RootKey => wallet.bip32_root_key(),
                SecretsFocus::ExtendedPrivKey => wallet.extended_priv_key(derivation),
                SecretsFocus::ExtendedPubKey => wallet.extended_pub_key(derivation),
                SecretsFocus::Seed => wallet.seed(),
                SecretsFocus::FilteredEntropy => wallet.entropy(),
                SecretsFocus::RawBinary => wallet.raw_binary(),
                SecretsFocus::Fingerprint => wallet.fingerprint(),
                SecretsFocus::Checksum => wallet.checksum(),
            };

            app.clipboard.as_mut().unwrap().set_text(text).unwrap();
            app.popup = Some(Popup::default(PopupKind::Success, "Copied to clipboard!"));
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
