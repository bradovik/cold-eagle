use crate::{app::buttons::ButtonsState, interface::style, prelude::*};

pub fn render(buttons: &ButtonsState, focused: bool, area: Rect, frame: &mut Frame) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(buttons.list.iter().map(|_| Constraint::Fill(1)))
        .split(area);

    for (index, button) in buttons.list.iter().enumerate() {
        let selected = index == buttons.focus;

        let text = match button.icon {
            Some(icon) => Line::from(vec![
                Span::raw(icon.to_string()).fg(button.color),
                Span::raw(" | ").dark_gray(),
                Span::raw(button.text),
            ]),
            None => Line::from(button.text),
        };

        let text = if selected {
            text.bold()
        } else if !focused {
            text.fg(Color::DarkGray)
        } else {
            text.style(Style::default())
        };

        let block_color = if selected && focused {
            button.color
        } else {
            Color::DarkGray
        };

        let block = style::block(block_color);

        frame.render_widget(Paragraph::new(text).centered().block(block), chunks[index]);
    }
}
