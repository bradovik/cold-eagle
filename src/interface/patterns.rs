use crate::prelude::*;

pub fn color() -> Style {
    Style::default().yellow()
}
pub fn on_color() -> Style {
    Style::default().black().on_yellow()
}
pub fn block() -> Block<'static> {
    Block::default()
        .title_style(Style::reset())
        .padding(Padding::horizontal(2))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().dark_gray())
}

pub fn titled_block<T: AsRef<str>>(title: T) -> Block<'static> {
    block()
        .title(Line::from(format!(" {} ", title.as_ref())).bold())
        .title_position(TitlePosition::Top)
        .title_alignment(Alignment::Left)
}

pub struct Layout {
    pub navigation: Rect,
    pub content: Rect,
    pub instructions: Rect,
}
pub fn layout(area: Rect) -> Layout {
    let inner_block = Block::default().padding(Padding::uniform(1)).inner(area);

    let [navigation, content, instructions] = ratatui::layout::Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .areas(inner_block);

    Layout {
        navigation,
        content,
        instructions,
    }
}

pub fn list(list: Vec<ListItem<'static>>) -> List<'static> {
    List::new(list).highlight_style(on_color().bold())
}
pub fn list_state() -> ListState {
    ListState::default().with_selected(Some(0))
}

pub fn tabs<S>(tabs: &[S], divider: &str) -> Tabs<'static>
where
    S: AsRef<str>,
{
    let lines: Vec<Line<'static>> = tabs
        .iter()
        .map(|s| Line::from(s.as_ref().to_owned()))
        .collect();
    Tabs::new(lines)
        .highlight_style(color().bold())
        .divider(Span::raw(divider.to_owned()).dark_gray())
}

pub fn content_padding() -> Padding {
    Padding::proportional(1)
}

pub fn message<'a>(icon: &'a str, text: &'a str, color: Color, highlight: bool) -> Line<'a> {
    let style = Style::default().fg(color);
    let mut content = Span::from(text);
    if highlight {
        content = content.style(style).bold();
    };
    Line::from(vec![
        Span::raw("[").dark_gray(),
        Span::raw(icon).style(style),
        Span::raw("] ").dark_gray(),
        content,
    ])
}
