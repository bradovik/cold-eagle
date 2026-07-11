use crate::prelude::*;
use ratatui::layout::Layout;

pub fn fg() -> Color {
    Color::Green
}

fn border_color(focused: bool) -> Color {
    if focused { fg() } else { Color::DarkGray }
}

pub fn block() -> Block<'static> {
    Block::bordered()
        .padding(Padding::horizontal(1))
        .border_type(BorderType::Rounded)
        .title_style(Style::reset())
}

pub fn styled_block(color: Color) -> Block<'static> {
    block().border_style(Style::default().fg(color))
}

pub fn titled_block<T: AsRef<str>>(title: T) -> Block<'static> {
    block()
        .title_top(format!(" {} ", title.as_ref()))
        .title_alignment(Alignment::Center)
}

pub fn styled_titled_block<T: AsRef<str>>(title: T, color: Color) -> Block<'static> {
    titled_block(title).border_style(Style::default().fg(color))
}

pub fn focused_block(focused: bool) -> Block<'static> {
    block().border_style(border_color(focused))
}

pub fn focused_titled_block<T: AsRef<str>>(title: T, focused: bool) -> Block<'static> {
    titled_block(title).border_style(border_color(focused))
}

pub fn list(list: Vec<ListItem<'static>>) -> List<'static> {
    List::new(list)
        .highlight_style(Style::default().reversed().bold())
        .highlight_symbol("> ")
}

pub fn scrollbar() -> Scrollbar<'static> {
    Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .thumb_symbol("█")
        .track_symbol(Some("░"))
        .thumb_style(Style::default().fg(fg()))
        .track_style(Style::default().fg(Color::DarkGray))
        .begin_symbol(Some("▴"))
        .end_symbol(Some("▾"))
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
