use crate::{interface::style, prelude::*};

pub struct Button {
    pub icon: Option<&'static str>,
    pub text: &'static str,
    pub color: Color,
}

pub struct ButtonsState {
    pub list: Vec<Button>,
    pub focus: usize,
}
impl ButtonsState {
    pub fn next(&mut self) {
        self.focus = (self.focus + 1) % self.list.len();
    }
    pub fn previous(&mut self) {
        if self.focus == 0 {
            self.focus = self.list.len() - 1;
        } else {
            self.focus -= 1;
        }
    }
}

pub fn render(buttons: &ButtonsState, area: Rect, frame: &mut Frame) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(buttons.list.iter().map(|_| Constraint::Fill(1)))
        .split(area);

    for (index, button) in buttons.list.iter().enumerate() {
        let selected = index == buttons.focus;

        let text = match button.icon {
            Some(icon) => Line::from(vec![
                Span::raw(icon.to_string()).fg(button.color),
                Span::raw(" ").dark_gray(),
                Span::raw(button.text),
            ]),
            None => Line::from(button.text),
        };

        let text = if selected { text.bold() } else { text };

        let block_color = if selected {
            button.color
        } else {
            Color::DarkGray
        };

        let block = style::bordered_block(Padding::default(), Borders::ALL, block_color);

        frame.render_widget(Paragraph::new(text).centered().block(block), chunks[index]);
    }
}
