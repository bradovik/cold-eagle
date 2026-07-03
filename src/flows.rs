pub mod generate;
pub mod home;
pub mod import;

use crate::prelude::*;

use color_eyre::eyre::{Ok, Result};
use ratatui::crossterm::event::{self, Event};

pub fn render(frame: &mut Frame, app: &mut App) {
    match app.current_flow {
        Flow::Home => home::render(frame, app),
        Flow::Generate => generate::render(frame, &mut *app),
        Flow::Import => import::render(frame, &mut *app),
    }

    if let Some(popup) = &app.active_popup {
        components::render_popup(frame, popup);
    }
}

pub fn update(app: &mut App) -> Result<()> {
    match event::read()? {
        Event::Key(key) => {
            if app.active_popup.is_some() {
                app.active_popup = None;
                return Ok(());
            }

            match app.current_flow {
                Flow::Home => home::key(app, key),
                Flow::Generate => generate::key(app, key),
                _ => {}
            }
        }

        Event::Mouse(mouse) => match app.current_flow {
            Flow::Home => home::mouse(app, mouse),
            Flow::Generate => generate::mouse(app, mouse),
            _ => {}
        },
        _ => {}
    }

    Ok(())
}
