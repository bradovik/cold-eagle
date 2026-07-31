use crate::{
    app::App,
    interface::{
        buttons,
        buttons::{Button, ButtonsState},
        components,
        line::{self, Branch, Status},
        popups,
        scroll::ScrollState,
        style,
    },
    prelude::*,
    screens::generate::GenerateScreen,
};

#[derive(PartialEq, Clone, Copy)]
pub enum EntropySource {
    Random,
    Binary,
    Dice,
    Hex,
    Card,
}
impl EntropySource {
    pub const ALL: &'static [EntropySource] = &[
        Self::Random,
        Self::Binary,
        Self::Dice,
        Self::Hex,
        Self::Card,
    ];
}

pub struct EntropySourceScreen {
    pub buttons: ButtonsState,
    pub scroll: ScrollState,
}
impl EntropySourceScreen {
    pub fn new() -> Self {
        Self {
            buttons: ButtonsState {
                list: vec![
                    Button {
                        icon: Some("✻"),
                        text: "Random",
                        color: style::default_color(),
                    },
                    Button {
                        icon: Some("⚭"),
                        text: "Binary",
                        color: style::default_color(),
                    },
                    Button {
                        icon: Some("⊡"),
                        text: "Dice",
                        color: style::default_color(),
                    },
                    Button {
                        icon: Some("⛓"),
                        text: "Hex",
                        color: style::default_color(),
                    },
                    Button {
                        icon: Some("♣"),
                        text: "Card",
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

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = style::layout(frame);

    let [content_area, buttons_area] =
        Layout::vertical([Constraint::Fill(0), Constraint::Length(3)]).areas(layout.content);

    let text = &Text::from(vec![
        line::status(Status::Info(style::default_color()), "Random", true),
        line::branch(Branch::Last, "Generate randomly", Color::default(), false),
        Line::raw(""),
        line::status(Status::Info(style::default_color()), "Binary", true),
        line::branch(Branch::Middle, "[0/1]", style::default_color(), false),
        line::branch(Branch::Last, "Ex.: 101010011", Color::default(), false),
        Line::raw(""),
        line::status(Status::Info(style::default_color()), "Dice", true),
        line::branch(Branch::Middle, "[1/6]", style::default_color(), false),
        line::branch(
            Branch::Last,
            "Ex.: ⚅ ⚁ ⚄ ⚂ ⚄ ⚅ ⚂ ⚃",
            Color::default(),
            false,
        ),
        Line::raw(""),
        line::status(Status::Info(style::default_color()), "Hex", true),
        line::branch(Branch::Middle, "[0-9A-F]", style::default_color(), false),
        line::branch(Branch::Last, "Ex.: 4187a8bfd9", Color::default(), false),
        Line::raw(""),
        line::status(Status::Info(style::default_color()), "Card", true),
        line::branch(
            Branch::Middle,
            "[A-K][♠ ♥ ♦ ♣]",
            style::default_color(),
            false,
        ),
        line::branch(Branch::Last, "Ex.: A♠ K♥ 7♦ 3♣", Color::default(), false),
    ]);

    components::scrollable_text(
        text,
        &mut app.generate.entropy_source_screen.scroll,
        style::titled_block(Line::from(" Entropy Source "), style::default_color()),
        content_area,
        frame,
    );

    buttons::render(
        &app.generate.entropy_source_screen.buttons,
        buttons_area,
        frame,
    );

    components::instructions(
        &[
            ["←/→", "Select"],
            ["Enter", "Select"],
            ["Esq", "Back"],
            ["q", "Quit"],
        ],
        layout.instructions,
        frame,
    );
}

pub fn key(key_code: KeyCode, app: &mut App) {
    match key_code {
        KeyCode::Down | KeyCode::Char('j') => app.generate.entropy_source_screen.scroll.down(),
        KeyCode::Up | KeyCode::Char('k') => app.generate.entropy_source_screen.scroll.up(),

        KeyCode::Right | KeyCode::Char('l') => app.generate.entropy_source_screen.buttons.next(),
        KeyCode::Left | KeyCode::Char('h') => app.generate.entropy_source_screen.buttons.previous(),
        KeyCode::Enter => app.generate.screen = GenerateScreen::Words,

        KeyCode::Esc | KeyCode::Char('b') => app.current_flow = Route::Home,
        KeyCode::Char('q') => app.popup = popups::quit(),

        _ => {}
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
    match mouse_kind {
        MouseEventKind::ScrollDown => app.generate.entropy_source_screen.scroll.down(),
        MouseEventKind::ScrollUp => app.generate.entropy_source_screen.scroll.up(),

        _ => {}
    }
}
