pub mod generate;
pub mod home;
pub mod import;

use crate::prelude::*;
use color_eyre::eyre::{Ok, Result};

pub fn render(frame: &mut Frame, app: &mut App) {
    match app.screen {
        AppScreen::Home => home::render(frame, app),
        AppScreen::Generate => generate::render(frame, &mut *app),
        AppScreen::Import => import::render(frame, &mut *app),
    }

    if let Some(popup) = &app.popup {
        popups::render(frame, popup);
    }
}

pub fn update(app: &mut App) -> Result<()> {
    match event::read()? {
        Event::Key(key) => {
            if let Some(popup) = app.popup.take() {
                match key.code {
                    KeyCode::Enter => {
                        if let Some(on_confirm) = popup.on_confirm {
                            on_confirm(app);
                        }
                    }
                    _ => {}
                }

                return Ok(());
            }

            match app.screen {
                AppScreen::Home => home::key(key, app),
                AppScreen::Generate => generate::key(key, app),
                AppScreen::Import => import::key(key, app),
            }
        }

        Event::Mouse(mouse) => match app.screen {
            AppScreen::Home => home::mouse(mouse, app),
            AppScreen::Generate => generate::mouse(mouse, app),
            AppScreen::Import => import::mouse(mouse, app),
        },

        _ => {}
    }

    Ok(())
}
