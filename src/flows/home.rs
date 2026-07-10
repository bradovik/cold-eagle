use crate::app::buttons::ButtonsState;
use crate::app::scroll::ScrollState;
use crate::interface::{buttons, popups};
use crate::prelude::*;
use crate::{
    app::{App, Flow},
    interface::{
        components,
        lines::{self, Status},
        patterns,
    },
};

pub struct HomeState {
    pub buttons: ButtonsState,
    pub scroll: ScrollState,
}
impl HomeState {
    pub fn new() -> Self {
        Self {
            buttons: ButtonsState {
                list: vec!["Generate", "Import", "Settings"],
                focus: 0,
            },
            scroll: ScrollState {
                offset: 0,
                max_offset: 0,
            },
        }
    }
}

pub fn render(frame: &mut Frame, app: &mut App) {
    let layout = patterns::layout(frame);

    let [content_area, buttons_area] = Layout::default()
        .constraints([Constraint::Fill(1), Constraint::Length(3)])
        .areas(layout.content);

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
        patterns::titled_block("Content"),
        content_area,
        frame,
    );

    buttons::render(&app.home.buttons, true, buttons_area, frame);

    components::render_instructions(
        &[["←/→", "Navigate"], ["Enter", "Select"], ["q", "Quit"]],
        layout.instructions,
        frame,
    );
}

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

        KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => app.home.buttons.next(),
        KeyCode::Left | KeyCode::Char('h') => app.home.buttons.previous(),
        KeyCode::Enter => match app.home.buttons.focus {
            0 => app.current_flow = Flow::Generate,
            1 => app.current_flow = Flow::Import,
            _ => {}
        },

        KeyCode::Char('q') => app.popup = popups::quit(),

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
