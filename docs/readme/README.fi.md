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
    <strong>Suomi</strong> ·
    <a href="README.md">Lisää</a>
  </p>

  <p><strong>Salamannopeaa sähköpostia. Ei turhaa painolastia.</strong></p>

  <p>
    Natiivi sähköpostiohjelma macOS:lle, Windowsille ja Linuxille, kirjoitettu Rustilla ja piirretty GPU:lla <a href="https://www.gpui.rs">GPUI</a>-kirjaston avulla.<br />
    Jokainen toiminto on yksi näppäin, sähköpostisi pysyy tietokoneellasi, eikä siinä ole mitään, mitä et ole pyytänyt.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 tai uudempi" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 ja 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 tai uudempi" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MIT-lisenssi" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Ominaisuudet</a> ·
    <a href="#install">Asennus</a> ·
    <a href="#keys">Näppäimet</a> ·
    <a href="#privacy">Yksityisyys</a> ·
    <a href="../../docs/guide.md">Opas</a> ·
    <a href="../../CONTRIBUTING.md">Osallistu</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Nimbran ikkuna: sivupalkki, jossa ovat jaetut saapuneet, postilaatikot ja tunnisteet, ketjujen luettelo ja avattu sähköposti." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Ominaisuudet

- **Luonnostaan nopea.** Natiivia Rustia, piirretty GPU:lla, ei Electronia. Avautuu suoraan sähköposteihisi.
- **Yksi näppäin kaikkeen.** `E` valmis, `H` torkuta, `R` vastaa, `/` haku, ja `⌘K` löytää minkä tahansa toiminnon.
- **Kaikki tilit samoissa saapuneissa.** Gmail, Microsoft, IMAP ja JMAP, ja yksi haku niistä kaikista.
- **Jaetut saapuneet.** Gmailin Ensisijainen, Päivitykset, Tarjoukset ja Sosiaalinen, kullakin oma laskurinsa.
- **Torkutus ja muistutukset,** lähetyksen kumoaminen ja myöhemmin lähettäminen, kaikilla tileillä.
- **Sähköpostisi pysyy tietokoneellasi,** salattuna, ja toimii ilman verkkoa.
- **Toimii avustajasi kanssa.** Claude, Cursor tai mikä tahansa MCP-sovellus, sallimillasi tileillä.
- **Vaalea ja tumma,** ja sähköpostit tummennetaan sopimaan.
- **Puhuu kieltäsi,** samaa kuin järjestelmäsi.

[Kaikki, mitä se osaa](../../docs/guide.md#features)

## Tilit

| Tili | Miten Nimbra yhdistää |
| --- | --- |
| Gmail, Google Workspace | IMAP ja SMTP [sovellussalasanalla](https://nimbra.me/help/app-passwords#gmail) sillä aikaa, kun Google tarkastaa Nimbraa; tilit, jotka ovat jo kirjautuneet Googlella, käyttävät edelleen Gmail API:a |
| Outlook.com, Hotmail, Microsoft 365 | IMAP ja SMTP, kirjautuminen Microsoftilla (OAuth, XOAUTH2) |
| Fastmail, Stalwart, mikä tahansa JMAP-palvelin | JMAP, API-tunnuksella tai salasanalla |
| iCloud, Yahoo, Zoho, mikä tahansa muu | IMAP ja SMTP, salasanalla tai sovellussalasanalla |

Uusi posti saapuu heti, jos palvelin tukee sitä (IMAP IDLE, JMAP push), ja vain muuttunut haetaan (CONDSTORE). Salasanat ja kirjautumiset pysyvät järjestelmäsi avainnipussa. Ei vielä tuettu: POP3 sekä Exchange-palvelimet EWS:n tai ActiveSyncin kautta. Lisätiedot löydät sivulta [Sähköpostin yhdistäminen](../../docs/accounts.md).

<a id="install"></a>

## Asennus

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download) tai `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 ja 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows voi varoittaa tuntemattomasta julkaisijasta: valitse **Lisätietoja** ja sitten **Suorita silti**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 ja arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra päivittää itsensä kaikilla kolmella. Se on alfavaiheessa: varaudu keskeneräisyyksiin. [Sähköpostin yhdistäminen](../../docs/accounts.md) kertoo Gmailista, Microsoftista, IMAPista ja JMAPista, [CHANGELOG.md](../../CHANGELOG.md) kertoo, mitä on uutta, ja [Nimbran kehittäminen](../../docs/development.md) neuvoo, miten rakennat sen itse.

<a id="keys"></a>

## Näppäimet

| Näppäin | Toiminto |
| --- | --- |
| `J` / `K` | Seuraava / edellinen ketju |
| `E` | Merkitse valmiiksi |
| `H` | Torkuta |
| `R` / `C` | Vastaa / uusi viesti |
| `/` | Haku |
| `⌘K` | Mikä tahansa toiminto kirjoittamalla |
| `?` | Kaikki pikanäppäimet |

Jokaisen näppäimen voi vaihtaa kohdassa **Asetukset › Pikanäppäimet**. Koko luettelo on tiedostossa [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Yksityisyys

- **Ei Nimbran palvelinta.** Nimbra on yhteydessä suoraan sähköpostipalvelimiisi.
- **Tallennettu salattuna,** ja kirjautumiset ja avain ovat Avainnipussa (Windowsissa Tunnistetietojen hallinnassa, Linuxissa kirjautumisavainnipussa).
- **Lukittu sähköposti:** ei skriptejä, ei mitään etäsisältöä kuvia lukuun ottamatta, ja lukunäkymässä kuvat vain pyynnöstäsi.
- **Avustajat vain kun itse haluat.** Oletuksena pois päältä ja vain paikallisesti; avustajan lukema posti menee sen palveluntarjoajalle.
- **Vain nimettömät käyttömäärät:** kuinka moni tietokone avaa Nimbran päivittäin, sekä sovelluksen ja järjestelmän versio. Ei mitään sinusta tai sähköposteistasi. Poista se käytöstä kohdassa **Asetukset › Yksityisyys ja suojaus**; [`src/usage.rs`](../../src/usage.rs) on koko koodi.

Kaikki yksityiskohdat telemetriatapahtumaa myöten löydät sivulta [Yksityisyys ja suojaus](../../docs/privacy.md).

## Dokumentaatio

- [Nimbran käyttö](../../docs/guide.md): lukeminen, järjestäminen, torkutus, estäminen, kirjoittaminen
- [Pikanäppäimet](../../docs/keys.md)
- [Sähköpostin yhdistäminen](../../docs/accounts.md)
- [Yksityisyys ja suojaus](../../docs/privacy.md)
- [Avustajat (MCP)](../../docs/assistants.md)
- [Nimbran kehittäminen](../../docs/development.md) ja [testaus](../../docs/testing.md)

## Osallistu

Virheenkorjaukset ovat tervetulleita; isompia muutoksia varten aloita ensin keskustelu. [CONTRIBUTING.md](../../CONTRIBUTING.md) kertoo, miten ajat sitä ja millainen on hyvä muutos, ja [Käännökset](../../CONTRIBUTING.md#translations), miten voit auttaa kääntämisessä. Löysitkö tietoturvaongelman? Ilmoita siitä yksityisesti: katso [SECURITY.md](../../SECURITY.md). Kysyttävää tai ideoita? Juttele kanssamme [Discordissa](https://nimbra.me/discord).

## Lisenssi

[MIT](../../LICENSE)
