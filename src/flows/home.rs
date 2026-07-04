use crate::app::scroll::ScrollState;
use crate::prelude::*;
use crate::{
    app::{App, Flow, popup},
    interface::{
        components,
        lines::{self, Status},
        patterns,
    },
};

pub struct HomeState {
    pub scroll: ScrollState,
}
impl HomeState {
    pub fn new() -> Self {
        Self {
            scroll: ScrollState {
                offset: 0,
                max_offset: 0,
            },
        }
    }
}

pub fn render(frame: &mut Frame, app: &mut App) {
    let layout = patterns::layout(frame.area());

    components::render_navigation(&["Home"], ">", 0, layout.navigation, frame);

    let content = Text::from(vec![
        Line::raw(r#"    ____     _____"#)
            .fg(patterns::accent_color())
            .bold(),
        Line::raw(r#"   /  \  _.-'_.-' "#)
            .fg(patterns::accent_color())
            .bold(),
        Line::raw(r#"   \  _\/   _/    "#)
            .fg(patterns::accent_color())
            .bold(),
        Line::raw(r#" ___)/   __<      "#)
            .fg(patterns::accent_color())
            .bold(),
        Line::from(vec![
            Span::raw(r#"<'-;:\_  _\   "#)
                .fg(patterns::accent_color())
                .bold(),
            Span::raw("Welcome to:"),
        ]),
        Line::from(vec![
            Span::raw(r#"    '; \_\    "#)
                .fg(patterns::accent_color())
                .bold(),
            Span::raw(format!(
                " {} v{} ",
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION")
            ))
            .style(patterns::bg_style()),
        ])
        .bold(),
        Line::raw(r#"      >/-,\       "#)
            .fg(patterns::accent_color())
            .bold(),
        Line::raw(r#"    ""`  |_\      "#)
            .fg(patterns::accent_color())
            .bold(),
        Line::raw(""),
        lines::status(
            Status::Info(Color::default()),
            "Inspired by the functionalities of Ian Coleman (BIP-39)",
            false,
        ),
        lines::status(
            Status::Info(Color::default()),
            "Your mnemonic in multiple languages and derivation path's",
            false,
        ),
        lines::status(Status::Success, "You only need a terminal :)", false),
        Line::from(""),
        lines::status(Status::Bullet(Color::default()), "Offline Usage", true),
        lines::branch(
            "You can use this tool without having to be online",
            true,
            false,
        ),
        Line::raw(""),
        lines::status(Status::Bullet(Color::Yellow), "Official Repository", false),
        lines::branch("github.com/soon...", true, false),
        Line::from(""),
        lines::status(Status::Bullet(Color::Green), "Libraries", true),
        lines::branch(
            "bitcoin → https://github.com/rust-bitcoin/rust-bitcoin",
            false,
            false,
        ),
        lines::branch(
            "bip39 → https://github.com/rust-bitcoin/rust-bip39",
            true,
            false,
        ),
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

            'q' => app.popup = popup::quit(),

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
