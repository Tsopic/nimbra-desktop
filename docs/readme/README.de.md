<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/icon-dark.png" />
    <img src="../../.github/assets/icon-light.png" alt="Nimbra" width="128" height="128" />
  </picture>

  <h1>Nimbra</h1>

  <p>
    <a href="../../README.md">English</a> ·
    <a href="README.es.md">Español</a> ·
    <strong>Deutsch</strong> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.pt-BR.md">Português (Brasil)</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <a href="README.md">Mehr</a>
  </p>

  <p><strong>Rasend schnelle E-Mail. Kein Ballast.</strong></p>

  <p>
    Ein nativer E-Mail-Client für macOS, Windows und Linux, in Rust geschrieben und mit <a href="https://www.gpui.rs">GPUI</a> auf der GPU gezeichnet.<br />
    Jede Aktion ist eine Taste, deine E-Mails bleiben auf deinem Computer, und nichts darin hast du nicht selbst gewollt.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 oder neuer" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 und 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 oder neuer" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MIT-Lizenz" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Funktionen</a> ·
    <a href="#install">Installation</a> ·
    <a href="#keys">Tasten</a> ·
    <a href="#privacy">Datenschutz</a> ·
    <a href="../../docs/guide.md">Anleitung</a> ·
    <a href="../../CONTRIBUTING.md">Mitwirken</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Das Fenster von Nimbra: die Seitenleiste mit dem geteilten Posteingang, den Postfächern und Labels, die Konversationsliste und eine geöffnete E-Mail." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Funktionen

- **Von Natur aus schnell.** Natives Rust, auf der GPU gezeichnet, kein Electron. Es öffnet sich direkt mit deinen E-Mails.
- **Eine Taste für alles.** `E` erledigt, `H` zurückstellen, `R` antworten, `/` suchen, und `⌘K` findet jede Aktion.
- **Alle Konten in einem Posteingang.** Gmail, Microsoft, IMAP und JMAP, mit einer Suche über alle hinweg.
- **Geteilter Posteingang.** Allgemein, Benachrichtigungen, Werbung und Soziale Netzwerke von Gmail, jeweils mit eigener Anzahl.
- **Zurückstellen und Erinnerungen,** Senden widerrufen und später senden, bei jedem Konto.
- **Deine E-Mails bleiben auf deinem Computer,** verschlüsselt, und funktionieren offline.
- **Arbeitet mit deinem Assistenten.** Claude, Cursor oder jede MCP-App, in den Konten, die du freigibst.
- **Hell und dunkel,** mit passend abgedunkelten E-Mails.
- **Spricht deine Sprache,** die deines Systems.

[Alles, was es kann](../../docs/guide.md#features)

## Konten

| Konto | So verbindet sich Nimbra |
| --- | --- |
| Gmail, Google Workspace | IMAP und SMTP mit einem [App-Passwort](https://nimbra.me/help/app-passwords#gmail), solange Google Nimbra prüft; Konten, die schon mit Google angemeldet wurden, behalten die Gmail-API |
| Outlook.com, Hotmail, Microsoft 365 | IMAP und SMTP, angemeldet mit Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, jeder JMAP-Server | JMAP, mit einem API-Token oder dem Passwort |
| iCloud, Yahoo, Zoho, alle anderen | IMAP und SMTP, mit dem Passwort oder einem App-Passwort |

Neue E-Mails kommen sofort an, wo der Server es unterstützt (IMAP IDLE, JMAP Push), und geladen wird nur, was sich geändert hat (CONDSTORE). Passwörter und Anmeldungen bleiben im Schlüsselbund deines Systems. Noch nicht unterstützt: POP3 sowie Exchange-Server über EWS oder ActiveSync. Details stehen in [Deine E-Mails verbinden](../../docs/accounts.md).

<a id="install"></a>

## Installation

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download), oder `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 und 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows warnt eventuell vor einem unbekannten Herausgeber: Wähle **Weitere Informationen**, dann **Trotzdem ausführen**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 und arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra aktualisiert sich auf allen drei Systemen selbst. Es ist in der Alpha-Phase: Rechne mit Ecken und Kanten. [Deine E-Mails verbinden](../../docs/accounts.md) erklärt Gmail, Microsoft, IMAP und JMAP, in [CHANGELOG.md](../../CHANGELOG.md) steht, was neu ist, und [Nimbra entwickeln](../../docs/development.md) zeigt, wie du es selbst baust.

<a id="keys"></a>

## Tasten

| Taste | Aktion |
| --- | --- |
| `J` / `K` | Nächste / vorherige Konversation |
| `E` | Als erledigt markieren |
| `H` | Zurückstellen |
| `R` / `C` | Antworten / neue E-Mail |
| `/` | Suchen |
| `⌘K` | Jede Aktion, per Eingabe |
| `?` | Alle Kurzbefehle |

Jede Taste lässt sich unter **Einstellungen › Kurzbefehle** ändern. Die vollständige Liste steht in [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Datenschutz

- **Kein Nimbra-Server.** Nimbra spricht direkt mit deinen Mailservern.
- **Verschlüsselt gespeichert,** mit Anmeldungen und Schlüssel im Schlüsselbund (unter Windows in der Anmeldeinformationsverwaltung, unter Linux im Anmelde-Schlüsselbund).
- **Abgeschottete E-Mails:** keine Skripte, nichts Externes außer Bildern, und in der Leseansicht Bilder nur, wenn du sie anforderst.
- **Assistenten nur, wenn du es willst.** Standardmäßig aus und nur lokal; E-Mails, die ein Assistent liest, gehen an seinen Anbieter.
- **Nur anonyme Nutzungszahlen:** wie viele Computer Nimbra pro Tag öffnen, mit App- und Systemversion. Nichts über dich oder deine E-Mails. Abschalten kannst du das unter **Einstellungen › Datenschutz & Sicherheit**; [`src/usage.rs`](../../src/usage.rs) ist der gesamte Code dafür.

[Datenschutz und Sicherheit](../../docs/privacy.md) enthält alle Details, auch das Telemetrie-Ereignis.

## Dokumentation

- [Nimbra verwenden](../../docs/guide.md): lesen, ordnen, zurückstellen, blockieren, schreiben
- [Tastaturkurzbefehle](../../docs/keys.md)
- [Deine E-Mails verbinden](../../docs/accounts.md)
- [Datenschutz und Sicherheit](../../docs/privacy.md)
- [Assistenten (MCP)](../../docs/assistants.md)
- [Nimbra entwickeln](../../docs/development.md) und [testen](../../docs/testing.md)

## Mitwirken

Fehlerkorrekturen sind willkommen; für alles Größere starte zuerst eine Diskussion. [CONTRIBUTING.md](../../CONTRIBUTING.md) erklärt, wie du es startest und wie eine gute Änderung aussieht, und [Übersetzungen](../../CONTRIBUTING.md#translations), wie du beim Übersetzen hilfst. Ein Sicherheitsproblem gefunden? Melde es vertraulich: siehe [SECURITY.md](../../SECURITY.md). Fragen oder Ideen? Sprich mit uns auf [Discord](https://nimbra.me/discord).

## Lizenz

[MIT](../../LICENSE)
