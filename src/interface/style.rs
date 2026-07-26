use crate::prelude::*;
use ratatui::layout::Layout;

pub fn default_color() -> Color {
    Color::Yellow
}
pub fn list_color() -> Color {
    Color::default()
}
pub fn instructions_color() -> Color {
    Color::default()
}

fn border_color(focused: bool) -> Color {
    if focused {
        default_color()
    } else {
        Color::DarkGray
    }
}

pub fn block(color: Color) -> Block<'static> {
    Block::bordered()
        .padding(Padding::horizontal(1))
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(color))
}

pub fn titled_block<'a>(title_line: Line<'a>, block_color: Color) -> Block<'a> {
    block(block_color)
        .title("")
        .title("")
        .title("")
        .title("")
        .title(title_line)
        .title_alignment(Alignment::Left)
}

pub fn focused_block(focused: bool, color: Color) -> Block<'static> {
    block(color).border_style(border_color(focused))
}

pub fn focused_titled_block(title: Line<'static>, focused: bool, color: Color) -> Block<'static> {
    titled_block(title, color).border_style(border_color(focused))
}

pub fn list(list: Vec<ListItem<'static>>) -> List<'static> {
    List::new(list).highlight_style(Style::default().fg(list_color()).reversed().bold())
}

pub fn scrollbar() -> Scrollbar<'static> {
    Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .thumb_symbol("█")
        .track_symbol(Some("░"))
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
