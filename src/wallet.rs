pub mod derivation;

pub use derivation::Derivation;

use bip39::{Language, Mnemonic};
use bitcoin::bip32::{Fingerprint, Xpriv, Xpub};
use bitcoin::hex::prelude::*;
use bitcoin::key::Secp256k1;
use bitcoin::{Address, CompressedPublicKey, Network, PrivateKey};
use color_eyre::eyre::Result;

pub struct DerivedAddress {
    pub index: u32,
    pub address: Address,
    pub private_key: PrivateKey,
    pub public_key: bitcoin::key::PublicKey,
}

pub struct Wallet {
    pub bip39_mnemonic: Mnemonic,
    pub bip32_root_key: Xpriv,
    pub bip39_seed: [u8; 64],
    pub filtered_entropy: Vec<u8>,
    pub binary_checksum: u8,
    pub fingerprint: Fingerprint,
}
impl Wallet {
    pub fn generate(language: Language, word_count: usize, passphrase: &str) -> Result<Self> {
        let secp = Secp256k1::new();

        let bip39_mnemonic = Mnemonic::generate_in(language, word_count)?;
        let bip39_seed = bip39_mnemonic.to_seed(passphrase);
        let filtered_entropy = bip39_mnemonic.to_entropy();
        let bip32_root_key = Xpriv::new_master(Network::Bitcoin, &bip39_seed)?;
        let binary_checksum = bip39_mnemonic.checksum();
        let fingerprint = bip32_root_key.fingerprint(&secp);

        Ok(Self {
            bip39_mnemonic,
            filtered_entropy,
            bip39_seed,
            binary_checksum,
            fingerprint,
            bip32_root_key,
        })
    }

    pub fn extended_priv_key(&self, derivation: Derivation) -> String {
        let secp = Secp256k1::new();
        let xpriv = self
            .bip32_root_key
            .derive_priv(&secp, &derivation.account_path())
            .unwrap();

        xpriv.to_string()
    }
    pub fn extended_pub_key(&self, derivation: Derivation) -> String {
        let secp = Secp256k1::new();
        let xpriv = self
            .bip32_root_key
            .derive_priv(&secp, &derivation.account_path())
            .unwrap();
        let xpub = Xpub::from_priv(&secp, &xpriv);

        xpub.to_string()
    }

    pub fn mnemonic(&self) -> String {
        self.bip39_mnemonic.clone().to_string()
    }
    pub fn bip32_root_key(&self) -> String {
        self.bip32_root_key.to_string()
    }
    pub fn seed(&self) -> String {
        self.bip39_seed.to_lower_hex_string()
    }
    pub fn entropy(&self) -> String {
        self.filtered_entropy.to_lower_hex_string()
    }
    pub fn raw_binary(&self) -> String {
        let bits: Vec<u8> = self
            .filtered_entropy
            .iter()
            .flat_map(|byte| (0..8).rev().map(move |i| ((byte >> i) & 1) as u8 + b'0'))
            .collect();

        bits.chunks(11)
            .map(|c| std::str::from_utf8(c).unwrap())
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn checksum(&self) -> String {
        format!("{:04b}", self.binary_checksum)
    }
    pub fn fingerprint(&self) -> String {
        self.fingerprint.to_string()
    }

    pub fn address(&self, derivation: Derivation, index: u32) -> DerivedAddress {
        let secp = Secp256k1::new();
        let derived_priv_key = self
            .bip32_root_key
            .derive_priv(&secp, &derivation.path(index))
            .unwrap();
        let private_key = derived_priv_key.to_priv();
        let public_key = private_key.public_key(&secp);

        let compressed_public_key =
            CompressedPublicKey::from_private_key(&secp, &private_key).unwrap();

        let address = match derivation {
            Derivation::BIP32 => Address::p2pkh(&public_key, Network::Bitcoin),
            Derivation::BIP44 => Address::p2pkh(&public_key, Network::Bitcoin),
            Derivation::BIP49 => Address::p2shwpkh(&compressed_public_key, Network::Bitcoin),
            Derivation::BIP84 => Address::p2wpkh(&compressed_public_key, Network::Bitcoin),
            Derivation::BIP141 => Address::p2wpkh(&compressed_public_key, Network::Bitcoin),
        };

        DerivedAddress {
            index,
            address,
            private_key,
            public_key,
        }
    }
    pub fn addresses(
        &self,
        derivation: &Derivation,
        start: u32,
        amount: usize,
    ) -> Vec<DerivedAddress> {
        (start..start + amount as u32)
            .map(|i| self.address(*derivation, i))
            .collect()
    }
}
