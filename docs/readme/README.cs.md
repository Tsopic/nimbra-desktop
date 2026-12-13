<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/icon-dark.png" />
    <img src="../../.github/assets/icon-light.png" alt="Nimbra" width="128" height="128" />
  </picture>

  <h1>Nimbra</h1>

  <p>
    <a href="../../README.md">English</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.pt-BR.md">Português (Brasil)</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <strong>Čeština</strong> ·
    <a href="README.md">Další</a>
  </p>

  <p><strong>Bleskově rychlá pošta. Nic navíc.</strong></p>

  <p>
    Nativní e-mailový klient pro macOS, Windows a Linux, napsaný v Rustu a vykreslovaný na GPU pomocí <a href="https://www.gpui.rs">GPUI</a>.<br />
    Každá akce je jedna klávesa, tvoje pošta zůstává ve tvém počítači a najdeš v něm jen to, co potřebuješ.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 nebo novější" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 a 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 nebo novější" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Licence MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Funkce</a> ·
    <a href="#install">Instalace</a> ·
    <a href="#keys">Klávesy</a> ·
    <a href="#privacy">Soukromí</a> ·
    <a href="../../docs/guide.md">Průvodce</a> ·
    <a href="../../CONTRIBUTING.md">Přispívání</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Okno Nimbry: postranní panel s rozdělenou poštou, schránkami a štítky, seznam vláken a otevřený e-mail." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Funkce

- **Rychlá od základu.** Nativní Rust vykreslovaný na GPU, žádný Electron. Otevře se rovnou do tvé pošty.
- **Jedna klávesa na všechno.** `E` hotovo, `H` odložit, `R` odpovědět, `/` hledat a `⌘K` najde jakoukoli akci.
- **Všechny účty v jedné schránce.** Gmail, Microsoft, IMAP a JMAP, s jedním hledáním napříč všemi.
- **Rozdělená pošta.** Primární, Aktualizace, Promo akce a Sociální sítě z Gmailu, každá s vlastním počtem.
- **Odložení a připomenutí,** vrácení odeslání a odeslání později, u každého účtu.
- **Tvoje pošta zůstává ve tvém počítači,** šifrovaná, a funguje i offline.
- **Spolupracuje s tvým asistentem.** Claude, Cursor nebo jakákoli aplikace MCP, v účtech, které povolíš.
- **Světlý i tmavý vzhled,** s e-maily ztmavenými tak, aby ladily.
- **Mluví tvým jazykem,** podle tvého systému.

[Všechno, co umí](../../docs/guide.md#features)

## Účty

| Účet | Jak se Nimbra připojuje |
| --- | --- |
| Gmail, Google Workspace | IMAP a SMTP s [heslem aplikace](https://nimbra.me/help/app-passwords#gmail), dokud Google Nimbru prověřuje; účty, které se dřív přihlásily přes Google, dál používají Gmail API |
| Outlook.com, Hotmail, Microsoft 365 | IMAP a SMTP, s přihlášením přes Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, jakýkoli server JMAP | JMAP, s tokenem API nebo heslem |
| iCloud, Yahoo, Zoho, jakýkoli jiný | IMAP a SMTP, s heslem nebo heslem aplikace |

Nová pošta dorazí hned tam, kde to server podporuje (IMAP IDLE, JMAP push), a stahuje se jen to, co se změnilo (CONDSTORE). Hesla a přihlášení zůstávají v klíčence tvého systému. Zatím nepodporováno: POP3 a servery Exchange přes EWS nebo ActiveSync. Podrobnosti najdeš v [Připojení pošty](../../docs/accounts.md).

<a id="install"></a>

## Instalace

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download) nebo `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 a 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows může varovat před neznámým vydavatelem: zvol **Další informace** a pak **Přesto spustit**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 a arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra se sama aktualizuje na všech třech systémech. Je ve verzi alfa: počítej s nedodělky. [Připojení pošty](../../docs/accounts.md) pokrývá Gmail, Microsoft, IMAP a JMAP, v [CHANGELOG.md](../../CHANGELOG.md) najdeš novinky a [Vývoj Nimbry](../../docs/development.md) popisuje, jak si ji sestavit.

<a id="keys"></a>

## Klávesy

| Klávesa | Akce |
| --- | --- |
| `J` / `K` | Další / předchozí vlákno |
| `E` | Označit jako hotové |
| `H` | Odložit |
| `R` / `C` | Odpovědět / nová zpráva |
| `/` | Hledat |
| `⌘K` | Jakákoli akce, napsáním |
| `?` | Všechny zkratky |

Každou klávesu můžeš změnit v **Nastavení › Zkratky**. Celý seznam je v [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Soukromí

- **Žádný server Nimbry.** Nimbra komunikuje přímo s tvými poštovními servery.
- **Šifrovaná data na disku,** s přihlášeními a klíčem v Klíčence (ve Windows ve Správci pověření, v Linuxu v přihlašovací klíčence).
- **Uzamčené e-maily:** žádné skripty, nic vzdáleného kromě obrázků a ve čtečce obrázky jen na požádání.
- **Asistenti jen na tvůj pokyn.** Ve výchozím stavu vypnutí a jen místně; pošta, kterou asistent čte, jde k jeho poskytovateli.
- **Jen anonymní počty použití:** kolik počítačů denně otevře Nimbru, s verzí aplikace a systému. Nic o tobě ani o tvé poště. Vypneš to v **Nastavení › Soukromí a zabezpečení**; [`src/usage.rs`](../../src/usage.rs) je celý kód.

[Soukromí a zabezpečení](../../docs/privacy.md) obsahuje všechny podrobnosti, včetně telemetrické události.

## Dokumentace

- [Používání Nimbry](../../docs/guide.md): čtení, třídění, odkládání, blokování, psaní
- [Klávesové zkratky](../../docs/keys.md)
- [Připojení pošty](../../docs/accounts.md)
- [Soukromí a zabezpečení](../../docs/privacy.md)
- [Asistenti (MCP)](../../docs/assistants.md)
- [Vývoj Nimbry](../../docs/development.md) a [testování](../../docs/testing.md)

## Přispívání

Opravy chyb jsou vítány; u čehokoli většího nejdřív založ diskusi. [CONTRIBUTING.md](../../CONTRIBUTING.md) popisuje, jak projekt spustit a jak vypadá dobrá změna, a [Překlady](../../CONTRIBUTING.md#translations), jak pomoct s překladem. Bezpečnostní problém? Nahlas ho soukromě: viz [SECURITY.md](../../SECURITY.md). Dotazy nebo nápady? Ozvi se nám na [Discordu](https://nimbra.me/discord).

## Licence

[MIT](../../LICENSE)
