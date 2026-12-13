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
    <strong>Dansk</strong> ·
    <a href="README.md">Flere</a>
  </p>

  <p><strong>Lynhurtig mail. Uden fyld.</strong></p>

  <p>
    En native mailklient til macOS, Windows og Linux, skrevet i Rust og tegnet på GPU’en med <a href="https://www.gpui.rs">GPUI</a>.<br />
    Hver handling er én tast, din mail bliver på din computer, og der er intet i den, du ikke har bedt om.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 eller nyere" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 og 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 eller nyere" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MIT-licens" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Funktioner</a> ·
    <a href="#install">Installation</a> ·
    <a href="#keys">Taster</a> ·
    <a href="#privacy">Privatliv</a> ·
    <a href="../../docs/guide.md">Vejledning</a> ·
    <a href="../../CONTRIBUTING.md">Bidrag</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Nimbras vindue: sidepanelet med den opdelte indbakke, postkasser og etiketter, listen over tråde og en åben mail." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Funktioner

- **Hurtig af natur.** Native Rust tegnet på GPU’en, ingen Electron. Den åbner direkte i din mail.
- **Én tast til alt.** `E` færdig, `H` udsæt, `R` svar, `/` søg, og `⌘K` finder enhver handling.
- **Alle konti i én indbakke.** Gmail, Microsoft, IMAP og JMAP, med én søgning på tværs af dem alle.
- **Opdelt indbakke.** Gmails Primær, Opdateringer, Kampagner og Socialt, hver med sit eget antal.
- **Udsæt og påmindelser,** fortryd afsendelse og send senere, på alle konti.
- **Din mail bliver på din computer,** krypteret, og virker offline.
- **Virker med din assistent.** Claude, Cursor eller enhver MCP-app, i de konti, du giver lov til.
- **Lys og mørk,** med mails, der bliver gjort mørke, så de passer.
- **Taler dit sprog,** det samme som dit system.

[Alt, hvad den kan](../../docs/guide.md#features)

## Konti

| Konto | Sådan forbinder Nimbra |
| --- | --- |
| Gmail, Google Workspace | IMAP og SMTP med en [app-adgangskode](https://nimbra.me/help/app-passwords#gmail), mens Google gennemgår Nimbra; konti, der tidligere har logget ind med Google, beholder Gmail API’et |
| Outlook.com, Hotmail, Microsoft 365 | IMAP og SMTP, logget ind med Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, enhver JMAP-server | JMAP, med et API-token eller adgangskoden |
| iCloud, Yahoo, Zoho, alle andre | IMAP og SMTP, med adgangskoden eller en app-adgangskode |

Ny mail kommer med det samme, hvor serveren understøtter det (IMAP IDLE, JMAP push), og kun det, der er ændret, bliver hentet (CONDSTORE). Adgangskoder og logins bliver i dit systems nøglering. Endnu ikke understøttet: POP3 og Exchange-servere via EWS eller ActiveSync. Detaljerne står i [Forbind din mail](../../docs/accounts.md).

<a id="install"></a>

## Installation

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download) eller `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 og 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows advarer måske om en ukendt udgiver: vælg **Flere oplysninger** og derefter **Kør alligevel**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 og arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra opdaterer sig selv på alle tre. Den er i alfa: regn med lidt skarpe kanter. [Forbind din mail](../../docs/accounts.md) dækker Gmail, Microsoft, IMAP og JMAP, [CHANGELOG.md](../../CHANGELOG.md) viser, hvad der er nyt, og [Udvikling af Nimbra](../../docs/development.md) forklarer, hvordan du selv bygger den.

<a id="keys"></a>

## Taster

| Tast | Handling |
| --- | --- |
| `J` / `K` | Næste / forrige tråd |
| `E` | Marker som færdig |
| `H` | Udsæt |
| `R` / `C` | Svar / ny besked |
| `/` | Søg |
| `⌘K` | Enhver handling, ved at skrive |
| `?` | Alle genveje |

Alle taster kan ændres under **Indstillinger › Genveje**. Hele listen står i [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Privatliv

- **Ingen Nimbra-server.** Nimbra taler direkte med dine mailservere.
- **Krypteret på disken,** med logins og nøglen i nøgleringen (Windows Legitimationsstyring på Windows, login-nøgleringen på Linux).
- **Låst mail:** ingen scripts, intet eksternt ud over billeder, og i læsevisningen kun billeder, når du beder om det.
- **Assistenter kun, når du siger til.** Slået fra som standard og kun lokalt; mail, som en assistent læser, går til dens udbyder.
- **Kun anonyme brugstal:** hvor mange computere der åbner Nimbra hver dag, med app- og systemversion. Intet om dig eller din mail. Slå det fra under **Indstillinger › Anonymitet og sikkerhed**; [`src/usage.rs`](../../src/usage.rs) er al koden.

Alle detaljer, også telemetrihændelsen, står i [Privatliv og sikkerhed](../../docs/privacy.md).

## Dokumentation

- [Brug af Nimbra](../../docs/guide.md): læsning, organisering, udsættelse, blokering, skrivning
- [Tastaturgenveje](../../docs/keys.md)
- [Forbind din mail](../../docs/accounts.md)
- [Privatliv og sikkerhed](../../docs/privacy.md)
- [Assistenter (MCP)](../../docs/assistants.md)
- [Udvikling af Nimbra](../../docs/development.md) og [test](../../docs/testing.md)

## Bidrag

Fejlrettelser er velkomne; vil du lave noget større, så start en diskussion først. [CONTRIBUTING.md](../../CONTRIBUTING.md) fortæller, hvordan du kører den, og hvordan en god ændring ser ud, og [Oversættelser](../../CONTRIBUTING.md#translations), hvordan du kan hjælpe med at oversætte. Har du fundet et sikkerhedsproblem? Rapportér det privat: se [SECURITY.md](../../SECURITY.md). Spørgsmål eller idéer? Snak med os på [Discord](https://nimbra.me/discord).

## Licens

[MIT](../../LICENSE)
