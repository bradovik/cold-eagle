use ratatui::widgets::{Row, Table};

use crate::{
    app::{ADDRESSES_PER_PAGE, App},
    interface::{
        components,
        popups::{Popup, PopupKind},
        style::{self, AppLayout},
    },
    prelude::*,
    wallet,
};

pub fn render(area: Rect, layout: AppLayout, app: &mut App, frame: &mut Frame) {
    if let Some(derivation) =
        wallet::Derivation::ALL.get(app.generate.result_screen.derivation.focus)
    {
        let block = style::focused_titled_block(
            Line::from(vec![
                Span::from(" Addresses").fg(style::default_color()),
                Span::raw(" ["),
                Span::from((app.generate.result_screen.addresses_page.page_index + 1).to_string())
                    .fg(Color::default()),
                Span::raw("] "),
            ]),
            !app.generate.result_screen.addresses_page.focused,
            style::default_color(),
        );
        let inner_block = block.inner(area);
        frame.render_widget(block, area);

        let [address_area, details_area] = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                if app.generate.result_screen.addresses_page.focused {
                    Constraint::Percentage(50)
                } else {
                    Constraint::Min(0)
                },
                if app.generate.result_screen.addresses_page.focused {
                    Constraint::Percentage(50)
                } else {
                    Constraint::Length(0)
                },
            ])
            .areas(inner_block);

        let page = app.generate.result_screen.addresses_page.page_index;

        let wallet = app.generate.wallet.as_ref().unwrap();
        let addresses = wallet.addresses(
            derivation,
            0 + (page * ADDRESSES_PER_PAGE as u32),
            ADDRESSES_PER_PAGE,
        );

        let derivation_width = addresses
            .iter()
            .map(|addr| format!("m/{}", derivation.path(addr.index)).chars().count())
            .max()
            .unwrap_or(0) as u16;
        let address_width = addresses
            .iter()
            .map(|addr| addr.address.to_string().chars().count())
            .max()
            .unwrap_or(0) as u16;

        let rows: Vec<Row<'_>> = addresses
            .iter()
            .map(|addr| {
                let address = addr.address.to_string();
                let parts = &address.split_at(&address.len() - 4);
                Row::new([
                    Line::from(format!("m/{}", derivation.path(addr.index))).fg(Color::Blue),
                    Line::from(vec![
                        Span::from(parts.0.to_string()),
                        Span::from(parts.1.to_string()).bold(),
                    ]),
                    Line::from(addr.public_key.to_string()).fg(Color::Green),
                    Line::from(addr.private_key.to_string()).fg(Color::Yellow),
                ])
            })
            .collect();

        frame.render_stateful_widget(
            Table::new(
                rows,
                [
                    Constraint::Length(derivation_width),
                    Constraint::Length(address_width),
                    Constraint::Fill(1),
                    Constraint::Fill(1),
                ],
            )
            .header(Row::new([
                "Derivation",
                "Address",
                "Public Key",
                "Private Key",
            ]))
            .row_highlight_style(Style::default().fg(style::list_color()).reversed().bold()),
            address_area,
            &mut app.generate.result_screen.addresses_page.table,
        );

        if app.generate.result_screen.addresses_page.focused {
            frame.render_widget(
                style::titled_block(
                    Line::from(" Details ").fg(Color::default()),
                    style::default_color(),
                ),
                details_area,
            );
        }

        components::instructions(
            &[
                ["↑/↓", "Navigate"],
                ["←/→", "Switch"],
                ["Enter", "Details"],
                ["c", "Copy address"],
                ["]/[", "Derivation"],
                ["Tab", "Page"],
                ["Esq", "Back"],
                ["q", "Quit"],
            ],
            layout.instructions,
            frame,
        );
    }
}

pub fn key(key_code: KeyCode, app: &mut App) {
    let page = &mut app.generate.result_screen.addresses_page;

    if page.focused {
        match key_code {
            KeyCode::Down => page.focused_scroll.down(),
            KeyCode::Up => page.focused_scroll.up(),
            KeyCode::Enter => page.focused = !page.focused,
            _ => {}
        }
        return;
    }

    match key_code {
        KeyCode::Down | KeyCode::Char('j') => app
            .generate
            .result_screen
            .addresses_page
            .table
            .select_next(),
        KeyCode::Up | KeyCode::Char('k') => app
            .generate
            .result_screen
            .addresses_page
            .table
            .select_previous(),
        KeyCode::Enter => page.focused = !page.focused,

        KeyCode::Right | KeyCode::Char('l') => {
            app.generate.result_screen.addresses_page.page_index += 1
        }
        KeyCode::Left | KeyCode::Char('h') => {
            app.generate.result_screen.addresses_page.page_index = app
                .generate
                .result_screen
                .addresses_page
                .page_index
                .saturating_sub(1)
        }

        KeyCode::Char('c') => {
            if let Some(derivation) =
                wallet::Derivation::ALL.get(app.generate.result_screen.derivation.focus)
            {
                if let Some(index) = app.generate.result_screen.addresses_page.table.selected() {
                    if let Some(addr) = app
                        .generate
                        .wallet
                        .as_ref()
                        .unwrap()
                        .addresses(derivation, 0, 25)
                        .get(index)
                    {
                        app.clipboard
                            .as_mut()
                            .unwrap()
                            .set_text(&addr.address.to_string())
                            .unwrap();
                        app.popup =
                            Some(Popup::default(PopupKind::Success, "Copied to clipboard!"));
                    };
                };
            }
        }

        _ => {}
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
    match mouse_kind {
        MouseEventKind::ScrollDown => app
            .generate
            .result_screen
            .addresses_page
            .table
            .select_next(),
        MouseEventKind::ScrollUp => app
            .generate
            .result_screen
            .addresses_page
            .table
            .select_previous(),

        _ => {}
    }
}
