use crate::prelude::*;

pub struct AppLayout {
    pub content: Rect,
    pub instructions: Rect,
}
pub fn layout(frame: &Frame) -> AppLayout {
    let [content_area, instructions_area] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(
            Block::new()
                .padding(Padding::uniform(1))
                .inner(frame.area()),
        );

    AppLayout {
        content: content_area,
        instructions: instructions_area,
    }
}
