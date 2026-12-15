use crate::prelude::*;
use ratatui::{
    layout::Layout, symbols, widgets::{Scrollbar, ScrollbarOrientation, Tabs},
};

pub fn default_color() -> Color {
    Color::Indexed(208)
}
pub fn list_color() -> Color {
    Color::default()
}
pub fn instructions_color() -> Color {
    Color::default()
}

pub fn border_color(focused: bool) -> Color {
    if focused {
        default_color()
    } else {
        Color::DarkGray
    }
}

pub fn bordered_block(padding: Padding, borders: Borders, color: Color) -> Block<'static> {
    Block::new()
        .borders(borders)
        .padding(padding)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(color))
}

pub fn titled_block<'a>(title_line: Line<'a>, block_color: Color) -> Block<'a> {
    let mut line = Vec::default();
    line.push(Span::raw(" "));
    line.extend(title_line.spans);
    line.push(Span::raw(" "));

    bordered_block(Padding::horizontal(1), Borders::ALL, block_color)
        .title("----")
        .title(line)
}

pub fn focused_block(focused: bool, color: Color) -> Block<'static> {
    bordered_block(Padding::horizontal(1), Borders::ALL, color).border_style(border_color(focused))
}

pub fn focused_titled_block(title: Line<'static>, focused: bool, color: Color) -> Block<'static> {
    titled_block(title, color).border_style(border_color(focused))
}

pub fn list(list: Vec<ListItem<'static>>) -> List<'static> {
    List::new(list)
        .highlight_style(Style::default().reversed().bold())
        .scroll_padding(1)
}

pub fn tabs(titles: Vec<Line<'static>>) -> Tabs<'static> {
    Tabs::new(titles)
        .highlight_style(Style::default().fg(default_color()).bold())
        .divider(Span::styled(symbols::DOT, Style::default().fg(border_color(false))))
}

pub fn scrollbar() -> Scrollbar<'static> {
    Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .thumb_symbol("▐")
        .track_symbol(None)
        .begin_symbol(None)
        .end_symbol(None)
}

pub struct AppLayout {
    pub content: Rect,
    pub instructions: Rect,
}
pub fn layout(frame: &mut Frame) -> AppLayout {
    let [content_area, instructions_area] = Layout::default()
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .areas(
            Block::new()
                .padding(Padding::uniform(1))
                .inner(frame.area()),
        );

    AppLayout {
        content: content_area,
        instructions: instructions_area,
    }
}
