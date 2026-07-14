use crate::{interface::style, prelude::*};
use ratatui::symbols;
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
    let glyph = if is_last {
        format!(" └{} ", symbols::DOT)
    } else {
        format!(" ├{} ", symbols::DOT)
    };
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

pub fn selection<'a>(text: impl Into<Cow<'a, str>>, selected: bool) -> Line<'a> {
    let style = Style::new().bold();
    let line = if selected {
        Line::from(vec![
            Span::raw("[").dark_gray(),
            Span::raw(symbols::DOT).bold(),
            Span::raw("] ").dark_gray(),
            Span::styled(text, style.fg(style::default_color())),
            Span::raw(" ☚ ").dark_gray(),
            Span::styled("Selected", style),
        ])
    } else {
        Line::from(vec![
            Span::raw("[ ] ").dark_gray(),
            Span::styled(text, style),
        ])
    };

    line
}
