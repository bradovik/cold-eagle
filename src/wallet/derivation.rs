use bitcoin::bip32::DerivationPath;
use std::str::FromStr;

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

    pub fn selected(&self) -> usize {
        Self::ALL.iter().position(|e| e == self).unwrap_or(0)
    }
    pub fn previous(&self) -> Self {
        Self::ALL[(self.selected() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
    pub fn next(&self) -> Self {
        Self::ALL[(self.selected() + 1) % Self::ALL.len()]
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
            Self::BIP32 => "m/0",
            Self::BIP44 => "m/44'/0'/0'/0",
            Self::BIP49 => "m/49'/0'/0",
            Self::BIP84 => "m/84'/0'/0",
            Self::BIP141 => "m/0",
        };

        DerivationPath::from_str(path).unwrap()
    }
    pub fn path(&self, index: u32) -> DerivationPath {
        let path_str = match self {
            Self::BIP32 => format!("m/0/{}", index),
            Self::BIP44 => format!("m/44'/0'/0'/0/{}", index),
            Self::BIP49 => format!("m/49'/0'/0'/0/{}", index),
            Self::BIP84 => format!("m/84'/0'/0'/0/{}", index),
            Self::BIP141 => format!("m/0/{}", index),
        };

        DerivationPath::from_str(&path_str).unwrap()
    }
}
