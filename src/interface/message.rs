use std::borrow::Cow;

use crate::prelude::*;

pub fn info(text: &str, color: Color, highlight: bool) -> Vec<Span<'_>> {
    let style = Style::default().fg(color);
    let content = if highlight {
        Span::from(text).style(style).bold()
    } else {
        Span::from(text)
    };
    vec![
        Span::from("[").dark_gray(),
        Span::from("i").style(style),
        Span::from("] ").dark_gray(),
        content,
    ]
}
pub fn success(text: &str, highlight: bool) -> Vec<Span<'_>> {
    let content = if highlight {
        Span::from(text).bold().green()
    } else {
        Span::from(text)
    };
    vec![
        Span::from("[").dark_gray(),
        Span::from("✓").green(),
        Span::from("] ").dark_gray(),
        content,
    ]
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
