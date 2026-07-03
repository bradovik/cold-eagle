use crate::prelude::*;

use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseEvent, MouseEventKind};

pub fn render(frame: &mut Frame, app: &mut App) {
    let layout = patterns::layout(frame.area());

    components::render_navigation(&["Home"], ">", 0, layout.navigation, frame);

    let content = Text::from(vec![
        Line::raw(r#"    ____     _____"#).bold().yellow(),
        Line::raw(r#"   /  \  _.-'_.-' "#).bold().yellow(),
        Line::raw(r#"   \  _\/   _/    "#).bold().yellow(),
        Line::raw(r#" ___)/   __<      "#).bold().yellow(),
        Line::from(vec![
            Span::raw(r#"<'-;:\_  _\   "#).bold().yellow(),
            Span::raw("Welcome to:"),
        ]),
        Line::from(vec![
            Span::raw(r#"    '; \_\    "#).bold().yellow(),
            Span::raw(format!(
                " {} v{} ",
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION")
            ))
            .black()
            .on_yellow(),
        ])
        .bold(),
        Line::raw(r#"      >/-,\       "#).bold().yellow(),
        Line::raw(r#"    ""`  |_\      "#).bold().yellow(),
        Line::raw(""),
        lines::status(
            Status::Info(Color::Yellow),
            "Inspired by the functionalities of Ian Coleman (BIP-39)",
            false,
        ),
        Line::raw(""),
        lines::status(Status::Bullet(Color::Yellow), "Official repository", false),
        lines::branch("github.com/victorhonos/naked-eagle", true, false),
        Line::from(""),
        lines::status(Status::Bullet(Color::Green), "Security Reminders", true),
        lines::branch(
            "Use this tool on an offline computer whenever possible",
            false,
            false,
        ),
        lines::branch(
            "This tool stores no data. Back up everything yourself",
            false,
            false,
        ),
        lines::branch(
            "Never share or photograph your mnemonic or private keys",
            false,
            false,
        ),
        lines::branch(
            "Every mnemonic must contain a valid BIP39 checksum",
            false,
            false,
        ),
        lines::branch(
            "Verify addresses before receiving or sending funds",
            true,
            false,
        ),
        Line::from(""),
        lines::status(Status::Bullet(Color::White), "Why Offline?", true),
        lines::branch("Offline generation reduces your for hackers", true, false),
        Line::from(""),
        lines::status(Status::Success, "Mnemonic in multiple languages", false),
        lines::status(Status::Success, "Multiple derivation paths", false),
        lines::status(Status::Success, "You only need a terminal :)", true),
    ]);

    components::render_scrollable_text(
        &content,
        &mut app.home.scroll,
        patterns::titled_block("Content").padding(patterns::content_padding()),
        layout.content,
        frame,
    );

    components::render_instructions(
        &[["g", "Generate"], ["i", "Import"], ["q", "Quit"]],
        layout.instructions,
        frame,
    );
}

/* { Events } */

pub fn key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Down | KeyCode::Char('j') => {
            app.home.scroll.offset = app
                .home
                .scroll
                .offset
                .saturating_add(1)
                .min(app.home.scroll.max_offset);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.home.scroll.offset = app.home.scroll.offset.saturating_sub(1);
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
        MouseEventKind::ScrollDown => {
            app.home.scroll.offset = app
                .home
                .scroll
                .offset
                .saturating_add(1)
                .min(app.home.scroll.max_offset);
        }
        MouseEventKind::ScrollUp => {
            app.home.scroll.offset = app.home.scroll.offset.saturating_sub(1);
        }

        _ => {}
    }
}
