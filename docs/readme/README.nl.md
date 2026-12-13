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
    <strong>Nederlands</strong> ·
    <a href="README.md">Meer</a>
  </p>

  <p><strong>Razendsnelle mail. Zonder ballast.</strong></p>

  <p>
    Een native e-mailprogramma voor macOS, Windows en Linux, geschreven in Rust en op de GPU getekend met <a href="https://www.gpui.rs">GPUI</a>.<br />
    Elke actie is één toets, je mail blijft op je computer en er zit niets in waar je niet om hebt gevraagd.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 of nieuwer" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 en 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 of nieuwer" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MIT-licentie" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Functies</a> ·
    <a href="#install">Installeren</a> ·
    <a href="#keys">Toetsen</a> ·
    <a href="#privacy">Privacy</a> ·
    <a href="../../docs/guide.md">Handleiding</a> ·
    <a href="../../CONTRIBUTING.md">Bijdragen</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Het venster van Nimbra: de zijbalk met de gesplitste inbox, postbussen en labels, de lijst met gesprekken en een geopende e-mail." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Functies

- **Snel van nature.** Native Rust, getekend op de GPU, geen Electron. Het opent meteen in je mail.
- **Eén toets voor alles.** `E` klaar, `H` uitstellen, `R` beantwoorden, `/` zoeken, en `⌘K` vindt elke actie.
- **Al je accounts in één inbox.** Gmail, Microsoft, IMAP en JMAP, met één zoekopdracht voor allemaal.
- **Gesplitste inbox.** Primair, Updates, Reclame en Sociaal van Gmail, elk met een eigen teller.
- **Uitstellen en herinneringen,** versturen ongedaan maken en later versturen, op elk account.
- **Je mail blijft op je computer,** versleuteld, en werkt offline.
- **Werkt met je assistent.** Claude, Cursor of elke MCP-app, in de accounts die je toestaat.
- **Licht en donker,** met e-mails die mee donker worden.
- **Spreekt je taal,** dezelfde als je systeem.

[Alles wat het kan](../../docs/guide.md#features)

## Accounts

| Account | Hoe Nimbra verbinding maakt |
| --- | --- |
| Gmail, Google Workspace | IMAP en SMTP met een [appwachtwoord](https://nimbra.me/help/app-passwords#gmail) zolang Google Nimbra beoordeelt; accounts die al eerder met Google zijn ingelogd, houden de Gmail API |
| Outlook.com, Hotmail, Microsoft 365 | IMAP en SMTP, ingelogd met Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, elke JMAP-server | JMAP, met een API-token of het wachtwoord |
| iCloud, Yahoo, Zoho, elke andere | IMAP en SMTP, met het wachtwoord of een appwachtwoord |

Nieuwe mail komt meteen binnen als de server dat ondersteunt (IMAP IDLE, JMAP push), en alleen wat er veranderd is, wordt opgehaald (CONDSTORE). Wachtwoorden en inloggegevens blijven in de sleutelhanger van je systeem. Nog niet ondersteund: POP3, en Exchange-servers via EWS of ActiveSync. In [Je mail koppelen](../../docs/accounts.md) lees je de details.

<a id="install"></a>

## Installeren

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download), of `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 en 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows kan waarschuwen voor een onbekende uitgever: kies **Meer informatie** en daarna **Toch uitvoeren**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 en arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra werkt zichzelf bij op alle drie. Het is nog in alfa: reken op wat ruwe randjes. [Je mail koppelen](../../docs/accounts.md) behandelt Gmail, Microsoft, IMAP en JMAP, in [CHANGELOG.md](../../CHANGELOG.md) staat wat er nieuw is, en [Nimbra ontwikkelen](../../docs/development.md) legt uit hoe je het zelf bouwt.

<a id="keys"></a>

## Toetsen

| Toets | Actie |
| --- | --- |
| `J` / `K` | Volgend / vorig gesprek |
| `E` | Markeer als klaar |
| `H` | Stel uit |
| `R` / `C` | Beantwoord / nieuw bericht |
| `/` | Zoek |
| `⌘K` | Elke actie, door te typen |
| `?` | Alle sneltoetsen |

Elke toets kun je aanpassen in **Instellingen › Sneltoetsen**. De volledige lijst staat in [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Privacy

- **Geen Nimbra-server.** Nimbra praat rechtstreeks met je mailservers.
- **Versleuteld opgeslagen,** met inloggegevens en de sleutel in de sleutelhanger (Windows Referentiebeheer op Windows, de aanmeldsleutelbos op Linux).
- **Afgeschermde e-mail:** geen scripts, niets van buitenaf behalve afbeeldingen, en in de lezer alleen afbeeldingen als je erom vraagt.
- **Assistenten alleen als jij dat wilt.** Standaard uit en alleen lokaal; mail die een assistent leest, gaat naar zijn aanbieder.
- **Alleen anonieme gebruikstellingen:** hoeveel computers Nimbra elke dag openen, met de versie van de app en het systeem. Niets over jou of je mail. Zet het uit in **Instellingen › Privacy en beveiliging**; [`src/usage.rs`](../../src/usage.rs) is alle code.

In [Privacy en beveiliging](../../docs/privacy.md) staat elk detail, ook de telemetriegebeurtenis.

## Documentatie

- [Nimbra gebruiken](../../docs/guide.md): lezen, ordenen, uitstellen, blokkeren, schrijven
- [Sneltoetsen](../../docs/keys.md)
- [Je mail koppelen](../../docs/accounts.md)
- [Privacy en beveiliging](../../docs/privacy.md)
- [Assistenten (MCP)](../../docs/assistants.md)
- [Nimbra ontwikkelen](../../docs/development.md) en [testen](../../docs/testing.md)

## Bijdragen

Bugfixes zijn welkom; begin voor iets groters eerst een discussie. In [CONTRIBUTING.md](../../CONTRIBUTING.md) staat hoe je het draait en hoe een goede wijziging eruitziet, en in [Vertalingen](../../CONTRIBUTING.md#translations) hoe je kunt helpen vertalen. Een beveiligingsprobleem gevonden? Meld het privé: zie [SECURITY.md](../../SECURITY.md). Vragen of ideeën? Praat met ons op [Discord](https://nimbra.me/discord).

## Licentie

[MIT](../../LICENSE)
