use crate::{
    app::App,
    flows::generate::state::Focus,
    interface::{
        components, lines, popups,
        style::{self, AppLayout},
    },
    prelude::*,
    wallet::Derivation,
};

#[derive(Copy, Clone, PartialEq)]
pub enum Focused {
    Mnemonic,
    Passphrase,
    BIP32RootKey,
    ExtendedPrivKey,
    ExtendedPubKey,
    Seed,
    FilteredEntropy,
    RawBinary,
    Fingerprint,
    Checksum,
}

impl Focused {
    const ALL: &'static [Focused] = &[
        Self::Mnemonic,
        Self::Passphrase,
        Self::BIP32RootKey,
        Self::ExtendedPrivKey,
        Self::ExtendedPubKey,
        Self::Seed,
        Self::FilteredEntropy,
        Self::RawBinary,
        Self::Fingerprint,
        Self::Checksum,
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

pub struct State {
    pub focused: Focused,
    pub showing_qr_code: bool,
}

pub fn render(area: Rect, layout: AppLayout, app: &mut App, frame: &mut Frame) {
    if let Some(derivation) = Derivation::ALL.get(app.generate.derivation_buttons.focus) {
        let block = style::focused_block(app.generate.focus == None, style::color());
        let inner = block.inner(area);

        let wallet = &app.generate.wallet.as_ref().unwrap();

        let words: Vec<_> = wallet.bip39_mnemonic.words().collect();
        let mid = words.len().div_ceil(2);
        let mut text = Text::default();

        let focused = &app.generate.secrets.focused;

        text.push_line(lines::selection(
            "Mnemonic",
            matches!(focused, Focused::Mnemonic),
        ));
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

            text.push_line(lines::branch(
                Line::from(spans).to_string(),
                (i + 1) >= mid,
                false,
            ))
        }
        text.push_line("");
        if !&app.generate.passphrase.is_empty() {
            text.push_line(lines::selection(
                "Passphrase",
                matches!(focused, Focused::Passphrase),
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

                text.push_line(lines::branch(line, is_last, false));
            }
        } else {
            text.push_line(lines::selection(
                "No Passphrase",
                matches!(focused, Focused::Passphrase),
            ));
        }

        text.push_line("");
        text.push_line(lines::selection(
            "BIP32 Root Key",
            matches!(focused, Focused::BIP32RootKey),
        ));
        text.push_line(lines::branch(wallet.bip32_root_key(), true, false));

        text.push_line("");
        text.push_line(lines::selection(
            "Extended Private Key",
            matches!(focused, Focused::ExtendedPrivKey),
        ));
        text.push_line(lines::branch(
            wallet.extended_priv_key(*derivation),
            true,
            false,
        ));

        text.push_line("");
        text.push_line(lines::selection(
            "Extended Public Key",
            matches!(focused, Focused::ExtendedPubKey),
        ));
        text.push_line(lines::branch(
            wallet.extended_pub_key(*derivation),
            true,
            false,
        ));

        text.push_line("");
        text.push_line(lines::selection("Seed", matches!(focused, Focused::Seed)));
        text.push_line(lines::branch(wallet.seed(), true, false));

        text.push_line("");
        text.push_line(lines::selection(
            "Filtered Entropy",
            matches!(focused, Focused::FilteredEntropy),
        ));
        text.push_line(lines::branch(wallet.entropy(), true, false));

        text.push_line("");
        text.push_line(lines::selection(
            "Raw Binary",
            matches!(focused, Focused::RawBinary),
        ));
        text.push_line(lines::branch(wallet.raw_binary(), true, false));

        text.push_line("");
        text.push_line(lines::selection(
            "Fingerprint",
            matches!(focused, Focused::Fingerprint),
        ));
        text.push_line(lines::branch(wallet.fingerprint(), true, false));

        text.push_line("");
        text.push_line(lines::selection(
            "Checksum",
            matches!(focused, Focused::Checksum),
        ));
        text.push_line(lines::branch(wallet.checksum(), true, false));

        components::render_scrollable_text(
            &text,
            &mut app.generate.details_scroll,
            block,
            area,
            frame,
        );

        if app.generate.secrets.showing_qr_code {
            match app.generate.secrets.focused {
                Focused::Mnemonic => {
                    components::render_qr_code("Mnemonic", &wallet.mnemonic(), inner, frame);
                }
                Focused::Passphrase => {
                    components::render_qr_code(
                        "BIP39 Passphrase",
                        &app.generate.passphrase.lines().join("\n"),
                        inner,
                        frame,
                    );
                }
                Focused::BIP32RootKey => {
                    components::render_qr_code(
                        "BIP32 Root Key",
                        &wallet.bip32_root_key(),
                        inner,
                        frame,
                    );
                }
                Focused::ExtendedPrivKey => {
                    components::render_qr_code(
                        "Extended Private Key",
                        &wallet.extended_priv_key(*derivation),
                        inner,
                        frame,
                    );
                }
                Focused::ExtendedPubKey => {
                    components::render_qr_code(
                        "Extended Public Key",
                        &wallet.extended_pub_key(*derivation),
                        inner,
                        frame,
                    );
                }
                Focused::Seed => {
                    components::render_qr_code("Seed", &wallet.seed(), inner, frame);
                }
                Focused::FilteredEntropy => {
                    components::render_qr_code("Entropy", &wallet.entropy(), inner, frame);
                }
                Focused::RawBinary => {
                    components::render_qr_code("Raw Binary", &wallet.raw_binary(), inner, frame);
                }
                Focused::Fingerprint => {
                    components::render_qr_code("Fingerprint", &wallet.fingerprint(), inner, frame);
                }
                Focused::Checksum => {
                    components::render_qr_code("Checksum", &wallet.checksum(), inner, frame);
                }
            }
        }

        components::render_instructions(
            &[
                ["←/→", "Navigate"],
                ["Enter", "QR code"],
                ["c", "Copy value"],
                ["Esq", "Back"],
                ["q", "Quit"],
            ],
            layout.instructions,
            frame,
        );
    }
}

pub fn key(key_code: KeyCode, app: &mut App) {
    if let Some(derivation) = Derivation::ALL.get(app.generate.derivation_buttons.focus) {
        match key_code {
            KeyCode::Up => {
                app.generate.details_scroll.offset =
                    app.generate.details_scroll.offset.saturating_sub(1);
            }
            KeyCode::Down => {
                app.generate.details_scroll.offset = app
                    .generate
                    .details_scroll
                    .offset
                    .saturating_add(1)
                    .min(app.generate.details_scroll.max_offset);
            }

            KeyCode::Left | KeyCode::Char('h') => {
                app.generate.secrets.focused = app.generate.secrets.focused.previous();
            }
            KeyCode::Right | KeyCode::Char('l') => {
                app.generate.secrets.focused = app.generate.secrets.focused.next();
            }
            KeyCode::Enter => {
                app.generate.secrets.showing_qr_code = !app.generate.secrets.showing_qr_code;
            }

            KeyCode::Char('c') => {
                let wallet = app.generate.wallet.as_ref().unwrap();
                let text = match app.generate.secrets.focused {
                    Focused::Mnemonic => wallet.mnemonic(),
                    Focused::Passphrase => app.generate.passphrase.lines().join("\n"),
                    Focused::BIP32RootKey => wallet.bip32_root_key(),
                    Focused::ExtendedPrivKey => wallet.extended_priv_key(*derivation),
                    Focused::ExtendedPubKey => wallet.extended_pub_key(*derivation),
                    Focused::Seed => wallet.seed(),
                    Focused::FilteredEntropy => wallet.entropy(),
                    Focused::RawBinary => wallet.raw_binary(),
                    Focused::Fingerprint => wallet.fingerprint(),
                    Focused::Checksum => wallet.checksum(),
                };

                app.clipboard.as_mut().unwrap().set_text(text).unwrap();
                app.popup = popups::copied();
            }

            KeyCode::Esc | KeyCode::Char('b') => app.generate.focus = Some(Focus::Screen),
            KeyCode::Char('q') => app.popup = popups::quit(),

            _ => {}
        }
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
    match mouse_kind {
        MouseEventKind::ScrollUp => {
            app.generate.details_scroll.offset =
                app.generate.details_scroll.offset.saturating_sub(1);
        }
        MouseEventKind::ScrollDown => {
            app.generate.details_scroll.offset = app
                .generate
                .details_scroll
                .offset
                .saturating_add(1)
                .min(app.generate.details_scroll.max_offset);
        }

        _ => {}
    }
}
