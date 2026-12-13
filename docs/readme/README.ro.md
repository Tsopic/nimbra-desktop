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
    <strong>Română</strong> ·
    <a href="README.md">Mai multe</a>
  </p>

  <p><strong>E-mail fulgerător de rapid. Fără balast.</strong></p>

  <p>
    Un client de e-mail nativ pentru macOS, Windows și Linux, scris în Rust și desenat pe GPU cu <a href="https://www.gpui.rs">GPUI</a>.<br />
    Fiecare acțiune este o singură tastă, e-mailurile rămân pe computerul dvs. și nu conține nimic din ce nu ați cerut.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 sau mai nou" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 și 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 sau mai nou" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Licență MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Funcții</a> ·
    <a href="#install">Instalare</a> ·
    <a href="#keys">Taste</a> ·
    <a href="#privacy">Confidențialitate</a> ·
    <a href="../../docs/guide.md">Ghid</a> ·
    <a href="../../CONTRIBUTING.md">Contribuții</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Fereastra Nimbra: bara laterală cu inboxul împărțit, căsuțele poștale și etichetele, lista de conversații și un e-mail deschis." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Funcții

- **Rapid prin natura sa.** Rust nativ desenat pe GPU, fără Electron. Se deschide direct în e-mailurile dvs.
- **O tastă pentru orice.** `E` finalizat, `H` amânare, `R` răspuns, `/` căutare, iar `⌘K` găsește orice acțiune.
- **Toate conturile într-un singur inbox.** Gmail, Microsoft, IMAP și JMAP, cu o singură căutare în toate.
- **Inbox împărțit.** Principale, Noutăți, Promoții și Social din Gmail, fiecare cu propriul contor.
- **Amânare și mementouri,** anularea trimiterii și trimitere mai târziu, pe fiecare cont.
- **E-mailurile rămân pe computerul dvs.,** criptate, și funcționează offline.
- **Funcționează cu asistentul dvs.** Claude, Cursor sau orice aplicație MCP, în conturile pe care le permiteți.
- **Temă luminoasă și întunecată,** cu e-mailurile întunecate pe măsură.
- **Vorbește limba dvs.,** după cea a sistemului.

[Tot ce poate face](../../docs/guide.md#features)

## Conturi

| Cont | Cum se conectează Nimbra |
| --- | --- |
| Gmail, Google Workspace | IMAP și SMTP cu o [parolă de aplicație](https://nimbra.me/help/app-passwords#gmail) cât timp Google verifică Nimbra; conturile conectate anterior cu Google păstrează Gmail API |
| Outlook.com, Hotmail, Microsoft 365 | IMAP și SMTP, cu autentificare Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, orice server JMAP | JMAP, cu un token API sau cu parola |
| iCloud, Yahoo, Zoho, oricare altul | IMAP și SMTP, cu parola sau cu o parolă de aplicație |

E-mailurile noi sosesc imediat acolo unde serverul permite (IMAP IDLE, JMAP push) și se descarcă doar ce s-a schimbat (CONDSTORE). Parolele și datele de conectare rămân în portcheiul sistemului dvs. Încă nu sunt acceptate: POP3 și serverele Exchange prin EWS sau ActiveSync. Detaliile sunt în [Conectarea e-mailului](../../docs/accounts.md).

<a id="install"></a>

## Instalare

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download) sau `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 și 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows poate avertiza despre un editor necunoscut: alegeți **Mai multe informații**, apoi **Rulare oricum**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 și arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra se actualizează singură pe toate cele trei sisteme. Este în versiune alfa: așteptați-vă la imperfecțiuni. [Conectarea e-mailului](../../docs/accounts.md) acoperă Gmail, Microsoft, IMAP și JMAP, [CHANGELOG.md](../../CHANGELOG.md) conține noutățile, iar [Dezvoltarea Nimbra](../../docs/development.md) explică cum o puteți compila.

<a id="keys"></a>

## Taste

| Tastă | Acțiune |
| --- | --- |
| `J` / `K` | Conversația următoare / anterioară |
| `E` | Marchează ca finalizat |
| `H` | Amână |
| `R` / `C` | Răspunde / mesaj nou |
| `/` | Căutare |
| `⌘K` | Orice acțiune, tastând |
| `?` | Toate scurtăturile |

Orice tastă poate fi schimbată în **Setări › Scurtături**. Lista completă este în [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Confidențialitate

- **Niciun server Nimbra.** Nimbra comunică direct cu serverele dvs. de e-mail.
- **Criptat pe disc,** cu datele de conectare și cheia în portchei (în Managerul de acreditări pe Windows, în inelul de chei de autentificare pe Linux).
- **E-mailuri izolate:** fără scripturi, nimic de la distanță în afară de imagini, iar în cititor imaginile apar doar când le cereți.
- **Asistenți doar când vreți dvs.** Dezactivați implicit și doar locali; e-mailurile citite de un asistent ajung la furnizorul acestuia.
- **Doar numărători anonime de utilizare:** câte computere deschid Nimbra în fiecare zi, cu versiunea aplicației și a sistemului. Nimic despre dvs. sau despre e-mailurile dvs. Le puteți dezactiva în **Setări › Confidențialitate și securitate**; [`src/usage.rs`](../../src/usage.rs) conține tot codul.

[Confidențialitate și securitate](../../docs/privacy.md) are toate detaliile, inclusiv evenimentul de telemetrie.

## Documentație

- [Utilizarea Nimbra](../../docs/guide.md): citire, organizare, amânare, blocare, scriere
- [Scurtături de tastatură](../../docs/keys.md)
- [Conectarea e-mailului](../../docs/accounts.md)
- [Confidențialitate și securitate](../../docs/privacy.md)
- [Asistenți (MCP)](../../docs/assistants.md)
- [Dezvoltarea Nimbra](../../docs/development.md) și [testarea](../../docs/testing.md)

## Contribuții

Corecturile de erori sunt binevenite; pentru orice mai mare, începeți mai întâi o discuție. [CONTRIBUTING.md](../../CONTRIBUTING.md) explică cum se rulează și cum arată o schimbare bună, iar [Traduceri](../../CONTRIBUTING.md#translations), cum puteți ajuta la traducere. Ați găsit o problemă de securitate? Raportați-o în privat: vedeți [SECURITY.md](../../SECURITY.md). Întrebări sau idei? Vorbiți cu noi pe [Discord](https://nimbra.me/discord).

## Licență

[MIT](../../LICENSE)
