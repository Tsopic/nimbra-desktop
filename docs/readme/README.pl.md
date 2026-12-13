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
    <strong>Polski</strong> ·
    <a href="README.md">Więcej</a>
  </p>

  <p><strong>Błyskawiczna poczta. Bez zbędnego balastu.</strong></p>

  <p>
    Natywny klient poczty dla macOS, Windows i Linuksa, napisany w Rust i rysowany na GPU za pomocą <a href="https://www.gpui.rs">GPUI</a>.<br />
    Każda akcja to jeden klawisz, twoja poczta zostaje na twoim komputerze i znajdziesz w nim tylko to, czego potrzebujesz.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 lub nowszy" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 i 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 lub nowszy" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Licencja MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Funkcje</a> ·
    <a href="#install">Instalacja</a> ·
    <a href="#keys">Klawisze</a> ·
    <a href="#privacy">Prywatność</a> ·
    <a href="../../docs/guide.md">Przewodnik</a> ·
    <a href="../../CONTRIBUTING.md">Współtworzenie</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Okno Nimbry: pasek boczny z podzieloną skrzynką, skrzynkami i etykietami, lista wątków i otwarty e-mail." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Funkcje

- **Szybka z natury.** Natywny Rust rysowany na GPU, bez Electrona. Otwiera się od razu na twojej poczcie.
- **Jeden klawisz do wszystkiego.** `E` gotowe, `H` odłóż, `R` odpowiedz, `/` szukaj, a `⌘K` znajdzie każdą akcję.
- **Wszystkie konta w jednej skrzynce.** Gmail, Microsoft, IMAP i JMAP, z jednym wyszukiwaniem we wszystkich.
- **Podzielona skrzynka.** Główne, Powiadomienia, Oferty i Społeczności z Gmaila, każda z własnym licznikiem.
- **Odkładanie i przypomnienia,** cofanie wysłania i wysyłanie później, na każdym koncie.
- **Twoja poczta zostaje na twoim komputerze,** zaszyfrowana, i działa offline.
- **Działa z twoim asystentem.** Claude, Cursor lub dowolna aplikacja MCP, na kontach, na które pozwolisz.
- **Jasny i ciemny motyw,** z e-mailami przyciemnionymi do kompletu.
- **Mówi twoim językiem,** tym samym co twój system.

[Wszystko, co potrafi](../../docs/guide.md#features)

## Konta

| Konto | Jak Nimbra się łączy |
| --- | --- |
| Gmail, Google Workspace | IMAP i SMTP z [hasłem aplikacji](https://nimbra.me/help/app-passwords#gmail), dopóki Google weryfikuje Nimbrę; konta, które wcześniej zalogowały się przez Google, nadal korzystają z Gmail API |
| Outlook.com, Hotmail, Microsoft 365 | IMAP i SMTP, z logowaniem przez Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, dowolny serwer JMAP | JMAP, z tokenem API lub hasłem |
| iCloud, Yahoo, Zoho, każdy inny | IMAP i SMTP, z hasłem lub hasłem aplikacji |

Nowa poczta przychodzi od razu tam, gdzie serwer to obsługuje (IMAP IDLE, JMAP push), a pobierane jest tylko to, co się zmieniło (CONDSTORE). Hasła i dane logowania zostają w pęku kluczy twojego systemu. Jeszcze nieobsługiwane: POP3 oraz serwery Exchange przez EWS lub ActiveSync. Szczegóły znajdziesz w [Podłączaniu poczty](../../docs/accounts.md).

<a id="install"></a>

## Instalacja

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download) lub `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 i 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows może ostrzec o nieznanym wydawcy: wybierz **Więcej informacji**, a potem **Uruchom mimo to**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 i arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra aktualizuje się sama na wszystkich trzech systemach. To wersja alfa: licz się z niedoróbkami. [Podłączanie poczty](../../docs/accounts.md) opisuje Gmail, Microsoft, IMAP i JMAP, w [CHANGELOG.md](../../CHANGELOG.md) znajdziesz nowości, a [Rozwijanie Nimbry](../../docs/development.md) pokazuje, jak zbudować ją samodzielnie.

<a id="keys"></a>

## Klawisze

| Klawisz | Akcja |
| --- | --- |
| `J` / `K` | Następny / poprzedni wątek |
| `E` | Oznacz jako gotowe |
| `H` | Odłóż |
| `R` / `C` | Odpowiedz / nowa wiadomość |
| `/` | Szukaj |
| `⌘K` | Dowolna akcja, przez wpisanie |
| `?` | Wszystkie skróty |

Każdy klawisz możesz zmienić w **Ustawienia › Skróty**. Pełna lista jest w [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Prywatność

- **Bez serwera Nimbry.** Nimbra łączy się bezpośrednio z twoimi serwerami poczty.
- **Dane zaszyfrowane na dysku,** a dane logowania i klucz w pęku kluczy (w Menedżerze poświadczeń w Windows, w bazie kluczy logowania w Linuksie).
- **E-maile pod kluczem:** bez skryptów, nic zdalnego poza obrazami, a w czytniku obrazy tylko wtedy, gdy o nie poprosisz.
- **Asystenci tylko wtedy, gdy chcesz.** Domyślnie wyłączeni i tylko lokalnie; poczta, którą czyta asystent, trafia do jego dostawcy.
- **Tylko anonimowe liczniki użycia:** ile komputerów otwiera Nimbrę każdego dnia, z wersją aplikacji i systemu. Nic o tobie ani o twojej poczcie. Wyłączysz to w **Ustawienia › Prywatność i ochrona**; [`src/usage.rs`](../../src/usage.rs) to cały kod.

[Prywatność i bezpieczeństwo](../../docs/privacy.md) zawiera wszystkie szczegóły, łącznie ze zdarzeniem telemetrii.

## Dokumentacja

- [Korzystanie z Nimbry](../../docs/guide.md): czytanie, porządkowanie, odkładanie, blokowanie, pisanie
- [Skróty klawiszowe](../../docs/keys.md)
- [Podłączanie poczty](../../docs/accounts.md)
- [Prywatność i bezpieczeństwo](../../docs/privacy.md)
- [Asystenci (MCP)](../../docs/assistants.md)
- [Rozwijanie Nimbry](../../docs/development.md) i [testowanie](../../docs/testing.md)

## Współtworzenie

Poprawki błędów są mile widziane; przy czymś większym najpierw rozpocznij dyskusję. [CONTRIBUTING.md](../../CONTRIBUTING.md) opisuje, jak uruchomić projekt i jak wygląda dobra zmiana, a [Tłumaczenia](../../CONTRIBUTING.md#translations), jak pomóc w tłumaczeniu. Problem z bezpieczeństwem? Zgłoś go prywatnie: zobacz [SECURITY.md](../../SECURITY.md). Pytania lub pomysły? Porozmawiaj z nami na [Discordzie](https://nimbra.me/discord).

## Licencja

[MIT](../../LICENSE)
