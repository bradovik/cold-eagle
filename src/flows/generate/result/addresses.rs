use crate::{
    app::App,
    interface::{components, patterns},
    prelude::*,
};

pub fn render(area: Rect, layout: patterns::Layout, app: &mut App, frame: &mut Frame) {
    let block = patterns::block().padding(patterns::content_padding());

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
            .addresses(&app.generate.derivation, 0 + (page * 25), 25)
            .iter()
            .map(|addr| {
                let address = addr.address.to_string();
                let parts = &address.split_at(&address.len() - 4);
                let start_str = parts.0.to_string();
                let end_str = parts.1.to_string();
                ListItem::new(Line::from(vec![
                    Span::raw(format!(
                        "{:<20}",
                        format!("m/{}", app.generate.derivation.path(addr.index))
                    )),
                    Span::from(start_str),
                    Span::from(end_str).bold(),
                ]))
            })
            .collect(),
    );

    frame.render_stateful_widget(
        list.block(
            patterns::titled_block(format!("Addresses [{}]", app.generate.addresses_page + 1))
                .padding(patterns::content_padding()),
        ),
        address_area,
        &mut app.generate.addresses_list,
    );

    if app.generate.show_details {
        frame.render_widget(
            patterns::titled_block("Details").padding(patterns::content_padding()),
            details_area,
        );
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

pub fn mouse(mouse_kind: MouseEventKind, app: &mut App) {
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
