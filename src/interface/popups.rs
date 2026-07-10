use crate::{
    app::{
        AppAction,
        popup::{Popup, PopupKind},
    },
    interface::patterns,
    prelude::*,
};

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

pub fn copied() -> Option<Popup> {
    Some(Popup {
        kind: PopupKind::Success,
        message: String::from("Copied to clipboard!"),
        action: None,
    })
}

pub fn leave_with_warning(action: AppAction) -> Option<Popup> {
    Some(Popup {
        kind: PopupKind::Warning,
        message: String::from("Data loss if you back. Proceed?"),
        action: Some(action),
    })
}

pub fn quit() -> Option<Popup> {
    Some(Popup {
        kind: PopupKind::Info,
        message: String::from("Do you want to leave the program?"),
        action: Some(AppAction::Quit),
    })
}

pub fn render(frame: &mut Frame, popup_ref: &Popup) {
    frame.render_widget(Block::new().add_modifier(Modifier::DIM), frame.area());

    let (title, color) = popup_ref.kind.title_and_color();
    let style = Style::new().fg(color);

    let content = Text::from(vec![
        Line::from(popup_ref.message.as_str()).style(style).bold(),
        instructions_line(popup_ref.action.is_some()),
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
    let block = patterns::titled_block(title).border_style(style);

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
