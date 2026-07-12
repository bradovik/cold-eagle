use crate::{
    app::{
        buttons::{Button, ButtonsState},
        scroll::ScrollState,
    },
    flows::generate::{self, GenerateScreen, result},
    interface::style,
    prelude::*,
    wallet::{Derivation, Wallet},
};

pub const ADDRESSES_PER_PAGE: usize = 25;

#[derive(PartialEq)]
pub enum Focus {
    Derivation,
    Screen,
}

pub struct GenerateState {
    pub screen: GenerateScreen,
    pub navigation: &'static [&'static str],
    pub wallet: Option<Wallet>,
    pub words_list: ListState,
    pub languages_list: ListState,
    pub editing_passphrase: bool,
    pub passphrase: TextArea<'static>,
    pub focus: Option<Focus>,
    pub secrets: generate::result::secrets::State,

    pub derivation_buttons: ButtonsState,
    pub screens_buttons: ButtonsState,

    pub addresses_table: TableState,
    pub addresses_page: u32,
    pub show_details: bool,
    pub details_scroll: ScrollState,
}

impl GenerateState {
    pub fn new() -> Self {
        Self {
            screen: GenerateScreen::Words,
            navigation: &["Generate", "Words", "Language", "Passphrase", "Generated"],
            wallet: None,
            words_list: ListState::default().with_selected(Some(0)),
            languages_list: ListState::default().with_selected(Some(0)),
            passphrase: TextArea::default(),
            editing_passphrase: false,
            focus: Some(Focus::Derivation),
            secrets: generate::result::secrets::State {
                focused: generate::result::secrets::Focused::Mnemonic,
                showing_qr_code: false,
            },
            derivation_buttons: ButtonsState {
                list: Derivation::ALL
                    .iter()
                    .map(|d| Button {
                        icon: None,
                        text: d.as_string(),
                        color: Color::Yellow,
                    })
                    .collect(),
                focus: 0,
            },
            screens_buttons: ButtonsState {
                list: result::Screen::ALL
                    .iter()
                    .map(|d| Button {
                        icon: None,
                        text: d.as_string(),
                        color: style::color(),
                    })
                    .collect(),
                focus: 0,
            },
            addresses_table: TableState::default().with_selected(Some(0)),
            addresses_page: 0,
            show_details: false,
            details_scroll: ScrollState {
                offset: 0,
                max_offset: 0,
            },
        }
    }

    pub fn wallet(&self) -> &Option<Wallet> {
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
