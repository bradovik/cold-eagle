<div align="center">

<p align="center">
  <img src="assets/cold-eagle.svg" alt="Cold Eagle Logo" width="96" height="93" />
  <br />
  <h1>Cold Eagle</h1>
</p>

<p align="center">
  <strong>Ian Coleman's BIP39 toolkit, reimagined as a fast, offline-first terminal app in Rust.</strong>
</p>

<p align="center">
  <a href="https://github.com/bradovik/cold-eagle/releases/latest">
    <img src="https://img.shields.io/github/v/release/bradovik/cold-eagle?style=flat-square&color=f7931a&label=Release" alt="Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/Built%20with-Rust%20%2B%20Ratatui-dea584?style=flat-square&logo=rust" alt="Rust + Ratatui" />
  <img src="https://img.shields.io/badge/Bitcoin-BIP39%20%7C%20BIP32%2F44%2F49%2F84%2F141-f7931a?style=flat-square&logo=bitcoin" alt="Bitcoin Standards" />
  <img src="https://img.shields.io/badge/Status-Experimental-eab308?style=flat-square" alt="Experimental Status" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-4ade80?style=flat-square" alt="MIT License" />
  </a>
</p>

</div>

---

> [!WARNING]
> **Experimental Software:** Cold Eagle is currently in an early experimental stage. Standard **BIP39 wallet generation** is already functional, while **wallet import** and **alternative generation methods** are still under active development. Do not rely on experimental builds for large or production funds yet.

## 🎯 Why Cold Eagle?

Generating or inspecting Bitcoin recovery phrases in a web browser means dealing with browser extensions, cached tabs, and heavy HTML pages — even when running offline.

**Cold Eagle** brings the core power of **Ian Coleman's BIP39 tool** straight into a lightweight, **100% offline terminal interface** built in **Rust**. Generate new wallets, import existing mnemonics, inspect entropy/checksums, derive addresses across standard BIP paths, and render QR codes directly inside your terminal — with zero network calls and complete privacy.

- **Zero browser exposure** — runs natively in your terminal with no web engine, no extensions, and no background network activity.
- **Air-gapped friendly** — ideal for offline machines, Tails/Live USB environments, and cold-storage workflows.
- **Practical & fast** — full keyboard and mouse support powered by **Ratatui**, with instant pagination, QR code popups, and one-key clipboard copy.

---

## ✨ Features & Status

### Ready
- **BIP39 Wallet Generation** — Create new recovery phrases with support for all BIP39 languages and optional passphrases.
- **Full Cryptographic Inspection** — View Mnemonic, BIP39 Seed (hex), Entropy, Raw Binary (11-bit chunks), Checksum, Master Fingerprint, BIP32 Root Key, and Account Extended Keys (`xprv` / `xpub`).
- **Multi-Standard Derivation Paths** — Derive addresses across **BIP32**, **BIP44** (Legacy `P2PKH`), **BIP49** (Nested SegWit `P2SH-P2WPKH`), **BIP84** (Native SegWit `P2WPKH`), and **BIP141**, displaying 25 addresses per page with Public and Private Keys.
- **Terminal QR Codes** — Render crisp QR codes directly in the terminal for easy scanning on mobile or hardware wallets.
- **Clipboard Integration & Mouse Support** — Copy keys, seeds, and addresses quickly via native OS clipboard support with keyboard and mouse navigation.

### In Development
- **Wallet Import** — Importing existing BIP39 mnemonics, seeds, and extended keys.
- **Alternative Generation Methods** — Custom entropy sources and additional wallet generation modes.

---

## 🛠️ Building & Running from Source

Make sure you have the [Rust toolchain](https://rustup.rs) installed (Edition 2024):

```bash
git clone https://github.com/bradovik/cold-eagle.git
cd cold-eagle
cargo run --release
```

To build a standalone release binary:

```bash
cargo build --release
```

The compiled binary will be located at `target/release/cold-eagle`.

---

## 🔒 Security Disclaimer

- Cold Eagle performs **no network requests** and stores **no keys or seeds** on disk.
- For real funds, always run key generation tools on a trusted, **air-gapped (offline)** machine and verify addresses independently before sending Bitcoin.
- This software is provided as-is under the MIT License; always audit cryptographic tools before relying on them in production.

---

## 📄 License & Credits

Created by **[Bradovik](https://github.com/bradovik)** · Released under the [MIT License](LICENSE).
