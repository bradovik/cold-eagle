use crate::{interface::style, prelude::*};

pub enum PopupKind {
    Info,
    Success,
    Warning,
    Error,
}

impl PopupKind {
    pub fn title_and_color(&self) -> (&str, Color) {
        match self {
            Self::Info => ("Information", Color::White),
            Self::Success => ("Success", Color::Green),
            Self::Warning => ("Warning", Color::Yellow),
            Self::Error => ("Error", Color::Red),
        }
    }
}

pub struct Popup {
    pub kind: PopupKind,
    pub message: String,
    pub on_confirm: Option<Box<dyn FnOnce(&mut App)>>,
}
impl Popup {
    pub fn default(kind: PopupKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            on_confirm: None,
        }
    }

    pub fn confirm(
        kind: PopupKind,
        message: impl Into<String>,
        on_confirm: impl FnOnce(&mut App) + 'static,
    ) -> Self {
        Self {
            kind,
            message: message.into(),
            on_confirm: Some(Box::new(on_confirm)),
        }
    }
}

pub fn instructions_line(has_action: bool) -> Line<'static> {
    let mut spans = vec![
        Span::from("Press"),
        Span::from(" any key ").bold(),
        Span::from("to close"),
    ];

    if has_action {
        spans.extend([
            Span::from(" and"),
            Span::from(" Enter ").bold(),
            Span::from("to confirm"),
        ]);
    }

    Line::from(spans).italic()
}

pub fn quit() -> Option<Popup> {
    Some(Popup::confirm(
        PopupKind::Info,
        "Do you want to leave the program?",
        |app| app.quit = true,
    ))
}

pub fn render(frame: &mut Frame, popup_ref: &Popup) {
    frame.render_widget(Block::new().add_modifier(Modifier::DIM), frame.area());

    let (title, color) = popup_ref.kind.title_and_color();

    let content = Text::from(vec![
        Line::from(popup_ref.message.as_str()).fg(color).bold(),
        instructions_line(popup_ref.on_confirm.is_some()),
    ]);

    let width = content
        .lines
        .iter()
        .map(|line| line.to_string().chars().count())
        .max()
        .unwrap_or(0) as u16
        + 4;
    let height = content.height() as u16 + 2;

    let area = centered_rect(width, height, frame.area());
    let block = style::titled_block(Line::from(format!(" {} ", title)), color);

    frame.render_widget(Clear, area);
    frame.render_widget(Paragraph::new(content).block(block), area);
}

pub fn centered_rect(width: u16, height: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(height),
            Constraint::Fill(1),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(width),
            Constraint::Fill(1),
        ])
        .split(popup_layout[1])[1]
}
