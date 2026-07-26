use crate::{interface::style, prelude::*};
use std::borrow::Cow;

pub enum Status {
    Info(Color),
    Success,
    Error,
    Custom(&'static str, Color),
}

impl Status {
    fn glyph_and_style(&self) -> (&'static str, Color) {
        match self {
            Status::Info(color) => ("i", *color),
            Status::Success => ("✓", Color::Green),
            Status::Error => ("✗", Color::Red),
            Status::Custom(glyph, color) => (*glyph, *color),
        }
    }
}

pub fn status<'a>(kind: Status, text: impl Into<Cow<'a, str>>, highlight: bool) -> Line<'a> {
    let (glyph, color) = kind.glyph_and_style();
    let text_style = if highlight {
        Style::new().bold()
    } else {
        Style::new()
    };

    Line::from(vec![
        Span::styled(format!("{} |", glyph), Style::new().fg(color).bold()),
        Span::raw(" "),
        Span::styled(text, text_style),
    ])
}

pub enum Branch {
    Middle,
    Last,
}
pub fn branch<'a>(
    position: Branch,
    text: impl Into<Cow<'a, str>>,
    color: Color,
    highlight: bool,
) -> Line<'a> {
    let glyph = match position {
        Branch::Middle => "  ├─",
        Branch::Last => "  └─",
    };
    let text_style = if highlight {
        Style::new().bold().fg(color)
    } else {
        Style::new().fg(color)
    };

    Line::from(vec![
        Span::styled(glyph, Style::new().fg(Color::DarkGray).bold()),
        Span::raw(" "),
        Span::styled(text, text_style),
    ])
}

pub fn selection<'a>(text: impl Into<Cow<'a, str>>, selected: bool) -> Line<'a> {
    let mut line = status(Status::Custom(">", style::default_color()), text, selected);

    if selected {
        line = line.reversed();
    }

    line
}
