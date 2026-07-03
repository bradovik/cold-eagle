use ratatui::symbols;

use crate::prelude::*;

use std::borrow::Cow;

pub enum LineKind {
    Info(Color),
    Parent(Color),
    Child(bool),
    Success,
    Error,
}

pub fn line<'a>(kind: LineKind, text: impl Into<Cow<'a, str>>, highlight: bool) -> Line<'a> {
    let spans = match kind {
        LineKind::Child(last) => {
            let style = if highlight {
                Style::new().bold()
            } else {
                Style::new()
            };

            vec![
                Span::raw(if last { " └─ " } else { " ├─ " }).dark_gray(),
                Span::styled(text, style),
            ]
        }

        other => {
            let (symbol, style) = match other {
                LineKind::Info(color) => ("i", Style::new().fg(color)),
                LineKind::Parent(color) => (symbols::DOT, Style::new().fg(color)),
                LineKind::Success => ("✓", Style::new().green()),
                LineKind::Error => ("✗", Style::new().red()),
                LineKind::Child(..) => unreachable!(),
            };

            let content = if highlight {
                Span::styled(text, style)
            } else {
                Span::from(text)
            };

            vec![
                Span::raw("[").dark_gray(),
                Span::styled(symbol, style),
                Span::raw("] ").dark_gray(),
                content.bold(),
            ]
        }
    };

    Line::from(spans)
}

pub fn error(text: &str, highlight: bool) -> Vec<Span<'_>> {
    let content = if highlight {
        Span::from(text).bold().red()
    } else {
        Span::from(text)
    };
    vec![
        Span::from("[").dark_gray(),
        Span::from("x").red(),
        Span::from("] ").dark_gray(),
        content,
    ]
}
pub fn parent(text: &str, color: Color, highlight: bool) -> Vec<Span<'_>> {
    let style = Style::default().fg(color);
    let content = if highlight {
        Span::from(text).style(style)
    } else {
        Span::from(text)
    }
    .bold();
    vec![
        Span::from("[").dark_gray(),
        Span::from(ratatui::symbols::DOT).style(style),
        Span::from("] ").dark_gray(),
        content,
    ]
}
pub fn child<'a>(text: impl Into<Cow<'a, str>>, highlight: bool, last: bool) -> Vec<Span<'a>> {
    let content = if highlight {
        Span::from(text).bold()
    } else {
        Span::from(text)
    };
    let icon = if last { "└-" } else { "├-" };
    vec![Span::from(format!(" {} ", icon)).dark_gray(), content]
}
