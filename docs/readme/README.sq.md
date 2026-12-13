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
    <strong>Shqip</strong> ·
    <a href="README.md">Më shumë</a>
  </p>

  <p><strong>Postë tejet e shpejtë. Asgjë e tepërt.</strong></p>

  <p>
    Një klient vendas email-i për macOS, Windows dhe Linux, i shkruar në Rust dhe i vizatuar në GPU me <a href="https://www.gpui.rs">GPUI</a>.<br />
    Çdo veprim është një tast, posta juaj mbetet në kompjuterin tuaj dhe nuk ka asgjë që nuk e keni kërkuar.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 ose më i ri" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 dhe 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 ose më i ri" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Licenca MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Veçoritë</a> ·
    <a href="#install">Instalimi</a> ·
    <a href="#keys">Tastet</a> ·
    <a href="#privacy">Privatësia</a> ·
    <a href="../../docs/guide.md">Udhëzuesi</a> ·
    <a href="../../CONTRIBUTING.md">Kontributi</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Dritarja e Nimbra-s: shiriti anësor me kutinë hyrëse të ndarë, kutitë postare dhe etiketat, lista e bisedave dhe një email i hapur." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Veçoritë

- **E shpejtë nga natyra.** Rust vendas i vizatuar në GPU, pa Electron. Hapet drejt e te posta juaj.
- **Një tast për gjithçka.** `E` e kryer, `H` shtyj, `R` përgjigju, `/` kërko, dhe `⌘K` gjen çdo veprim.
- **Të gjitha llogaritë në një kuti hyrëse.** Gmail, Microsoft, IMAP dhe JMAP, me një kërkim të vetëm në të gjitha.
- **Kutia hyrëse e ndarë.** Kryesore, Përditësime, Promovime dhe Sociale të Gmail-it, secila me numëruesin e vet.
- **Shtyrje dhe kujtesa,** zhbërje e dërgimit dhe dërgim më vonë, në çdo llogari.
- **Posta juaj mbetet në kompjuterin tuaj,** e enkriptuar, dhe funksionon edhe pa internet.
- **Punon me asistentin tuaj.** Claude, Cursor ose çdo aplikacion MCP, në llogaritë që lejoni.
- **E çelët dhe e errët,** me email-et e errësuara për t’u përshtatur.
- **Flet gjuhën tuaj,** atë të sistemit tuaj.

[Gjithçka që bën](../../docs/guide.md#features)

## Llogaritë

| Llogaria | Si lidhet Nimbra |
| --- | --- |
| Gmail, Google Workspace | IMAP dhe SMTP me një [fjalëkalim aplikacioni](https://nimbra.me/help/app-passwords#gmail) ndërsa Google e shqyrton Nimbra-n; llogaritë që janë futur më parë me Google e mbajnë Gmail API-n |
| Outlook.com, Hotmail, Microsoft 365 | IMAP dhe SMTP, me hyrje përmes Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, çdo server JMAP | JMAP, me një token API ose me fjalëkalimin |
| iCloud, Yahoo, Zoho, çdo tjetër | IMAP dhe SMTP, me fjalëkalimin ose me një fjalëkalim aplikacioni |

Posta e re mbërrin menjëherë kur serveri e mbështet (IMAP IDLE, JMAP push), dhe merret vetëm ajo që ka ndryshuar (CONDSTORE). Fjalëkalimet dhe hyrjet mbeten në unazën e çelësave të sistemit tuaj. Ende pa mbështetje: POP3 dhe serverët Exchange përmes EWS ose ActiveSync. Hollësitë janë te [Lidhja e postës suaj](../../docs/accounts.md).

<a id="install"></a>

## Instalimi

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download), ose `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 dhe 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows mund t’ju paralajmërojë për një botues të panjohur: zgjidhni **Më shumë informacion**, pastaj **Ekzekuto gjithsesi**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 dhe arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra përditësohet vetë në të treja. Është në fazën alfa: prisni disa mangësi. [Lidhja e postës suaj](../../docs/accounts.md) mbulon Gmail, Microsoft, IMAP dhe JMAP, [CHANGELOG.md](../../CHANGELOG.md) tregon çfarë ka të re, dhe [Zhvillimi i Nimbra-s](../../docs/development.md) shpjegon si ta ndërtoni vetë.

<a id="keys"></a>

## Tastet

| Tasti | Veprimi |
| --- | --- |
| `J` / `K` | Biseda tjetër / e mëparshme |
| `E` | Shëno si të kryer |
| `H` | Shtyj |
| `R` / `C` | Përgjigju / mesazh i ri |
| `/` | Kërko |
| `⌘K` | Çdo veprim, duke shkruar |
| `?` | Të gjitha shkurtoret |

Çdo tast mund të ndryshohet te **Preferencat › Shkurtoret**. Lista e plotë është te [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Privatësia

- **Asnjë server i Nimbra-s.** Nimbra flet drejtpërdrejt me serverët e postës suaj.
- **E enkriptuar në disk,** me hyrjet dhe çelësin në Keychain (Menaxheri i kredencialeve në Windows, unaza e çelësave të hyrjes në Linux).
- **Email i mbyllur:** pa skripte, asgjë nga jashtë përveç imazheve, dhe në lexues imazhet vetëm kur i kërkoni.
- **Asistentë vetëm kur e thoni ju.** Joaktivë si parazgjedhje dhe vetëm lokalë; posta që lexon një asistent shkon te ofruesi i tij.
- **Vetëm numërime anonime përdorimi:** sa kompjuterë e hapin Nimbra-n çdo ditë, me versionin e aplikacionit dhe të sistemit. Asgjë për ju apo postën tuaj. Çaktivizojeni te **Preferencat › Privatësia dhe siguria**; [`src/usage.rs`](../../src/usage.rs) është i gjithë kodi.

Çdo hollësi, përfshirë ngjarjen e telemetrisë, gjendet te [Privatësia dhe siguria](../../docs/privacy.md).

## Dokumentacioni

- [Përdorimi i Nimbra-s](../../docs/guide.md): leximi, organizimi, shtyrja, bllokimi, shkrimi
- [Shkurtoret e tastierës](../../docs/keys.md)
- [Lidhja e postës suaj](../../docs/accounts.md)
- [Privatësia dhe siguria](../../docs/privacy.md)
- [Asistentët (MCP)](../../docs/assistants.md)
- [Zhvillimi i Nimbra-s](../../docs/development.md) dhe [testimi](../../docs/testing.md)

## Kontributi

Rregullimet e gabimeve janë të mirëpritura; për diçka më të madhe, nisni fillimisht një diskutim. [CONTRIBUTING.md](../../CONTRIBUTING.md) tregon si ta ekzekutoni dhe si duket një ndryshim i mirë, ndërsa [Përkthimet](../../CONTRIBUTING.md#translations) si të ndihmoni me përkthimin. Gjetët një problem sigurie? Raportojeni privatisht: shihni [SECURITY.md](../../SECURITY.md). Pyetje apo ide? Flisni me ne në [Discord](https://nimbra.me/discord).

## Licenca

[MIT](../../LICENSE)
