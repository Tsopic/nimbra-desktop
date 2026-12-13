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
    <strong>Svenska</strong> ·
    <a href="README.md">Fler</a>
  </p>

  <p><strong>Blixtsnabb e-post. Inget onödigt.</strong></p>

  <p>
    En inbyggd e-postklient för macOS, Windows och Linux, skriven i Rust och ritad på GPU:n med <a href="https://www.gpui.rs">GPUI</a>.<br />
    Varje åtgärd är en tangent, din e-post stannar på din dator och det finns inget i den som du inte har bett om.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 eller senare" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 och 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 eller senare" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MIT-licens" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Funktioner</a> ·
    <a href="#install">Installera</a> ·
    <a href="#keys">Tangenter</a> ·
    <a href="#privacy">Integritet</a> ·
    <a href="../../docs/guide.md">Guide</a> ·
    <a href="../../CONTRIBUTING.md">Bidra</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Nimbras fönster: sidofältet med den delade inkorgen, brevlådor och etiketter, trådlistan och ett öppet mejl." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Funktioner

- **Snabb av naturen.** Inbyggd Rust ritad på GPU:n, ingen Electron. Den öppnar direkt i din e-post.
- **En tangent för allt.** `E` klar, `H` snooza, `R` svara, `/` sök, och `⌘K` hittar vilken åtgärd som helst.
- **Alla konton i en inkorg.** Gmail, Microsoft, IMAP och JMAP, med en sökning över alla.
- **Delad inkorg.** Gmails Primärt, Uppdateringar, Kampanjer och Socialt, var och en med sin egen räknare.
- **Snooza och påminnelser,** ångra skicka och skicka senare, på alla konton.
- **Din e-post stannar på din dator,** krypterad, och fungerar offline.
- **Fungerar med din assistent.** Claude, Cursor eller valfri MCP-app, i de konton du tillåter.
- **Ljust och mörkt,** med mejl som mörkas för att passa.
- **Talar ditt språk,** samma som systemets.

[Allt den kan](../../docs/guide.md#features)

## Konton

| Konto | Så ansluter Nimbra |
| --- | --- |
| Gmail, Google Workspace | IMAP och SMTP med ett [applösenord](https://nimbra.me/help/app-passwords#gmail) medan Google granskar Nimbra; konton som redan har loggat in med Google behåller Gmail API:et |
| Outlook.com, Hotmail, Microsoft 365 | IMAP och SMTP, inloggad med Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, alla JMAP-servrar | JMAP, med en API-token eller lösenordet |
| iCloud, Yahoo, Zoho, alla andra | IMAP och SMTP, med lösenordet eller ett applösenord |

Ny e-post kommer direkt där servern stöder det (IMAP IDLE, JMAP push), och bara det som har ändrats hämtas (CONDSTORE). Lösenord och inloggningar stannar i systemets nyckelring. Stöds inte än: POP3, och Exchange-servrar via EWS eller ActiveSync. Detaljerna finns i [Anslut din e-post](../../docs/accounts.md).

<a id="install"></a>

## Installera

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download), eller `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 och 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows kan varna för en okänd utgivare: välj **Mer information** och sedan **Kör ändå**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 och arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra uppdaterar sig själv på alla tre. Den är i alfa: räkna med skavanker. [Anslut din e-post](../../docs/accounts.md) täcker Gmail, Microsoft, IMAP och JMAP, i [CHANGELOG.md](../../CHANGELOG.md) står det som är nytt, och [Utveckla Nimbra](../../docs/development.md) visar hur du bygger den själv.

<a id="keys"></a>

## Tangenter

| Tangent | Åtgärd |
| --- | --- |
| `J` / `K` | Nästa/föregående tråd |
| `E` | Markera som klar |
| `H` | Snooza |
| `R` / `C` | Svara / nytt meddelande |
| `/` | Sök |
| `⌘K` | Vilken åtgärd som helst, genom att skriva |
| `?` | Alla kortkommandon |

Alla tangenter kan ändras i **Inställningar › Kortkommandon**. Hela listan finns i [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Integritet

- **Ingen Nimbra-server.** Nimbra pratar direkt med dina e-postservrar.
- **Krypterad på disk,** med inloggningar och nyckeln i nyckelringen (Autentiseringshanteraren i Windows, inloggningsnyckelringen i Linux).
- **Låst e-post:** inga skript, inget från nätet utom bilder, och i läsläget bara bilder när du ber om det.
- **Assistenter bara när du säger till.** Avstängt som standard och bara lokalt; e-post som en assistent läser går till dess leverantör.
- **Bara anonym användningsstatistik:** hur många datorer som öppnar Nimbra varje dag, med app- och systemversion. Inget om dig eller din e-post. Stäng av den i **Inställningar › Integritet och säkerhet**; [`src/usage.rs`](../../src/usage.rs) är all kod.

Alla detaljer, även telemetrihändelsen, finns i [Integritet och säkerhet](../../docs/privacy.md).

## Dokumentation

- [Använda Nimbra](../../docs/guide.md): läsa, organisera, snooza, blockera, skriva
- [Kortkommandon](../../docs/keys.md)
- [Anslut din e-post](../../docs/accounts.md)
- [Integritet och säkerhet](../../docs/privacy.md)
- [Assistenter (MCP)](../../docs/assistants.md)
- [Utveckla Nimbra](../../docs/development.md) och [testa](../../docs/testing.md)

## Bidra

Buggfixar är välkomna; för något större, starta en diskussion först. I [CONTRIBUTING.md](../../CONTRIBUTING.md) står hur du kör den och hur en bra ändring ser ut, och i [Översättningar](../../CONTRIBUTING.md#translations) hur du kan hjälpa till att översätta. Hittat ett säkerhetsproblem? Rapportera det privat: se [SECURITY.md](../../SECURITY.md). Frågor eller idéer? Prata med oss på [Discord](https://nimbra.me/discord).

## Licens

[MIT](../../LICENSE)
