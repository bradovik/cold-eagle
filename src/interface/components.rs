use crate::{
    app::scroll::ScrollState,
    interface::{lines, patterns},
    prelude::*,
};
use ratatui_textarea::TextArea;

pub fn render_text(
    text: &Text<'_>,
    alignment: Alignment,
    block: Block,
    area: Rect,
    frame: &mut Frame,
) {
    let inner = block.inner(area);
    let formated_content: Vec<Line<'_>> = text
        .iter()
        .map(|raw_text: &Line<'_>| lines::truncate(&raw_text, inner.width))
        .collect();

    frame.render_widget(
        Paragraph::new(&*formated_content)
            .alignment(alignment)
            .block(block.clone()),
        area,
    );
}

pub struct Instruction {
    pub key: &'static str,
    pub description: &'static str,
}
pub fn render_instructions(instructions: &[[&str; 2]], area: Rect, frame: &mut Frame) {
    let mut spans = Vec::new();
    for (index, i) in instructions.iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw(" | ").dark_gray());
        }
        spans.push(Span::raw(i[0]).bold().fg(patterns::accent_color()));
        spans.push(Span::raw(" "));
        spans.push(Span::raw(i[1]));
    }

    frame.render_widget(
        Paragraph::new(
            format!(
                " {} v{} ",
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION")
            )
            .bold(),
        )
        .right_aligned(),
        area,
    );
    frame.render_widget(
        Paragraph::new(Line::from(spans).style(Style::reset())).left_aligned(),
        area,
    );
}

pub fn render_scrollable_text(
    text: &Text,
    scroll: &mut ScrollState,
    block: Block,
    area: Rect,
    frame: &mut Frame,
) {
    let inner = block.inner(area);
    let formated_content: Vec<Line<'_>> = text
        .iter()
        .map(|raw_text: &Line<'_>| lines::truncate(&raw_text, inner.width))
        .collect();

    let max_scroll = formated_content.len().saturating_sub(inner.height as usize);
    scroll.max_offset = max_scroll as u16;

    frame.render_widget(
        Paragraph::new(&*formated_content)
            .scroll((scroll.offset, 0))
            .block(block.clone()),
        area,
    );

    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .thumb_symbol("█")
        .track_symbol(Some("░"))
        .thumb_style(Style::default().fg(patterns::accent_color()))
        .track_style(Style::default().fg(Color::DarkGray))
        .begin_symbol(Some("▴"))
        .end_symbol(Some("▾"));

    let mut scrollbar_state = ScrollbarState::default()
        .content_length(formated_content.len().saturating_sub(inner.height as usize))
        .position(scroll.offset as usize);

    frame.render_stateful_widget(scrollbar, area, &mut scrollbar_state);
}

pub fn render_input<'a>(
    placeholder: &'a str,
    text_area: &mut TextArea<'a>,
    focused: bool,
    block: Block<'a>,
    area: Rect,
    frame: &mut Frame,
) {
    let block = if focused {
        text_area.set_cursor_style(
            Style::default()
                .bg(patterns::accent_color())
                .add_modifier(Modifier::RAPID_BLINK),
        );
        block.border_style(patterns::accent_color())
    } else {
        text_area.set_cursor_style(Style::default());
        block
    };
    text_area.set_placeholder_text(placeholder);

    text_area.set_cursor_line_style(Style::default());
    text_area.set_selection_style(Style::default().on_dark_gray());
    text_area.set_wrap_mode(ratatui_textarea::WrapMode::Word);
    text_area.set_block(block);

    frame.render_widget(&*text_area, area);
}

pub fn render_qr_code<T: AsRef<str>>(title: &str, content: &T, area: Rect, frame: &mut Frame) {
    let block = patterns::titled_block(title)
        .padding(Padding::new(1, 1, 1, 0))
        .border_style(patterns::accent_color());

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
