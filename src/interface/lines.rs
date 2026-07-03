use ratatui::symbols;

use crate::prelude::*;
use std::borrow::Cow;

pub enum Status {
    Info(Color),
    Bullet(Color),
    Success,
    Error,
}
impl Status {
    pub fn glyph_with_color(&self) -> (&'static str, Color) {
        match self {
            Status::Info(color) => ("i", *color),
            Status::Bullet(color) => (symbols::DOT, *color),
            Status::Success => ("✓", Color::Green),
            Status::Error => ("✗", Color::Red),
        }
    }
}

pub fn status<'a>(status: Status, text: impl Into<Cow<'a, str>>, highlight: bool) -> Line<'a> {
    let (glyph, color) = status.glyph_with_color();
    let base_style = if highlight || matches!(status, Status::Bullet(_)) {
        Style::new().bold()
    } else {
        Style::new()
    };
    let text_style = if highlight {
        base_style.fg(color)
    } else {
        base_style
    };

    Line::from(vec![
        Span::raw("[").dark_gray(),
        Span::raw(glyph).fg(color).bold(),
        Span::raw("] ").dark_gray(),
        Span::styled(text, text_style),
    ])
}

pub fn branch<'a>(text: impl Into<Cow<'a, str>>, is_last: bool, highlight: bool) -> Line<'a> {
    let glyph = if is_last { " └─ " } else { " ├─ " };
    let text_style = if highlight {
        Style::new().bold()
    } else {
        Style::new()
    };

    return Line::from(vec![
        Span::raw(glyph).dark_gray().bold(),
        Span::styled(text, text_style),
    ]);
}

pub fn selection<'a>(color: Color, text: impl Into<Cow<'a, str>>, selected: bool) -> Line<'a> {
    let style = Style::new().bold();
    let line = if selected {
        Line::from(vec![
            Span::raw("[").dark_gray(),
            Span::raw(symbols::DOT).bold(),
            Span::raw("] ").dark_gray(),
            Span::styled(text, style.fg(color)),
            Span::raw(" ☚ ").dark_gray(),
            Span::styled("Selected", style),
        ])
    } else {
        Line::from(vec![
            Span::raw("[ ] ").dark_gray(),
            Span::styled(text, style.fg(color)),
        ])
    };

    line
}

pub fn truncate(line: &Line<'_>, max_width: u16) -> Line<'static> {
    const ELLIPSIS: &str = "…";

    let ellipsis_width = ELLIPSIS.chars().count() as u16;

    if max_width <= ellipsis_width {
        return Line::from(ELLIPSIS);
    }

    let available_width = max_width - ellipsis_width;

    let mut used_width = 0u16;
    let mut spans = Vec::new();
    let mut truncated = false;

    for span in &line.spans {
        let text = span.content.as_ref();
        let text_width = text.chars().count() as u16;

        if used_width + text_width <= available_width {
            spans.push(Span::styled(span.content.to_string(), span.style));
            used_width += text_width;
        } else {
            truncated = true;

            let remaining = (available_width - used_width) as usize;

            if remaining > 0 {
                let truncated_text: String = text.chars().take(remaining).collect();

                spans.push(Span::styled(truncated_text, span.style));
            }

            break;
        }
    }

    if truncated {
        spans.push(Span::from(ELLIPSIS));
    }

    Line {
        spans,
        style: line.style,
        alignment: line.alignment,
    }
}
