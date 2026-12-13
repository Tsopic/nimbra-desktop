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
    <strong>Magyar</strong> ·
    <a href="README.md">Továbbiak</a>
  </p>

  <p><strong>Villámgyors levelezés. Felesleg nélkül.</strong></p>

  <p>
    Natív levelezőprogram macOS-re, Windowsra és Linuxra, Rustban írva, a GPU-n rajzolva, a <a href="https://www.gpui.rs">GPUI</a> segítségével.<br />
    Minden művelet egyetlen billentyű, a levelei a számítógépén maradnak, és nincs benne semmi, amit nem kért.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 vagy újabb" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 és 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 vagy újabb" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MIT-licenc" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Funkciók</a> ·
    <a href="#install">Telepítés</a> ·
    <a href="#keys">Billentyűk</a> ·
    <a href="#privacy">Adatvédelem</a> ·
    <a href="../../docs/guide.md">Útmutató</a> ·
    <a href="../../CONTRIBUTING.md">Közreműködés</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="A Nimbra ablaka: az oldalsáv a felosztott bejövővel, a postafiókokkal és a címkékkel, a szálak listája és egy megnyitott e-mail." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Funkciók

- **Természeténél fogva gyors.** Natív Rust a GPU-n rajzolva, Electron nélkül. Rögtön a leveleivel nyílik meg.
- **Egy billentyű mindenre.** `E` kész, `H` halasztás, `R` válasz, `/` keresés, a `⌘K` pedig bármely műveletet megtalálja.
- **Minden fiók egy postafiókban.** Gmail, Microsoft, IMAP és JMAP, egyetlen kereséssel mindegyikben.
- **Felosztott bejövő.** A Gmail Elsődleges, Frissítések, Promóciók és Közösségi lapja, mindegyik saját számlálóval.
- **Halasztás és emlékeztetők,** küldés visszavonása és küldés később, minden fióknál.
- **A levelei a számítógépén maradnak,** titkosítva, és offline is elérhetők.
- **Együttműködik az asszisztensével.** A Claude, a Cursor vagy bármely MCP-alkalmazás, az Ön által engedélyezett fiókokban.
- **Világos és sötét,** a levelek is ehhez igazodva sötétednek.
- **Az Ön nyelvén beszél,** a rendszeréhez igazodva.

[Minden, amire képes](../../docs/guide.md#features)

## Fiókok

| Fiók | Hogyan kapcsolódik a Nimbra |
| --- | --- |
| Gmail, Google Workspace | IMAP és SMTP [alkalmazásjelszóval](https://nimbra.me/help/app-passwords#gmail), amíg a Google ellenőrzi a Nimbrát; a korábban Google-fiókkal bejelentkezett fiókok továbbra is a Gmail API-t használják |
| Outlook.com, Hotmail, Microsoft 365 | IMAP és SMTP, Microsoft-bejelentkezéssel (OAuth, XOAUTH2) |
| Fastmail, Stalwart, bármely JMAP-szerver | JMAP, API-tokennel vagy jelszóval |
| iCloud, Yahoo, Zoho, bármely más | IMAP és SMTP, jelszóval vagy alkalmazásjelszóval |

Az új levelek azonnal megérkeznek, ahol a szerver támogatja (IMAP IDLE, JMAP push), és csak a változások töltődnek le (CONDSTORE). A jelszavak és a bejelentkezések a rendszere kulcskarikájában maradnak. Még nem támogatott: a POP3, valamint az Exchange-szerverek EWS-en vagy ActiveSyncen keresztül. A részleteket [A levelezés csatlakoztatása](../../docs/accounts.md) írja le.

<a id="install"></a>

## Telepítés

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download) vagy `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 és 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). A Windows figyelmeztethet ismeretlen közzétevőre: válassza a **További információ**, majd a **Futtatás mindenképp** lehetőséget.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 és arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

A Nimbra mindhárom rendszeren magától frissül. Alfa állapotban van: számítson egyenetlenségekre. [A levelezés csatlakoztatása](../../docs/accounts.md) a Gmailt, a Microsoftot, az IMAP-ot és a JMAP-ot tárgyalja, a [CHANGELOG.md](../../CHANGELOG.md) az újdonságokat sorolja fel, [A Nimbra fejlesztése](../../docs/development.md) pedig azt, hogyan építheti meg saját maga.

<a id="keys"></a>

## Billentyűk

| Billentyű | Művelet |
| --- | --- |
| `J` / `K` | Következő / előző szál |
| `E` | Késznek jelölés |
| `H` | Halasztás |
| `R` / `C` | Válasz / új üzenet |
| `/` | Keresés |
| `⌘K` | Bármely művelet, begépelve |
| `?` | Az összes billentyűparancs |

Minden billentyű módosítható a **Beállítások › Billentyűparancsok** alatt. A teljes lista a [docs/keys.md](../../docs/keys.md) fájlban található.

<a id="privacy"></a>

## Adatvédelem

- **Nincs Nimbra-szerver.** A Nimbra közvetlenül az Ön levelezőszervereivel kommunikál.
- **Titkosított tárolás,** a bejelentkezésekkel és a kulccsal a kulcskarikában (Windowson a Hitelesítőadat-kezelőben, Linuxon a bejelentkezési kulcstartóban).
- **Lezárt e-mailek:** nincsenek szkriptek, a képeken kívül semmi sem töltődik be távolról, az olvasóban pedig a képek is csak kérésre.
- **Asszisztensek csak az Ön szavára.** Alapból kikapcsolva, csak helyben; az asszisztens által olvasott levelek a szolgáltatójához kerülnek.
- **Csak névtelen használati számok:** hány számítógép nyitja meg naponta a Nimbrát, az alkalmazás és a rendszer verziójával. Semmi Önről vagy a leveleiről. Kikapcsolhatja a **Beállítások › Adatvédelem és biztonság** alatt; a [`src/usage.rs`](../../src/usage.rs) a teljes kód.

Minden részletet, a telemetriai eseményt is, az [Adatvédelem és biztonság](../../docs/privacy.md) tartalmaz.

## Dokumentáció

- [A Nimbra használata](../../docs/guide.md): olvasás, rendszerezés, halasztás, letiltás, írás
- [Billentyűparancsok](../../docs/keys.md)
- [A levelezés csatlakoztatása](../../docs/accounts.md)
- [Adatvédelem és biztonság](../../docs/privacy.md)
- [Asszisztensek (MCP)](../../docs/assistants.md)
- [A Nimbra fejlesztése](../../docs/development.md) és [tesztelése](../../docs/testing.md)

## Közreműködés

A hibajavításokat szívesen fogadjuk; bármi nagyobb előtt először indítson beszélgetést. A [CONTRIBUTING.md](../../CONTRIBUTING.md) leírja, hogyan futtathatja, és milyen a jó változtatás, a [Fordítások](../../CONTRIBUTING.md#translations) pedig azt, hogyan segíthet a fordításban. Biztonsági problémát talált? Jelentse bizalmasan: lásd [SECURITY.md](../../SECURITY.md). Kérdése vagy ötlete van? Beszélgessen velünk a [Discordon](https://nimbra.me/discord).

## Licenc

[MIT](../../LICENSE)
