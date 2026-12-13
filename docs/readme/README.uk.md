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
    <strong>Українська</strong> ·
    <a href="README.md">Більше</a>
  </p>

  <p><strong>Блискавично швидка пошта. Нічого зайвого.</strong></p>

  <p>
    Нативний поштовий клієнт для macOS, Windows і Linux, написаний на Rust і намальований на GPU за допомогою <a href="https://www.gpui.rs">GPUI</a>.<br />
    Кожна дія виконується однією клавішею, пошта залишається на вашому комп’ютері, і в програмі немає нічого, про що ви не просили.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 або новіша" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 і 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 або новіша" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Ліцензія MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Можливості</a> ·
    <a href="#install">Встановлення</a> ·
    <a href="#keys">Клавіші</a> ·
    <a href="#privacy">Приватність</a> ·
    <a href="../../docs/guide.md">Посібник</a> ·
    <a href="../../CONTRIBUTING.md">Участь</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Вікно Nimbra: бічна панель із розділеними вхідними, поштовими скриньками й мітками, список ланцюжків і відкритий лист." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Можливості

- **Швидкий за природою.** Нативний Rust із малюванням на GPU, без Electron. Відкривається одразу на вашій пошті.
- **Одна клавіша на все.** `E` позначити як готове, `H` відкласти, `R` відповісти, `/` пошук, а `⌘K` знайде будь-яку дію.
- **Усі облікові записи в одних вхідних.** Gmail, Microsoft, IMAP і JMAP, і один пошук по всіх одразу.
- **Розділені вхідні.** Категорії Gmail «Основні», «Оновлення», «Промоакції» та «Соцмережі», кожна зі своїм лічильником.
- **Відкладені листи й нагадування,** скасування надсилання та надсилання пізніше, у кожному обліковому записі.
- **Пошта залишається на вашому комп’ютері,** зашифрована, і працює без мережі.
- **Працює з вашим асистентом.** Claude, Cursor або будь-який MCP-застосунок, в облікових записах, які ви дозволите.
- **Світла й темна теми,** листи затемнюються в тон.
- **Говорить вашою мовою,** слідом за системою.

[Усе, що він уміє](../../docs/guide.md#features)

## Облікові записи

| Обліковий запис | Як підключається Nimbra |
| --- | --- |
| Gmail, Google Workspace | IMAP і SMTP з [паролем застосунку](https://nimbra.me/help/app-passwords#gmail), поки Google перевіряє Nimbra; облікові записи, які раніше ввійшли через Google, залишаються на Gmail API |
| Outlook.com, Hotmail, Microsoft 365 | IMAP і SMTP, вхід через Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, будь-який сервер JMAP | JMAP, із токеном API або паролем |
| iCloud, Yahoo, Zoho, будь-який інший | IMAP і SMTP, з паролем або паролем застосунку |

Нова пошта надходить одразу, якщо сервер це підтримує (IMAP IDLE, JMAP push), і завантажується лише те, що змінилося (CONDSTORE). Паролі й дані входу зберігаються у в’язці ключів вашої системи. Поки не підтримуються: POP3 і сервери Exchange через EWS або ActiveSync. Подробиці в розділі [Підключення пошти](../../docs/accounts.md).

<a id="install"></a>

## Встановлення

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download) або `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 і 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows може попередити про невідомого видавця: виберіть **Докладніше**, потім **Усе одно запустити**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 і arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra оновлюється сама на всіх трьох системах. Це альфа-версія: можливі шорсткості. У розділі [Підключення пошти](../../docs/accounts.md) описано Gmail, Microsoft, IMAP і JMAP, у [CHANGELOG.md](../../CHANGELOG.md) зібрано новинки, а в [Розробці Nimbra](../../docs/development.md) розповідається, як зібрати її самостійно.

<a id="keys"></a>

## Клавіші

| Клавіша | Дія |
| --- | --- |
| `J` / `K` | Наступний / попередній ланцюжок |
| `E` | Позначити як готове |
| `H` | Відкласти |
| `R` / `C` | Відповісти / новий лист |
| `/` | Пошук |
| `⌘K` | Будь-яка дія, за назвою |
| `?` | Усі скорочення |

Будь-яку клавішу можна змінити в **Параметри › Скорочення**. Повний список у [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Приватність

- **Жодного сервера Nimbra.** Nimbra звертається напряму до ваших поштових серверів.
- **Дані на диску зашифровано,** а дані входу й ключ зберігаються у в’язці ключів (у Диспетчері облікових даних у Windows, у в’язці ключів входу в Linux).
- **Листи під замком:** жодних скриптів, нічого зовнішнього, крім зображень, а в режимі читача зображення завантажуються, лише коли ви попросите.
- **Асистенти лише з вашої згоди.** Типово вимкнені й працюють лише локально; листи, які читає асистент, ідуть до його постачальника.
- **Лише анонімна статистика використання:** скільки комп’ютерів щодня відкривають Nimbra, із версіями програми та системи. Нічого про вас чи вашу пошту. Вимкнути можна в **Параметри › Приватність і безпека**; увесь код міститься в [`src/usage.rs`](../../src/usage.rs).

Усі подробиці, зокрема подію телеметрії, наведено в розділі [Приватність і безпека](../../docs/privacy.md).

## Документація

- [Як користуватися Nimbra](../../docs/guide.md): читання, впорядкування, відкладання, блокування, написання листів
- [Клавіатурні скорочення](../../docs/keys.md)
- [Підключення пошти](../../docs/accounts.md)
- [Приватність і безпека](../../docs/privacy.md)
- [Асистенти (MCP)](../../docs/assistants.md)
- [Розробка Nimbra](../../docs/development.md) і [тестування](../../docs/testing.md)

## Участь

Виправлення помилок вітаються; якщо хочете зробити щось більше, спершу почніть обговорення. У [CONTRIBUTING.md](../../CONTRIBUTING.md) описано, як запустити проєкт і якою має бути добра зміна, а в розділі [Переклади](../../CONTRIBUTING.md#translations) розповідається, як допомогти з перекладом. Знайшли проблему з безпекою? Повідомте про неї приватно: див. [SECURITY.md](../../SECURITY.md). Питання чи ідеї? Пишіть нам у [Discord](https://nimbra.me/discord).

## Ліцензія

[MIT](../../LICENSE)
