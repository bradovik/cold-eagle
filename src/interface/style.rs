use crate::prelude::*;
use ratatui::{
    symbols,
    widgets::{Scrollbar, ScrollbarOrientation, Tabs},
};

pub const ACCENT: Color = Color::Indexed(208);
pub const FOREGROUND: Color = Color::Reset;
pub const WARNING: Color = Color::Yellow;
pub const ERROR: Color = Color::Red;
pub const SUCCESS: Color = Color::Green;

pub const TITLE: Style = Style::new().add_modifier(Modifier::BOLD);
pub const SELECTED: Style = Style::new().add_modifier(Modifier::REVERSED);
pub const SECONDARY: Style = Style::new().add_modifier(Modifier::DIM);

pub fn titled_block<'a>(title: impl Into<Line<'a>>, color: Color) -> Block<'a> {
    let mut title = title.into();

    title.spans.insert(0, Span::raw(" "));
    title.spans.push(Span::raw(" "));

    bordered_block(Padding::horizontal(1), Borders::ALL, color)
        .title("----")
        .title(title)
}

pub fn bordered_block<'a>(padding: Padding, borders: Borders, color: Color) -> Block<'a> {
    Block::new()
        .borders(borders)
        .padding(padding)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(color))
}

fn focus_color(focused: bool) -> Color {
    if focused { ACCENT } else { FOREGROUND }
}

pub fn focused_block(focused: bool, color: Color) -> Block<'static> {
    bordered_block(Padding::horizontal(1), Borders::ALL, color).border_style(focus_color(focused))
}

pub fn focused_titled_block<'a>(
    title: impl Into<Line<'a>>,
    focused: bool,
    color: Color,
) -> Block<'a> {
    titled_block(title, color).border_style(focus_color(focused))
}

pub fn list<'a>(items: Vec<ListItem<'a>>) -> List<'a> {
    List::new(items)
        .highlight_style(SELECTED.bold())
        .scroll_padding(1)
}

pub fn tabs<'a>(titles: Vec<Line<'a>>) -> Tabs<'a> {
    Tabs::new(titles)
        .highlight_style(Style::default().fg(ACCENT).bold())
        .divider(Span::styled(symbols::DOT, SECONDARY))
}

pub fn scrollbar() -> Scrollbar<'static> {
    Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .thumb_symbol(symbols::block::HALF)
        .thumb_style(Style::default().fg(FOREGROUND))
        .track_symbol(None)
        .begin_symbol(None)
        .end_symbol(None)
}
