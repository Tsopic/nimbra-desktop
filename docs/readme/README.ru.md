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
    <strong>Русский</strong> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <a href="README.md">Ещё</a>
  </p>

  <p><strong>Молниеносная почта. Ничего лишнего.</strong></p>

  <p>
    Нативный почтовый клиент для macOS, Windows и Linux, написанный на Rust и отрисованный на GPU с помощью <a href="https://www.gpui.rs">GPUI</a>.<br />
    Каждое действие делается одной клавишей, почта остаётся на вашем компьютере, и в приложении нет ничего, о чём вы не просили.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 или новее" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 и 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 или новее" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Лицензия MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Возможности</a> ·
    <a href="#install">Установка</a> ·
    <a href="#keys">Клавиши</a> ·
    <a href="#privacy">Конфиденциальность</a> ·
    <a href="../../docs/guide.md">Руководство</a> ·
    <a href="../../CONTRIBUTING.md">Участие</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Окно Nimbra: боковая панель с разделёнными входящими, почтовыми ящиками и ярлыками, список цепочек и открытое письмо." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Возможности

- **Быстрый по природе.** Нативный Rust с отрисовкой на GPU, без Electron. Открывается сразу на вашей почте.
- **Одна клавиша на всё.** `E` отметить готовым, `H` отложить, `R` ответить, `/` поиск, а `⌘K` найдёт любое действие.
- **Все аккаунты в одних входящих.** Gmail, Microsoft, IMAP и JMAP, и один поиск по всем сразу.
- **Разделённые входящие.** Категории Gmail «Несортированные», «Оповещения», «Промоакции» и «Соцсети», у каждой свой счётчик.
- **Отложенные письма и напоминания,** отмена отправки и отправка позже, в любом аккаунте.
- **Почта остаётся на вашем компьютере,** зашифрованная, и работает без сети.
- **Работает с вашим ассистентом.** Claude, Cursor или любое MCP-приложение, в аккаунтах, которые вы разрешите.
- **Светлая и тёмная тема,** письма затемняются под стать.
- **Говорит на вашем языке,** вслед за системой.

[Всё, что он умеет](../../docs/guide.md#features)

## Аккаунты

| Аккаунт | Как подключается Nimbra |
| --- | --- |
| Gmail, Google Workspace | IMAP и SMTP с [паролем приложения](https://nimbra.me/help/app-passwords#gmail), пока Google проверяет Nimbra; аккаунты, которые раньше вошли через Google, остаются на Gmail API |
| Outlook.com, Hotmail, Microsoft 365 | IMAP и SMTP, вход через Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, любой сервер JMAP | JMAP, с API-токеном или паролем |
| iCloud, Yahoo, Zoho, любой другой | IMAP и SMTP, с паролем или паролем приложения |

Новая почта приходит сразу, если сервер это поддерживает (IMAP IDLE, JMAP push), и загружается только то, что изменилось (CONDSTORE). Пароли и данные входа хранятся в связке ключей вашей системы. Пока не поддерживаются: POP3 и серверы Exchange через EWS или ActiveSync. Подробности в разделе [Подключение почты](../../docs/accounts.md).

<a id="install"></a>

## Установка

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download) или `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 и 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows может предупредить о неизвестном издателе: нажмите **Подробнее**, затем **Выполнить в любом случае**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 и arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra обновляется сама на всех трёх системах. Это альфа-версия: возможны шероховатости. В разделе [Подключение почты](../../docs/accounts.md) описаны Gmail, Microsoft, IMAP и JMAP, в [CHANGELOG.md](../../CHANGELOG.md) собраны новинки, а в [Разработке Nimbra](../../docs/development.md) рассказано, как собрать её самостоятельно.

<a id="keys"></a>

## Клавиши

| Клавиша | Действие |
| --- | --- |
| `J` / `K` | Следующая / предыдущая цепочка |
| `E` | Отметить готовым |
| `H` | Отложить |
| `R` / `C` | Ответить / новое письмо |
| `/` | Поиск |
| `⌘K` | Любое действие, по названию |
| `?` | Все сочетания клавиш |

Любую клавишу можно изменить в **Настройки › Сочетания клавиш**. Полный список в [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Конфиденциальность

- **Никакого сервера Nimbra.** Nimbra обращается напрямую к вашим почтовым серверам.
- **Данные на диске зашифрованы,** а данные входа и ключ хранятся в связке ключей (в диспетчере учетных данных в Windows, в связке ключей входа в Linux).
- **Письма под замком:** никаких скриптов, ничего внешнего, кроме изображений, а в режиме чтения изображения загружаются, только когда вы попросите.
- **Ассистенты только с вашего согласия.** По умолчанию выключены и работают только локально; письма, которые читает ассистент, уходят его провайдеру.
- **Только анонимная статистика использования:** сколько компьютеров открывают Nimbra каждый день, с версиями приложения и системы. Ничего о вас или вашей почте. Отключается в **Настройки › Конфиденциальность и безопасность**; весь код находится в [`src/usage.rs`](../../src/usage.rs).

Все подробности, включая событие телеметрии, в разделе [Конфиденциальность и безопасность](../../docs/privacy.md).

## Документация

- [Как пользоваться Nimbra](../../docs/guide.md): чтение, порядок в почте, откладывание, блокировка, написание писем
- [Сочетания клавиш](../../docs/keys.md)
- [Подключение почты](../../docs/accounts.md)
- [Конфиденциальность и безопасность](../../docs/privacy.md)
- [Ассистенты (MCP)](../../docs/assistants.md)
- [Разработка Nimbra](../../docs/development.md) и [тестирование](../../docs/testing.md)

## Участие

Исправления ошибок приветствуются; если хотите сделать что-то крупнее, сначала начните обсуждение. В [CONTRIBUTING.md](../../CONTRIBUTING.md) описано, как запустить проект и какой должна быть хорошая правка, а в разделе [Переводы](../../CONTRIBUTING.md#translations) рассказано, как помочь с переводом. Нашли проблему с безопасностью? Сообщите о ней приватно: см. [SECURITY.md](../../SECURITY.md). Вопросы или идеи? Пишите нам в [Discord](https://nimbra.me/discord).

## Лицензия

[MIT](../../LICENSE)
