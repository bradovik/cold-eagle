use crate::prelude::*;

pub fn truncate_line(line: &Line<'_>, max_width: u16) -> Line<'static> {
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

pub fn centered_rect(percent_x: u16, height: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(height),
            Constraint::Fill(1),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
