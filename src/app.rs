use crate::{
    interface::popups::Popup,
    screens::{generate::GenerateState, home::HomeState, import::state::ImportState},
};
use arboard::Clipboard;

pub const PROJECT_NAME: &str = "Naked Eagle";
pub const PROJECT_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
pub const ADDRESSES_PER_PAGE: usize = 25;

pub enum AppScreen {
    Home,
    Generate,
    Import,
}

pub struct App {
    pub screen: AppScreen,
    pub home: HomeState,
    pub generate: GenerateState,
    pub import: ImportState,
    pub clipboard: Option<Clipboard>,
    pub popup: Option<Popup>,
    pub quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: AppScreen::Home,
            home: HomeState::new(),
            generate: GenerateState::new(),
            import: ImportState::new(),
            clipboard: Clipboard::new().ok(),
            popup: None,
            quit: false,
        }
    }
}
