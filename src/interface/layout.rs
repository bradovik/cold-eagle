use crate::prelude::*;

pub struct TextLayout {
    pub navigation: Rect,
    pub content: Rect,
    pub instructions: Rect,
}
pub fn text(area: Rect) -> TextLayout {
    let inner_block = Block::default().padding(Padding::uniform(1)).inner(area);

    let [navigation, content, instructions] = Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .areas(inner_block);

    TextLayout {
        navigation,
        content,
        instructions,
    }
}

pub struct ResultLayout {
    pub navigation: Rect,
    pub tabs: Rect,
    pub body: Rect,
    pub instructions: Rect,
}
pub fn result(options: &Vec<Text<'_>>, area: Rect) -> ResultLayout {
    let inner_block = Block::default().padding(Padding::uniform(1)).inner(area);

    let [navigation, tabs, body, instructions] = Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(
                options.iter().map(|l| l.iter().len()).max().unwrap_or(0) as u16 + 2,
            ),
        ])
        .areas(inner_block);

    ResultLayout {
        navigation,
        tabs,
        body,
        instructions,
    }
}
