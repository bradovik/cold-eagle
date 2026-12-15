use crate::app::{PROJECT_NAME, PROJECT_VERSION};
use crate::interface::{
    buttons,
    buttons::{Button, ButtonsState},
    components, popups,
    scroll::ScrollState,
    style,
};
use crate::{helpers, prelude::*};

fn ascii_art<'a>() -> impl Iterator<Item = Line<'a>> {
    const ASCII_ART: &[&str] = &[
        r#"    ____     _____"#,
        r#"   /  \  _.-'_.-' "#,
        r#"   \  _\/   _/    "#,
        r#" ___)/   __<      "#,
        r#"<'-;:\_  _\       "#,
        r#"    '; \_\        "#,
        r#"      >/-,\       "#,
        r#"    ""`  |_\      "#,
    ];
    ASCII_ART
        .iter()
        .map(|line| Line::raw(*line).fg(style::default_color()).bold())
}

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
            Span::from(format!("{}", PROJECT_NAME)),
            Span::from(format!(" {}", PROJECT_VERSION)).fg(Color::DarkGray),
        ]),
        style::default_color(),
    );

    let mut text = Vec::default();
    text.push(Line::from(vec![
        Span::raw("Welcome to "),
        Span::raw(format!(" {} ", PROJECT_NAME)).reversed().bold(),
    ]));
    text.extend(ascii_art());
    text.push(Line::raw(""));
    text.push(Line::from(vec![Span::raw(
        "Inspired by Ian Coleman (BIP-39)",
    )]));

    text.push(Line::raw(""));

    text.push(Line::from(vec![
        Span::raw("✓").fg(Color::Green).bold(),
        Span::raw(" Multiple languages and derivation path's"),
    ]));
    text.push(Line::from(vec![
        Span::raw("✓").fg(Color::Green).bold(),
        Span::raw(" You only need a terminal :)"),
    ]));

    text.push(Line::raw(""));
    text.push(Line::raw("-"));
    text.push(Line::raw(""));

    text.push(Line::from(vec![
        Span::raw("[i]").yellow().bold(),
        Span::raw(" Official Repository").bold(),
    ]));
    text.push(Line::from("github.com/bradovik/naked-eagle"));
    text.push(Line::raw(""));
    text.push(Line::from(vec![
        Span::raw("[i]").bold(),
        Span::raw(" Libraries").bold(),
    ]));
    text.push(Line::from("github.com/rust-bitcoin/rust-bitcoin"));
    text.push(Line::from("github.com/rust-bitcoin/rust-bip39"));
    text.push(Line::raw(""));
    text.push(Line::from(vec![
        Span::raw("[$]").green().bold(),
        Span::raw(" Fund development").bold(),
    ]));
    text.push(Line::from("bc1q2psc646vxuahqz5cnpvfcur6sf3tqp7n2rj3kp"));

    components::scrollable_text(
        &Text::from(text),
        &mut app.home.scroll,
        block,
        content_area,
        frame,
    );

    buttons::render(&app.home.buttons, buttons_area, frame);

    components::instructions(
        &[["L/H", "Navigate"], ["Enter", "Select"], ["Q", "Quit"]],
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
            0 => app.screen = AppScreen::Generate,
            1 => app.screen = AppScreen::Import,
            _ => {}
        },

        KeyCode::Char('q') => app.popup = popups::quit(),
        _ => {}
    }
}

pub fn mouse(mouse: MouseEvent, app: &mut App) {
    match mouse.kind {
        MouseEventKind::ScrollDown => app.home.scroll.down(),
        MouseEventKind::ScrollUp => app.home.scroll.up(),

        _ => {}
    }
}
