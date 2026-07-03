use crate::prelude::*;

use arboard::Clipboard;
use bitcoin::bip32::DerivationPath;
use ratatui_textarea::TextArea;
use std::str::FromStr;

pub struct ScrollState {
    pub offset: u16,
    pub max_offset: u16,
}

pub struct HomeFlow {
    pub scroll: ScrollState,
}
impl HomeFlow {
    pub fn new() -> Self {
        Self {
            scroll: ScrollState {
                offset: 0,
                max_offset: 0,
            },
        }
    }
}

#[derive(Copy, Clone, PartialEq)]
pub enum Derivation {
    BIP32,
    BIP44,
    BIP49,
    BIP84,
    BIP141,
}
impl Derivation {
    pub const ALL: &'static [Derivation] = &[
        Self::BIP32,
        Self::BIP44,
        Self::BIP49,
        Self::BIP84,
        Self::BIP141,
    ];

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
            Self::BIP32 => "BIP32",
            Self::BIP44 => "BIP44",
            Self::BIP49 => "BIP49",
            Self::BIP84 => "BIP84",
            Self::BIP141 => "BIP141",
        }
    }
    pub fn account_path(&self) -> DerivationPath {
        let path = match self {
            Self::BIP32 => "m/0'/0'",
            Self::BIP44 => "m/44'/0'/0'",
            Self::BIP49 => "m/49'/0'/0'",
            Self::BIP84 => "m/84'/0'/0'",
            Self::BIP141 => "m/0'",
        };

        DerivationPath::from_str(path).unwrap()
    }
    pub fn path(&self, index: u32) -> DerivationPath {
        let path_str = match self {
            Self::BIP32 => format!("m/0'/0'/{}", index),
            Self::BIP44 => format!("m/44'/0'/0'/0/{}", index),
            Self::BIP49 => format!("m/49'/0'/0'/0/{}", index),
            Self::BIP84 => format!("m/84'/0'/0'/0/{}", index),
            Self::BIP141 => format!("m/0'/{}", index),
        };

        DerivationPath::from_str(&path_str).unwrap()
    }
}

#[derive(PartialEq)]
pub enum Focus {
    Derivation,
    Page,
}

pub struct GenerateFlow {
    pub screen: generate::Screen,
    pub navigation: &'static [&'static str],
    pub wallet: Option<wallet::Wallet>,
    pub words_list: ListState,
    pub languages_list: ListState,
    pub editing_passphrase: bool,
    pub passphrase: TextArea<'static>,
    pub result_screen: generate::ResultScreen,
    pub focus: Option<Focus>,
    pub secrets: generate::SecretsState,
    pub derivation: Derivation,
    pub addresses_list: ListState,
    pub addresses_page: u32,
    pub show_details: bool,
    pub details_scroll: ScrollState,
}
impl GenerateFlow {
    pub fn new() -> Self {
        Self {
            screen: generate::Screen::Words,
            navigation: &["Generate", "Words", "Language", "Passphrase", "Generated"],
            wallet: None,
            words_list: patterns::list_state(),
            languages_list: patterns::list_state(),
            passphrase: TextArea::default(),
            editing_passphrase: false,
            result_screen: generate::ResultScreen::Secrets,
            focus: Some(Focus::Derivation),
            secrets: generate::SecretsState {
                focused: generate::SecretsFocused::Mnemonic,
                showing_qr_code: false,
            },
            derivation: Derivation::BIP84,
            addresses_list: patterns::list_state(),
            addresses_page: 0,
            show_details: false,
            details_scroll: ScrollState {
                offset: 0,
                max_offset: 0,
            },
        }
    }

    pub fn wallet(&self) -> &Option<wallet::Wallet> {
        &self.wallet
    }

    pub fn derivations() -> &'static [usize] {
        &[32, 44, 49, 84, 141]
    }

    pub fn words() -> &'static [usize] {
        &[12, 15, 18, 21, 24]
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

    pub fn selected_words(&self) -> usize {
        self.words_list
            .selected()
            .and_then(|i| Self::words().get(i))
            .cloned()
            .unwrap_or(0)
    }
    pub fn selected_language(&self) -> bip39::Language {
        self.languages_list
            .selected()
            .and_then(|i| Self::languages().get(i))
            .cloned()
            .unwrap_or(bip39::Language::English)
    }
}

pub struct ImportFlow {
    pub screen: import::Screen,
    pub wallet: Option<wallet::Wallet>,
    pub mnemonic: TextArea<'static>,
    pub entropy: ListState,
    pub passphrase: TextArea<'static>,
    pub editing_passphrase: bool,
}
impl ImportFlow {
    pub fn new() -> Self {
        Self {
            screen: import::Screen::EnterMnemonic,
            wallet: None,
            mnemonic: TextArea::default(),
            entropy: patterns::list_state(),
            passphrase: TextArea::default(),
            editing_passphrase: false,
        }
    }
}

pub enum PopupKind {
    Info,
    Success,
    Warning,
    Error,
}
pub struct ActivePopup {
    pub kind: PopupKind,
    pub message: String,
}
pub enum Flow {
    Home,
    Generate,
    Import,
}
pub struct App {
    pub current_flow: Flow,

    pub home: HomeFlow,
    pub generate: GenerateFlow,
    pub import: ImportFlow,

    pub clipboard: Option<Clipboard>,
    pub active_popup: Option<ActivePopup>,
    pub quit: bool,
}
impl App {
    pub fn new() -> Self {
        Self {
            current_flow: Flow::Home,

            home: HomeFlow::new(),
            generate: GenerateFlow::new(),
            import: ImportFlow::new(),

            clipboard: Clipboard::new().ok(),
            active_popup: None,
            quit: false,
        }
    }
}
