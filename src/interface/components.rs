use crate::{
    interface::{
        scroll::{self, ScrollState},
        style,
    },
    prelude::*,
};
use ratatui::{layout::Margin, symbols, widgets::Wrap};
use ratatui_textarea::TextArea;
use tui_qrcode::{QrCodeWidget, QuietZone, Scaling};

pub struct Instruction {
    pub key: &'static str,
    pub description: &'static str,
}
pub fn instructions(instructions: &[[&str; 2]], layout: Rect, frame: &mut Frame) {
    let area = Block::new().padding(Padding::horizontal(2)).inner(layout);

    let mut spans = Vec::new();

    for (index, [key, description]) in instructions.iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw(format!(" {} ", symbols::DOT)).style(style::SECONDARY));
        }
        spans.push(Span::raw(*key).bold().style(style::FOREGROUND));
        spans.push(Span::raw(" "));
        spans.push(Span::raw(*description).style(style::SECONDARY));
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

    let paragraph = Paragraph::new(text.to_owned()).wrap(Wrap { trim: false });
    let total_lines = paragraph.line_count(inner_area.width);

    scroll.max_offset = total_lines
        .saturating_sub(inner_area.height as usize)
        .min(u16::MAX as usize) as u16;
    scroll.offset = scroll.offset.min(scroll.max_offset);

    frame.render_widget(paragraph.scroll((scroll.offset, 0)), inner_area);
    scroll::render(scroll, area.inner(Margin::new(0, 1)), frame);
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

pub fn backdrop(frame: &mut Frame) {
    frame.render_widget(Block::new().add_modifier(Modifier::DIM), frame.area());
}

pub fn render_qr_code<T: AsRef<str>>(title: Line<'static>, content: &T, frame: &mut Frame) {
    let area = frame.area();

    backdrop(frame);

    let block = style::titled_block(title, style::ACCENT).padding(Padding::new(1, 1, 1, 0));

    if content.as_ref().is_empty() {
        return;
    }

    let qr_code = qrcode::QrCode::new(content.as_ref()).unwrap();
    let widget = QrCodeWidget::new(qr_code)
        .quiet_zone(QuietZone::Enabled)
        .scaling(Scaling::Exact(1, 1));

    let size = widget.size(area);

    let inner = block.inner(area);
    let width = size.width + (area.width - inner.width);
    let height = size.height + (area.height - inner.height);

    let qr_area = area.centered(Constraint::Length(width), Constraint::Length(height));
    let inner = block.inner(qr_area);

    if width > area.width || height > area.height {
        let mut text = Text::default();
        text.push_line("Terminal too small".dark_gray().italic());

        frame.render_widget(Clear, qr_area);
        frame.render_widget(block, qr_area);
        frame.render_widget(Paragraph::new(text).alignment(Alignment::Center), inner);

        return;
    }

    frame.render_widget(Clear, qr_area);
    frame.render_widget(block, qr_area);

    frame.render_widget(widget, inner);
}
