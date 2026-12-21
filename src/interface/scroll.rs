use crate::{interface::style, prelude::*};
use ratatui::widgets::ScrollbarState;

#[derive(Debug, Default)]
pub struct ScrollState {
    pub offset: u16,
    pub max_offset: u16,
}

impl ScrollState {
    pub fn down(&mut self) {
        self.offset = self.offset.saturating_add(1).min(self.max_offset);
    }
    pub fn up(&mut self) {
        self.offset = self.offset.saturating_sub(1);
    }
}

pub fn render(scroll: &ScrollState, area: Rect, frame: &mut Frame) {
    let mut state = ScrollbarState::default()
        .content_length(scroll.max_offset as usize)
        .position(scroll.offset as usize);

    frame.render_stateful_widget(style::scrollbar(), area, &mut state);
}
