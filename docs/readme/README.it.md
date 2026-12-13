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
    <strong>Italiano</strong> ·
    <a href="README.md">Altre</a>
  </p>

  <p><strong>Posta velocissima. Niente zavorra.</strong></p>

  <p>
    Un client di posta nativo per macOS, Windows e Linux, scritto in Rust e disegnato sulla GPU con <a href="https://www.gpui.rs">GPUI</a>.<br />
    Ogni azione è un tasto, la tua posta resta sul tuo computer e non c’è nulla che tu non abbia chiesto.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 o successivo" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 e 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 o successivo" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Licenza MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Funzioni</a> ·
    <a href="#install">Installazione</a> ·
    <a href="#keys">Tasti</a> ·
    <a href="#privacy">Privacy</a> ·
    <a href="../../docs/guide.md">Guida</a> ·
    <a href="../../CONTRIBUTING.md">Contribuire</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="La finestra di Nimbra: la barra laterale con la posta in arrivo divisa, le caselle e le etichette, l’elenco delle conversazioni e un’email aperta." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Funzioni

- **Veloce per natura.** Rust nativo disegnato sulla GPU, niente Electron. Si apre direttamente sulla tua posta.
- **Un tasto per tutto.** `E` fatto, `H` posticipa, `R` rispondi, `/` cerca, e `⌘K` trova qualsiasi azione.
- **Tutti gli account in un’unica casella.** Gmail, Microsoft, IMAP e JMAP, con un’unica ricerca su tutti.
- **Posta in arrivo divisa.** Principale, Aggiornamenti, Promozioni e Social di Gmail, ognuna con il proprio conteggio.
- **Posticipa e promemoria,** annulla invio e invia più tardi, su ogni account.
- **La tua posta resta sul tuo computer,** cifrata, e funziona offline.
- **Funziona con il tuo assistente.** Claude, Cursor o qualsiasi app MCP, negli account che autorizzi.
- **Chiaro e scuro,** con le email scurite di conseguenza.
- **Parla la tua lingua,** quella del tuo sistema.

[Tutto ciò che fa](../../docs/guide.md#features)

## Account

| Account | Come si collega Nimbra |
| --- | --- |
| Gmail, Google Workspace | IMAP e SMTP con una [password per le app](https://nimbra.me/help/app-passwords#gmail) mentre Google esamina Nimbra; gli account che hanno già effettuato l’accesso con Google mantengono l’API di Gmail |
| Outlook.com, Hotmail, Microsoft 365 | IMAP e SMTP, con accesso tramite Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, qualsiasi server JMAP | JMAP, con un token API o la password |
| iCloud, Yahoo, Zoho, qualsiasi altro | IMAP e SMTP, con la password o una password per le app |

La nuova posta arriva subito dove il server lo supporta (IMAP IDLE, JMAP push), e viene scaricato solo ciò che è cambiato (CONDSTORE). Password e accessi restano nel portachiavi del tuo sistema. Non ancora supportati: POP3 e i server Exchange tramite EWS o ActiveSync. [Collegare la tua posta](../../docs/accounts.md) ha tutti i dettagli.

<a id="install"></a>

## Installazione

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download), oppure `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 e 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows potrebbe avvisare di un autore sconosciuto: scegli **Ulteriori informazioni**, poi **Esegui comunque**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 e arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra si aggiorna da solo su tutti e tre. È in fase alpha: aspettati qualche spigolo. [Collegare la tua posta](../../docs/accounts.md) copre Gmail, Microsoft, IMAP e JMAP, [CHANGELOG.md](../../CHANGELOG.md) riporta le novità e [Sviluppare Nimbra](../../docs/development.md) spiega come compilarlo da te.

<a id="keys"></a>

## Tasti

| Tasto | Azione |
| --- | --- |
| `J` / `K` | Conversazione successiva / precedente |
| `E` | Segna come fatto |
| `H` | Posticipa |
| `R` / `C` | Rispondi / nuovo messaggio |
| `/` | Cerca |
| `⌘K` | Qualsiasi azione, digitandola |
| `?` | Tutte le scorciatoie |

Ogni tasto si può cambiare in **Impostazioni › Scorciatoie**. L’elenco completo è in [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Privacy

- **Nessun server di Nimbra.** Nimbra parla direttamente con i tuoi server di posta.
- **Cifrata a riposo,** con gli accessi e la chiave nel Portachiavi (in Gestione credenziali su Windows, nel portachiavi di accesso su Linux).
- **Email blindate:** niente script, nulla di remoto tranne le immagini e, nel lettore, immagini solo quando lo chiedi.
- **Assistenti solo quando lo dici tu.** Disattivati di default e solo in locale; la posta che un assistente legge va al suo fornitore.
- **Solo conteggi d’uso anonimi:** quanti computer aprono Nimbra ogni giorno, con la versione dell’app e del sistema. Niente su di te o sulla tua posta. Disattivali in **Impostazioni › Privacy e sicurezza**; [`src/usage.rs`](../../src/usage.rs) è tutto il codice.

[Privacy e sicurezza](../../docs/privacy.md) ha ogni dettaglio, compreso l’evento di telemetria.

## Documentazione

- [Usare Nimbra](../../docs/guide.md): leggere, organizzare, posticipare, bloccare, scrivere
- [Scorciatoie da tastiera](../../docs/keys.md)
- [Collegare la tua posta](../../docs/accounts.md)
- [Privacy e sicurezza](../../docs/privacy.md)
- [Assistenti (MCP)](../../docs/assistants.md)
- [Sviluppare Nimbra](../../docs/development.md) e [test](../../docs/testing.md)

## Contribuire

Le correzioni di bug sono benvenute; per qualcosa di più grande, apri prima una discussione. [CONTRIBUTING.md](../../CONTRIBUTING.md) spiega come avviarlo e com’è una buona modifica, e [Traduzioni](../../CONTRIBUTING.md#translations) come aiutare a tradurre. Hai trovato un problema di sicurezza? Segnalalo in privato: vedi [SECURITY.md](../../SECURITY.md). Domande o idee? Parlaci su [Discord](https://nimbra.me/discord).

## Licenza

[MIT](../../LICENSE)
