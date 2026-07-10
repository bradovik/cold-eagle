use crate::{
    app::App,
    flows::generate::state::{ADDRESSES_PER_PAGE, Focus},
    interface::{
        components,
        patterns::{self, AppLayout},
        popups,
    },
    prelude::*,
    wallet::{self},
};

pub fn render(area: Rect, layout: AppLayout, app: &mut App, frame: &mut Frame) {
    if let Some(derivation) = wallet::Derivation::ALL.get(app.generate.derivation_buttons.focus) {
        let block = patterns::block();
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

        let wallet = app.generate.wallet.as_ref().unwrap();
        let page = app.generate.addresses_page;
        let list = patterns::list(
            wallet
                .addresses(
                    derivation,
                    0 + (page * ADDRESSES_PER_PAGE as u32),
                    ADDRESSES_PER_PAGE,
                )
                .iter()
                .map(|addr| {
                    let address = addr.address.to_string();
                    let parts = &address.split_at(&address.len() - 4);
                    let start_str = parts.0.to_string();
                    let end_str = parts.1.to_string();
                    ListItem::new(Line::from(vec![
                        Span::raw(format!(
                            "{:<20}",
                            format!("m/{}", derivation.path(addr.index))
                        )),
                        Span::from(start_str),
                        Span::from(end_str).bold(),
                    ]))
                })
                .collect(),
        );

        frame.render_stateful_widget(
            list.block(patterns::titled_block(format!(
                "Addresses - Page {}",
                app.generate.addresses_page + 1
            ))),
            address_area,
            &mut app.generate.addresses_list,
        );

        if app.generate.show_details {
            frame.render_widget(patterns::titled_block("Details"), details_area);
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
            KeyCode::Down | KeyCode::Char('j') => app.generate.addresses_list.select_next(),
            KeyCode::Up | KeyCode::Char('k') => app.generate.addresses_list.select_previous(),
            KeyCode::Enter => app.generate.show_details = !app.generate.show_details,

            KeyCode::Right | KeyCode::Char('l') => app.generate.addresses_page += 1,
            KeyCode::Left | KeyCode::Char('h') => {
                app.generate.addresses_page = app.generate.addresses_page.saturating_sub(1)
            }

            KeyCode::Char('c') => {
                if let Some(index) = app.generate.addresses_list.selected() {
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
