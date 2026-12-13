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
    <strong>Français</strong> ·
    <a href="README.pt-BR.md">Português (Brasil)</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <a href="README.md">Plus</a>
  </p>

  <p><strong>Un e-mail ultrarapide. Sans superflu.</strong></p>

  <p>
    Un client de messagerie natif pour macOS, Windows et Linux, écrit en Rust et dessiné sur le GPU avec <a href="https://www.gpui.rs">GPUI</a>.<br />
    Chaque action tient en une touche, vos e-mails restent sur votre ordinateur, et rien n’y figure que vous n’ayez demandé.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 ou plus récent" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 et 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux : Ubuntu 24.04 ou plus récent" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Licence MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Fonctionnalités</a> ·
    <a href="#install">Installation</a> ·
    <a href="#keys">Touches</a> ·
    <a href="#privacy">Confidentialité</a> ·
    <a href="../../docs/guide.md">Guide</a> ·
    <a href="../../CONTRIBUTING.md">Contribuer</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="La fenêtre de Nimbra : la barre latérale avec la boîte de réception répartie, les boîtes aux lettres et les libellés, la liste des conversations et un e-mail ouvert." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Fonctionnalités

- **Rapide par nature.** Du Rust natif dessiné sur le GPU, sans Electron. Il s’ouvre directement sur vos e-mails.
- **Une touche pour tout.** `E` terminé, `H` reporter, `R` répondre, `/` rechercher, et `⌘K` trouve n’importe quelle action.
- **Tous les comptes dans une seule boîte.** Gmail, Microsoft, IMAP et JMAP, avec une seule recherche pour tous.
- **Boîte de réception répartie.** Principale, Notifications, Promotions et Réseaux sociaux de Gmail, chacune avec son propre compteur.
- **Reporter et rappels,** annuler l’envoi et envoyer plus tard, sur tous les comptes.
- **Vos e-mails restent sur votre ordinateur,** chiffrés, et fonctionnent hors ligne.
- **Fonctionne avec votre assistant.** Claude, Cursor ou toute app MCP, dans les comptes que vous autorisez.
- **Clair et sombre,** avec des e-mails assombris en conséquence.
- **Parle votre langue,** celle de votre système.

[Tout ce qu’il fait](../../docs/guide.md#features)

## Comptes

| Compte | Comment Nimbra se connecte |
| --- | --- |
| Gmail, Google Workspace | IMAP et SMTP avec un [mot de passe d’application](https://nimbra.me/help/app-passwords#gmail) pendant que Google examine Nimbra ; les comptes déjà connectés avec Google gardent l’API Gmail |
| Outlook.com, Hotmail, Microsoft 365 | IMAP et SMTP, connecté avec Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, tout serveur JMAP | JMAP, avec un jeton d’API ou le mot de passe |
| iCloud, Yahoo, Zoho, tous les autres | IMAP et SMTP, avec le mot de passe ou un mot de passe d’application |

Les nouveaux e-mails arrivent aussitôt quand le serveur le permet (IMAP IDLE, JMAP push), et seul ce qui a changé est récupéré (CONDSTORE). Les mots de passe et les connexions restent dans le trousseau de votre système. Pas encore pris en charge : POP3, et les serveurs Exchange via EWS ou ActiveSync. [Connecter votre messagerie](../../docs/accounts.md) donne tous les détails.

<a id="install"></a>

## Installation

- **Mac** (macOS 12+) : [`Nimbra.dmg`](https://nimbra.me/download), ou `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 et 11) : [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows peut signaler un éditeur inconnu : choisissez **Informations complémentaires**, puis **Exécuter quand même**.
- **Linux** (Ubuntu 24.04+, Debian ; x86_64 et arm64) : `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra se met à jour tout seul sur les trois. Il est en version alpha : attendez-vous à quelques imperfections. [Connecter votre messagerie](../../docs/accounts.md) couvre Gmail, Microsoft, IMAP et JMAP, [CHANGELOG.md](../../CHANGELOG.md) présente les nouveautés, et [Développer Nimbra](../../docs/development.md) explique comment le compiler vous-même.

<a id="keys"></a>

## Touches

| Touche | Action |
| --- | --- |
| `J` / `K` | Conversation suivante / précédente |
| `E` | Marquer comme terminé |
| `H` | Reporter |
| `R` / `C` | Répondre / nouveau message |
| `/` | Rechercher |
| `⌘K` | N’importe quelle action, en tapant |
| `?` | Tous les raccourcis |

Chaque touche peut être modifiée dans **Réglages › Raccourcis**. La liste complète se trouve dans [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Confidentialité

- **Aucun serveur Nimbra.** Nimbra parle directement à vos serveurs de messagerie.
- **Chiffré au repos,** avec les connexions et la clé dans le trousseau (le Gestionnaire d’identification sous Windows, le trousseau de connexion sous Linux).
- **E-mails verrouillés :** aucun script, rien de distant sauf les images, et dans le lecteur, les images seulement quand vous le demandez.
- **Des assistants seulement si vous le voulez.** Désactivés par défaut et uniquement en local ; les e-mails qu’un assistant lit partent chez son fournisseur.
- **Uniquement des statistiques d’usage anonymes :** combien d’ordinateurs ouvrent Nimbra chaque jour, avec la version de l’app et du système. Rien sur vous ni sur vos e-mails. Désactivez-les dans **Réglages › Confidentialité et sécurité** ; [`src/usage.rs`](../../src/usage.rs) contient tout le code.

[Confidentialité et sécurité](../../docs/privacy.md) donne tous les détails, y compris l’événement de télémétrie.

## Documentation

- [Utiliser Nimbra](../../docs/guide.md) : lire, organiser, reporter, bloquer, écrire
- [Raccourcis clavier](../../docs/keys.md)
- [Connecter votre messagerie](../../docs/accounts.md)
- [Confidentialité et sécurité](../../docs/privacy.md)
- [Assistants (MCP)](../../docs/assistants.md)
- [Développer Nimbra](../../docs/development.md) et [tester](../../docs/testing.md)

## Contribuer

Les corrections de bugs sont les bienvenues ; pour tout ce qui est plus important, ouvrez d’abord une discussion. [CONTRIBUTING.md](../../CONTRIBUTING.md) explique comment le lancer et à quoi ressemble une bonne modification, et [Traductions](../../CONTRIBUTING.md#translations), comment aider à traduire. Vous avez trouvé un problème de sécurité ? Signalez-le en privé : voir [SECURITY.md](../../SECURITY.md). Des questions ou des idées ? Parlez-nous sur [Discord](https://nimbra.me/discord).

## Licence

[MIT](../../LICENSE)
