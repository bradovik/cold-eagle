pub mod generate;
pub mod home;
pub mod import;

use crate::{
    app::{App, Flow},
    interface::components,
    prelude::*,
};

use color_eyre::eyre::{Ok, Result};

pub fn render(frame: &mut Frame, app: &mut App) {
    match app.current_flow {
        Flow::Home => home::render(frame, app),
        Flow::Generate => generate::render(frame, &mut *app),
        Flow::Import => import::render(frame, &mut *app),
    }

    if let Some(popup) = &app.popup {
        components::render_popup(frame, popup);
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
                Flow::Home => home::key(app, key),
                Flow::Generate => generate::key(app, key),
                Flow::Import => import::key(key, app),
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
