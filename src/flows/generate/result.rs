pub mod addresses;
pub mod secrets;

use crate::{
    app::{App, AppAction},
    flows::generate::state::Focus,
    interface::{buttons, components, patterns, popups},
    prelude::*,
};

#[derive(Copy, Clone, PartialEq)]
pub enum Screen {
    Secrets,
    Addresses,
}
impl Screen {
    pub const ALL: &'static [Screen] = &[Self::Secrets, Self::Addresses];

    pub fn index(&self) -> usize {
        Self::ALL.iter().position(|e| e == self).unwrap()
    }
    pub fn previous(&self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
    pub fn next(&self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub fn as_string(&self) -> &'static str {
        match self {
            Self::Secrets => "Secrets",
            Self::Addresses => "Addresses",
        }
    }
}

pub fn render(app: &mut App, frame: &mut Frame) {
    let layout = patterns::layout(frame);

    let [screens_area, body_area, derivations_area] = Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .areas(layout.content);
    let [screens_area] = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50)])
        .areas(screens_area);

    if app.generate.focus != None {
        components::render_instructions(
            &[
                ["←/→", "Navigate"],
                ["Enter", "Select"],
                ["Esq", "Back"],
                ["q", "Quit"],
            ],
            layout.instructions,
            frame,
        );
    };

    buttons::render(
        &app.generate.screens_buttons,
        app.generate.focus == Some(Focus::Screen),
        screens_area,
        frame,
    );

    if let Some(screen) = Screen::ALL.get(app.generate.screens_buttons.focus) {
        match screen {
            Screen::Secrets => secrets::render(body_area, layout, app, frame),
            Screen::Addresses => addresses::render(body_area, layout, app, frame),
        }
    }

    buttons::render(
        &app.generate.derivation_buttons,
        app.generate.focus == Some(Focus::Derivation),
        derivations_area,
        frame,
    );
}

pub fn key(key_code: KeyCode, app: &mut App) {
    match app.generate.focus {
        Some(Focus::Derivation) => match key_code {
            KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                app.generate.derivation_buttons.next()
            }
            KeyCode::Left | KeyCode::Char('h') => app.generate.derivation_buttons.previous(),
            KeyCode::Enter => app.generate.focus = Some(Focus::Screen),

            KeyCode::Esc | KeyCode::Char('b') => {
                app.popup = popups::leave_with_warning(AppAction::LeaveGenerateResult)
            }

            KeyCode::Char('q') => app.popup = popups::quit(),

            _ => {}
        },

        Some(Focus::Screen) => match key_code {
            KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                app.generate.screens_buttons.next()
            }
            KeyCode::Left | KeyCode::Char('h') => app.generate.screens_buttons.previous(),
            KeyCode::Enter => app.generate.focus = None,

            KeyCode::Esc | KeyCode::Char('b') => app.generate.focus = Some(Focus::Derivation),
            KeyCode::Char('q') => app.popup = popups::quit(),

            _ => {}
        },

        None => {
            if let Some(screen) = Screen::ALL.get(app.generate.screens_buttons.focus) {
                match screen {
                    Screen::Secrets => secrets::key(key_code, app),
                    Screen::Addresses => addresses::key(key_code, app),
                }
            }
        }
    }
}
