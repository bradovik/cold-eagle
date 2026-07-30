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
                        icon: Some("✻"),
                        text: "New Seed",
                        color: style::default_color(),
                    },
                    Button {
                        icon: Some(">"),
                        text: "Import Seed",
                        color: style::default_color(),
                    },
                    Button {
                        icon: Some("/"),
                        text: "Settings",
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

    let block = style::titled_block(
        Line::from(vec![
            Span::from(format!(" {}", PROJECT_NAME)),
            Span::from(format!(" {} ", PROJECT_VERSION)).fg(Color::DarkGray),
        ]),
        style::default_color(),
    );
    let inner_block = block.inner(content_area);
    frame.render_widget(&block, content_area);

    let [left_area, right_area] = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Fill(1), Constraint::Percentage(50)])
        .areas(inner_block);

    components::scrollable_text(
        &Text::from(vec![
            Line::from(vec![
                Span::raw("Welcome to "),
                Span::raw(format!(" {} ", PROJECT_NAME)).reversed().bold(),
            ]),
            Line::raw(r#"    ____     _____"#)
                .fg(style::default_color())
                .bold(),
            Line::raw(r#"   /  \  _.-'_.-' "#)
                .fg(style::default_color())
                .bold(),
            Line::raw(r#"   \  _\/   _/    "#)
                .fg(style::default_color())
                .bold(),
            Line::raw(r#" ___)/   __<      "#)
                .fg(style::default_color())
                .bold(),
            Line::raw(r#"<'-;:\_  _\       "#)
                .fg(style::default_color())
                .bold(),
            Line::raw(r#"    '; \_\        "#)
                .fg(style::default_color())
                .bold(),
            Line::raw(r#"      >/-,\       "#)
                .fg(style::default_color())
                .bold(),
            Line::raw(r#"    ""`  |_\      "#)
                .fg(style::default_color())
                .bold(),
            Line::raw(""),
            lines::status(
                Status::Info(Color::default()),
                "Inspired by Ian Coleman (BIP-39)",
                false,
            ),
            lines::status(
                Status::Info(Color::default()),
                "Multiple languages and derivation path's",
                false,
            ),
            lines::status(Status::Info(Color::default()), "You can use offline", false),
            lines::status(Status::Success, "You only need a terminal :)", true),
        ])
        .centered(),
        &mut app.home.scroll,
        Block::new(),
        left_area,
        frame,
    );

    frame.render_widget(
        Paragraph::new(Text::from(vec![
            lines::status(
                Status::Custom("⛓", Color::Yellow),
                "Official Repository",
                true,
            ),
            lines::branch(
                Branch::Last,
                "github.com/victorhonos/naked-eagle",
                Color::default(),
                false,
            ),
            Line::from(""),
            lines::status(Status::Info(Color::default()), "Libraries", true),
            lines::branch(
                Branch::Middle,
                "github.com/rust-bitcoin/rust-bitcoin",
                Color::default(),
                false,
            ),
            lines::branch(
                Branch::Last,
                "github.com/rust-bitcoin/rust-bip39",
                Color::default(),
                false,
            ),
            Line::from(""),
            lines::status(Status::Custom("$", Color::Green), "Fund development", true),
            lines::branch(
                Branch::Last,
                "bc1q2psc646vxuahqz5cnpvfcur6sf3tqp7n2rj3kp",
                Color::default(),
                false,
            ),
        ]))
        .block(style::bordered_block(
            Padding::horizontal(1),
            Borders::LEFT,
            style::default_color(),
        )),
        right_area,
    );

    buttons::render(&app.home.buttons, buttons_area, frame);

    components::instructions(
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
