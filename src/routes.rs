pub mod generate;
pub mod home;
pub mod import;

use crate::prelude::*;
use color_eyre::eyre::{Ok, Result};

pub fn render(frame: &mut Frame, app: &mut App) {
    match app.current_flow {
        Route::Home => home::render(frame, app),
        Route::Generate => generate::render(frame, &mut *app),
        Route::Import => import::render(frame, &mut *app),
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
                        if let Some(action) = popup.action {
                            App::execute(action, app);
                        }
                    }
                    _ => {}
                }

                return Ok(());
            }

            match app.current_flow {
                Route::Home => home::key(key, app),
                Route::Generate => generate::key(key, app),
                Route::Import => import::key(key, app),
            }
        }

        _ => {}
    }

    Ok(())
}
