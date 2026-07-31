pub mod buttons;
pub mod popup;
pub mod scroll;

use arboard::Clipboard;

pub const ADDRESSES_PER_PAGE: usize = 25;

use crate::routes::{
    generate::{GenerateScreen, GenerateState},
    home::HomeState,
    import::state::ImportState,
};

pub enum AppAction {
    LeaveGenerateResult,
    Quit,
}

pub enum Route {
    Home,
    Generate,
    Import,
}

pub struct App {
    pub current_flow: Route,
    pub home: HomeState,
    pub generate: GenerateState,
    pub import: ImportState,
    pub clipboard: Option<Clipboard>,
    pub popup: Option<popup::Popup>,
    pub quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            current_flow: Route::Home,
            home: HomeState::new(),
            generate: GenerateState::new(),
            import: ImportState::new(),
            clipboard: Clipboard::new().ok(),
            popup: None,
            quit: false,
        }
    }

    pub fn execute(action: AppAction, app: &mut App) {
        match action {
            AppAction::LeaveGenerateResult => app.generate.screen = GenerateScreen::Passphrase,
            AppAction::Quit => app.quit = true,
        }
    }
}
