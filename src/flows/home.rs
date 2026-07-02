use crate::prelude::*;

use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseEvent, MouseEventKind};

pub fn render(frame: &mut Frame, app: &mut App) {
    let layout = patterns::layout(frame.area());

    components::render_navigation(&["Home"], ">", 0, layout.navigation, frame);

    let content = Text::from(vec![
        Line::from(r#"    ____     _____"#).bold().yellow(),
        Line::from(r#"   /  \  _.-'_.-' "#).bold().yellow(),
        Line::from(r#"   \  _\/   _/    "#).bold().yellow(),
        Line::from(r#" ___)/   __<      "#).bold().yellow(),
        Line::from(vec![
            Span::from(r#"<'-;:\_  _\   "#).bold().yellow(),
            Span::from("Welcome to:"),
        ]),
        Line::from(vec![
            Span::from(r#"    '; \_\    "#).bold().yellow(),
            Span::from(format!(
                " {} v{} ",
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION")
            ))
            .black()
            .on_yellow(),
        ])
        .bold(),
        Line::from(r#"      >/-,\       "#).bold().yellow(),
        Line::from(r#"    ""`  |_\      "#).bold().yellow(),
        Line::from(""),
        Line::from(message::info(
            "Inspired by the functionalities of Ian Coleman (BIP-39)",
            Color::Yellow,
            false,
        )),
        Line::from(""),
        Line::from(message::parent(
            "Official open-source repository",
            Color::Yellow,
            false,
        )),
        Line::from(message::child(
            "github.com/victorhonos/naked-eagle",
            false,
            true,
        )),
        Line::from(""),
        Line::from(message::parent("Security Reminders", Color::Green, true)),
        Line::from(message::child(
            "Use this tool on an offline computer whenever possible",
            false,
            false,
        )),
        Line::from(message::child(
            "Tails OS is recommended for maximum privacy and security",
            false,
            false,
        )),
        Line::from(message::child(
            "Never share or photograph your mnemonic or private keys",
            false,
            false,
        )),
        Line::from(message::child(
            "Every mnemonic must contain a valid BIP39 checksum",
            false,
            false,
        )),
        Line::from(message::child(
            "Verify addresses before receiving or sending funds",
            false,
            false,
        )),
        Line::from(message::child(
            "This tool stores no data. Back up everything yourself",
            false,
            true,
        )),
        Line::from(""),
        Line::from(message::parent("Why Offline?", Color::White, true)),
        Line::from(message::child(
            "Offline generation reduces your for hackers",
            false,
            true,
        )),
        Line::from(""),
        Line::from(message::success("Mnemonic in multiple languages", false)),
        Line::from(message::success("Multiple derivation paths", false)),
        Line::from(message::success("You only need a terminal :)", true)),
    ]);

    components::render_scrollable_text(
        &content,
        &mut app.home.scroll,
        patterns::titled_block("Content").padding(patterns::content_padding()),
        layout.content,
        frame,
    );

    components::render_instructions(
        &[["g", "generate"], ["i", "import"], ["q", "quit"]],
        layout.instructions,
        frame,
    );
}

/* { Events } */

pub fn key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Up => {
            app.home.scroll.offset = app.home.scroll.offset.saturating_sub(1);
        }
        KeyCode::Down => {
            if app.home.scroll.offset < app.home.scroll.max_offset {
                app.home.scroll.offset += 1;
            }
        }

        KeyCode::Char(c) => match c.to_ascii_lowercase() {
            'g' => app.current_flow = Flow::Generate,
            'i' => app.current_flow = Flow::Import,

            'q' => app.quit = true,

            _ => {}
        },

        _ => {}
    }
}

pub fn mouse(app: &mut App, mouse: MouseEvent) {
    match mouse.kind {
        MouseEventKind::ScrollUp => {
            app.home.scroll.offset = app.home.scroll.offset.saturating_sub(1);
        }
        MouseEventKind::ScrollDown => {
            if app.home.scroll.offset < app.home.scroll.max_offset {
                app.home.scroll.offset += 1;
            }
        }

        _ => {}
    }
}
