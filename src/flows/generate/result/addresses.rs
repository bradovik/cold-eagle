use crate::{
    app::App,
    flows::generate::state::{ADDRESSES_PER_PAGE, Focus},
    interface::{
        components, popups,
        style::{self, AppLayout},
    },
    prelude::*,
    wallet,
};

pub fn render(area: Rect, layout: AppLayout, app: &mut App, frame: &mut Frame) {
    if let Some(derivation) = wallet::Derivation::ALL.get(app.generate.derivation_buttons.focus) {
        let block = style::focused_block(app.generate.focus == None, style::color());
        frame.render_widget(block, area);

        let [address_area, details_area] = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                if app.generate.show_details {
                    Constraint::Percentage(50)
                } else {
                    Constraint::Min(0)
                },
                if app.generate.show_details {
                    Constraint::Percentage(50)
                } else {
                    Constraint::Length(0)
                },
            ])
            .areas(area);

        let page = app.generate.addresses_page;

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

        let header = Row::new(["Derivation", "Address", "Public Key", "Private Key"])
            .style(Style::new().dark_gray());

        let rows: Vec<Row<'_>> = addresses
            .iter()
            .map(|addr| {
                let address = addr.address.to_string();
                let parts = &address.split_at(&address.len() - 4);
                Row::new([
                    Line::from(format!("m/{}", derivation.path(addr.index))).magenta(),
                    Line::from(vec![
                        Span::from(parts.0.to_string()),
                        Span::from(parts.1.to_string()).bold(),
                    ]),
                    Line::from(addr.public_key.to_string()).green(),
                    Line::from(addr.private_key.to_string()).yellow(),
                ])
            })
            .collect();

        let table = Table::new(
            rows,
            [
                Constraint::Length(derivation_width),
                Constraint::Length(address_width),
                Constraint::Fill(1),
                Constraint::Fill(1),
            ],
        )
        .header(header)
        .row_highlight_style(Style::default().fg(style::list_color()).reversed().bold());

        frame.render_stateful_widget(
            table.block(style::focused_titled_block(
                format!("Addresses - Page {}", app.generate.addresses_page + 1),
                app.generate.focus == None && !app.generate.show_details,
                style::color(),
            )),
            address_area,
            &mut app.generate.addresses_table,
        );

        if app.generate.show_details {
            frame.render_widget(style::titled_block("Details", style::color()), details_area);
        }

        components::render_instructions(
            &[
                ["↑/↓", "Navigate"],
                ["←/→", "Switch"],
                ["Enter", "Details"],
                ["c", "Copy address"],
                ["Esq", "Back"],
                ["q", "Quit"],
            ],
            layout.instructions,
            frame,
        );
    }
}

pub fn key(key_code: KeyCode, app: &mut App) {
    if let Some(derivation) = wallet::Derivation::ALL.get(app.generate.derivation_buttons.focus) {
        match key_code {
            KeyCode::Down | KeyCode::Char('j') => app.generate.addresses_table.select_next(),
            KeyCode::Up | KeyCode::Char('k') => app.generate.addresses_table.select_previous(),
            KeyCode::Enter => app.generate.show_details = !app.generate.show_details,

            KeyCode::Right | KeyCode::Char('l') => app.generate.addresses_page += 1,
            KeyCode::Left | KeyCode::Char('h') => {
                app.generate.addresses_page = app.generate.addresses_page.saturating_sub(1)
            }

            KeyCode::Char('c') => {
                if let Some(index) = app.generate.addresses_table.selected() {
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
                        app.popup = popups::copied();
                    };
                };
            }

            KeyCode::Esc | KeyCode::Char('b') => app.generate.focus = Some(Focus::Screen),
            KeyCode::Char('q') => app.popup = popups::quit(),

            _ => {}
        }
    }
}

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
    if app.generate.show_details {
        match mouse_kind {
            MouseEventKind::ScrollUp => {
                app.generate.details_scroll.offset =
                    app.generate.details_scroll.offset.saturating_sub(1);
            }
            MouseEventKind::ScrollDown => {
                app.generate.details_scroll.offset = app
                    .generate
                    .details_scroll
                    .offset
                    .saturating_add(1)
                    .min(app.generate.details_scroll.max_offset);
            }

            _ => {}
        }
    }
}
