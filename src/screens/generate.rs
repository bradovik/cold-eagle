pub mod entropy_source;
pub mod language;
pub mod passphrase;
pub mod result;
pub mod words;

use crate::{
    helpers,
    prelude::*,
    screens::generate::{
        entropy_source::EntropySourceScreen, language::LanguageScreen,
        passphrase::PassphraseScreen, result::ResultScreen, words::WordsScreen,
    },
    wallet::Wallet,
};

pub struct GenerateState {
    pub screen: GenerateScreen,
    pub words_screen: WordsScreen,
    pub entropy_source_screen: EntropySourceScreen,
    pub language_screen: LanguageScreen,
    pub passphrase_screen: PassphraseScreen,
    pub result_screen: ResultScreen,
    pub wallet: Option<Wallet>,
}

impl GenerateState {
    pub fn new() -> Self {
        Self {
            screen: GenerateScreen::Words,
            words_screen: WordsScreen::new(),
            entropy_source_screen: EntropySourceScreen::new(),
            language_screen: LanguageScreen::new(),
            passphrase_screen: PassphraseScreen::new(),
            result_screen: ResultScreen::new(),
            wallet: None,
        }
    }

    pub fn wallet(&self) -> &Option<Wallet> {
        &self.wallet
    }

    pub fn derivations() -> &'static [usize] {
        &[32, 44, 49, 84, 141]
    }

    pub fn languages() -> &'static [bip39::Language] {
        &bip39::Language::ALL
    }
    pub fn language_name(language: bip39::Language) -> &'static str {
        match language {
            bip39::Language::English => "English (recommended)",
            bip39::Language::SimplifiedChinese => "中文(简体)",
            bip39::Language::TraditionalChinese => "中文(繁體)",
            bip39::Language::Czech => "Čeština",
            bip39::Language::French => "Français",
            bip39::Language::Italian => "Italiano",
            bip39::Language::Japanese => "日本語",
            bip39::Language::Korean => "한국어",
            bip39::Language::Portuguese => "Português",
            bip39::Language::Spanish => "Español",
        }
    }

    pub fn selected_language(&self) -> bip39::Language {
        self.language_screen
            .list
            .selected()
            .and_then(|i| Self::languages().get(i))
            .cloned()
            .unwrap_or(bip39::Language::English)
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum GenerateScreen {
    Words,
    EntropySource,
    Language,
    Passphrase,
    Result,
}
impl GenerateScreen {
    pub const ALL: &[GenerateScreen] = &[
        Self::Words,
        Self::EntropySource,
        Self::Language,
        Self::Passphrase,
        Self::Result,
    ];

    pub fn selected(&self) -> usize {
        Self::ALL.iter().position(|i| i == self).unwrap_or(0)
    }
    pub fn select_next(&mut self) {
        *self = Self::ALL[self.selected().saturating_add(1).min(Self::ALL.len() - 1)];
    }
    pub fn select_previous(&mut self) {
        *self = Self::ALL[self.selected().saturating_sub(1)];
    }
}

pub fn render(frame: &mut Frame, app: &mut App) {
    match &app.generate.screen {
        GenerateScreen::Words => words::render(app, frame),
        GenerateScreen::EntropySource => entropy_source::render(app, frame),
        GenerateScreen::Language => language::render(app, frame),
        GenerateScreen::Passphrase => passphrase::render(app, frame),
        GenerateScreen::Result => result::render(app, frame),
    }
}

pub fn key(key: KeyEvent, app: &mut App) {
    let key_code = helpers::normalize(key.code);

    match &app.generate.screen {
        GenerateScreen::Words => words::key(key_code, app),
        GenerateScreen::EntropySource => entropy_source::key(key_code, app),
        GenerateScreen::Language => language::key(key_code, app),
        GenerateScreen::Passphrase => passphrase::key(key, app),
        GenerateScreen::Result => result::key(key_code, app),
    }
}

pub fn mouse(mouse: MouseEvent, app: &mut App) {
    match app.generate.screen {
        GenerateScreen::Words => words::mouse(mouse.kind, app),
        GenerateScreen::EntropySource => entropy_source::mouse(mouse.kind, app),
        GenerateScreen::Language => language::mouse(mouse.kind, app),
        GenerateScreen::Passphrase => {}
        GenerateScreen::Result => result::mouse(mouse.kind, app),
    }
}
