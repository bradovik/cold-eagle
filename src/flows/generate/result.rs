pub mod addresses;
pub mod secrets;

use crate::{
    app::{App, AppAction, popup},
    flows::generate::state::Focus,
    interface::{components, patterns},
    prelude::*,
    wallet::Derivation,
};

#[derive(Copy, Clone, PartialEq)]
pub enum Screen {
    Secrets,
    Addresses,
}
impl Screen {
    const ALL: &'static [Screen] = &[Self::Secrets, Self::Addresses];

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
    let layout = patterns::layout(frame.area());

    let [derivations_area, pages_area, body_area] = Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .areas(layout.content);

    components::render_navigation(&app.generate.navigation, ">", 4, layout.navigation, frame);

    let derivations: Vec<&str> = Derivation::ALL.iter().map(|d| d.as_string()).collect();
    let derivation_tabs = patterns::tabs(&derivations, "|").select(app.generate.derivation.index());
    let pages: Vec<&str> = Screen::ALL.iter().map(|d| d.as_string()).collect();
    let page_tabs = patterns::tabs(&pages, "|").select(app.generate.result_screen.index());

    if app.generate.focus == None {
        match &app.generate.result_screen {
            Screen::Secrets => secrets::render(body_area, layout, app, frame),
            Screen::Addresses => addresses::render(body_area, layout, app, frame),
        }
    } else {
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

    let mut derivation_block = patterns::titled_block("Derivation Path");
    if app.generate.focus == Some(Focus::Derivation) {
        derivation_block = derivation_block.border_style(patterns::accent_color());
    };
    frame.render_widget(derivation_tabs.block(derivation_block), derivations_area);

    let mut pages_block = patterns::titled_block("Pages");
    if app.generate.focus == Some(Focus::Page) {
        pages_block = pages_block.border_style(patterns::accent_color());
    };
    frame.render_widget(page_tabs.block(pages_block), pages_area);
}

pub fn key(key_code: KeyCode, app: &mut App) {
    match app.generate.focus {
        Some(Focus::Derivation) => match key_code {
            KeyCode::Right | KeyCode::Char('l') => {
                app.generate.derivation = app.generate.derivation.next();
            }
            KeyCode::Left | KeyCode::Char('h') => {
                app.generate.derivation = app.generate.derivation.previous();
            }
            KeyCode::Enter => app.generate.focus = Some(Focus::Page),

            KeyCode::Esc | KeyCode::Char('b') => {
                app.popup = popup::leave_with_warning(AppAction::LeaveGenerateResult)
            }

            KeyCode::Char('q') => app.popup = popup::quit(),

            _ => {}
        },

        Some(Focus::Page) => match key_code {
            KeyCode::Right | KeyCode::Char('l') => {
                app.generate.result_screen = app.generate.result_screen.next()
            }
            KeyCode::Left | KeyCode::Char('h') => {
                app.generate.result_screen = app.generate.result_screen.previous()
            }
            KeyCode::Enter => app.generate.focus = None,

            KeyCode::Esc | KeyCode::Char('b') => app.generate.focus = Some(Focus::Derivation),
            KeyCode::Char('q') => app.popup = popup::quit(),

            _ => {}
        },

        None => match app.generate.result_screen {
            Screen::Secrets => secrets::key(key_code, app),

            Screen::Addresses => addresses::key(key_code, app),
        },
    }
}
