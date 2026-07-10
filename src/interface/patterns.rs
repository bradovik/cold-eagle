use crate::prelude::*;
use ratatui::layout::Layout;

pub fn accent_color() -> Color {
    Color::Yellow
}
pub fn bg_style() -> Style {
    Style::default().fg(Color::Black).bg(accent_color())
}

pub fn block() -> Block<'static> {
    Block::bordered()
        .padding(Padding::horizontal(1))
        .border_type(BorderType::Rounded)
        .border_style(Style::default().dark_gray())
        .title_style(Style::reset())
}

pub fn titled_block<T: AsRef<str>>(title: T) -> Block<'static> {
    block()
        .title_top(Line::from(format!(r#" {} "#, title.as_ref())))
        .title_alignment(Alignment::Center)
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

pub fn list(list: Vec<ListItem<'static>>) -> List<'static> {
    List::new(list).highlight_style(bg_style().bold())
}
pub fn list_state() -> ListState {
    ListState::default().with_selected(Some(0))
}
