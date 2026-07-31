use crate::{app::scroll::ScrollState, interface::style, prelude::*};
use ratatui::{symbols, widgets::ScrollbarState};
use ratatui_textarea::TextArea;

pub struct Instruction {
    pub key: &'static str,
    pub description: &'static str,
}
pub fn instructions(instructions: &[[&str; 2]], layout: Rect, frame: &mut Frame) {
    let area = Block::new().padding(Padding::horizontal(2)).inner(layout);
    let mut spans = Vec::new();
    for (index, i) in instructions.iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw(format!(" {} ", symbols::DOT)).dark_gray());
        }
        spans.push(Span::raw(i[0]).bold().fg(style::instructions_color()));
        spans.push(Span::raw(" "));
        spans.push(Span::raw(i[1]).dark_gray());
    }

    frame.render_widget(Line::from(spans), area);
}

pub fn scrollable_text(
    text: &Text,
    scroll: &mut ScrollState,
    block: Block,
    area: Rect,
    frame: &mut Frame,
) {
    let inner_area = block.inner(area);
    frame.render_widget(block, area);

    let [text_area, scrollbar_area] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(1)])
            .spacing(1)
            .areas(inner_area);

    let max_scroll = text.lines.len().saturating_sub(inner_area.height as usize);
    scroll.max_offset = max_scroll as u16;

    frame.render_widget(
        Paragraph::new(text.to_owned()).scroll((scroll.offset, 0)),
        text_area,
    );

    let mut scrollbar_state = ScrollbarState::default()
        .content_length(max_scroll)
        .position(scroll.offset as usize);

    frame.render_stateful_widget(style::scrollbar(), scrollbar_area, &mut scrollbar_state);
}

pub fn render_input<'a>(
    placeholder: &'a str,
    text_area: &mut TextArea<'a>,
    focused: bool,
    block: Block<'a>,
    area: Rect,
    frame: &mut Frame,
) {
    let cursor_style = if focused {
        Style::default().reversed()
    } else {
        Style::default()
    };

    text_area.set_cursor_style(cursor_style);
    text_area.set_placeholder_text(placeholder);
    text_area.set_cursor_line_style(Style::default());
    text_area.set_selection_style(Style::default().on_dark_gray());
    text_area.set_wrap_mode(ratatui_textarea::WrapMode::Word);
    text_area.set_block(block);

    frame.render_widget(&*text_area, area);
}

pub fn render_qr_code<T: AsRef<str>>(
    title: Line<'static>,
    content: &T,
    area: Rect,
    frame: &mut Frame,
) {
    let block = style::titled_block(title, style::default_color())
        .padding(Padding::new(1, 1, 1, 0))
        .border_style(style::default_color());

    if content.as_ref().is_empty() {
        let block_area = Rect {
            x: area.x + area.width.saturating_sub(24),
            y: area.y,
            width: 24,
            height: 12,
        };

        let inner = block.inner(block_area);
        let top_padding = inner.height.saturating_sub(1) / 2;
        let mut text = Text::default();
        for _ in 0..top_padding {
            text.push_line("");
        }
        text.push_line("No content".dark_gray().italic());

        frame.render_widget(Clear, block_area);
        frame.render_widget(block, block_area);
        frame.render_widget(Paragraph::new(text).alignment(Alignment::Center), inner);

        return;
    }

    let qr_code = qrcode::QrCode::new(content.as_ref()).unwrap();
    let qr_size = qr_code.width() as u16;

    let width = qr_size + 4;
    let height = ((qr_size + 0) / 2) + 4;
    let width = width.min(area.width);
    let height = height.min(area.height);

    let qr_area = Rect {
        x: area.x + area.width.saturating_sub(width),
        y: area.y,
        width,
        height,
    };
    let inner = block.inner(qr_area);

    frame.render_widget(Clear, qr_area);
    frame.render_widget(block, qr_area);

    let widget = tui_qrcode::QrCodeWidget::new(qr_code).quiet_zone(tui_qrcode::QuietZone::Disabled);

    frame.render_widget(widget, inner);
}
