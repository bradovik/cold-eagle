use crate::app::buttons::{Button, ButtonsState};
use crate::app::scroll::ScrollState;
use crate::interface::lines::Branch;
use crate::interface::{buttons, popups};
use crate::{PROJECT_NAME, PROJECT_VERSION, helpers, prelude::*};
use crate::{
    app::{App, Flow},
    interface::{
        components,
        lines::{self, Status},
        style,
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
                list: vec![
                    Button {
                        icon: None,
                        text: "New Seed",
                        color: style::default_color(),
                    },
                    Button {
                        icon: None,
                        text: "Import Seed",
                        color: style::default_color(),
                    },
                    Button {
                        icon: Some("/"),
                        text: "Options",
                        color: style::default_color(),
                    },
                ],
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
    let layout = style::layout(frame);

    let [content_area, buttons_area] = Layout::default()
        .constraints([Constraint::Fill(1), Constraint::Length(3)])
        .areas(layout.content);

    let logo_fg = Color::Yellow;
    let content = Text::from(vec![
        Line::raw(r#"    ____     _____"#).fg(logo_fg).bold(),
        Line::raw(r#"   /  \  _.-'_.-' "#).fg(logo_fg).bold(),
        Line::raw(r#"   \  _\/   _/    "#).fg(logo_fg).bold(),
        Line::raw(r#" ___)/   __<      "#).fg(logo_fg).bold(),
        Line::from(vec![
            Span::raw(r#"<'-;:\_  _\   "#).fg(logo_fg).bold(),
            Span::raw("Welcome to:"),
        ]),
        Line::from(vec![
            Span::raw(r#"    '; \_\    "#).fg(logo_fg).bold(),
            Span::raw(format!(
                " {} v{} ",
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION")
            ))
            .reversed(),
        ])
        .bold(),
        Line::raw(r#"      >/-,\       "#).fg(logo_fg).bold(),
        Line::raw(r#"    ""`  |_\      "#).fg(logo_fg).bold(),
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
        lines::status(
            Status::Info(Color::default()),
            "You can use this tool without having to be online",
            false,
        ),
        lines::status(Status::Success, "You only need a terminal :)", false),
        Line::raw(""),
        lines::status(Status::Info(Color::Yellow), "Official Repository", true),
        lines::branch(
            Branch::Last,
            "github.com/victorhonos/naked-eagle",
            Color::default(),
            false,
        ),
        Line::from(""),
        lines::status(Status::Info(Color::Green), "Libraries", true),
        lines::branch(
            Branch::Middle,
            "bitcoin → https://github.com/rust-bitcoin/rust-bitcoin",
            Color::LightGreen,
            false,
        ),
        lines::branch(
            Branch::Last,
            "bip39 → https://github.com/rust-bitcoin/rust-bip39",
            Color::LightGreen,
            false,
        ),
    ]);

    components::render_scrollable_text(
        &content,
        &mut app.home.scroll,
        style::titled_block(
            Line::from(vec![
                Span::from(format!(" {}", PROJECT_NAME)),
                Span::from(format!(" {} ", PROJECT_VERSION)).fg(Color::DarkGray),
            ]),
            style::default_color(),
        ),
        content_area,
        frame,
    );

    buttons::render(&app.home.buttons, buttons_area, frame);

    components::render_instructions(
        &[["←/→", "Navigate"], ["Enter", "Select"], ["q", "Quit"]],
        layout.instructions,
        frame,
    );
}

pub fn key(key: KeyEvent, app: &mut App) {
    let key_code = helpers::normalize(key.code);

    match key_code {
        KeyCode::Down | KeyCode::Char('j') => app.home.scroll.down(),
        KeyCode::Up | KeyCode::Char('k') => app.home.scroll.up(),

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
        MouseEventKind::ScrollDown => app.home.scroll.down(),
        MouseEventKind::ScrollUp => app.home.scroll.up(),
        _ => {}
    }
}
