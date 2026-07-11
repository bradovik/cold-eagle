use crate::{app::buttons::ButtonsState, interface::style, prelude::*};

pub fn render(buttons: &ButtonsState, focused: bool, area: Rect, frame: &mut Frame) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(buttons.list.iter().map(|_| Constraint::Fill(1)))
        .split(area);
    for (idx, text) in buttons.list.iter().enumerate() {
        let color = if focused { style::fg() } else { Color::White };
        let mut block = style::block();
        if idx == buttons.focus {
            block = block.border_style(color).fg(color).bold();
        };
        frame.render_widget(
            Paragraph::new(Text::from(*text)).centered().block(block),
            chunks[idx],
        );
    }
}
