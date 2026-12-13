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
    <strong>繁體中文</strong> ·
    <a href="README.md">更多</a>
  </p>

  <p><strong>極速郵件，毫不臃腫。</strong></p>

  <p>
    適用於 macOS、Windows 和 Linux 的原生郵件用戶端，以 Rust 撰寫，透過 <a href="https://www.gpui.rs">GPUI</a> 在 GPU 上繪製。<br />
    每個動作只要一個鍵，你的郵件留在你的電腦上，裡面沒有任何你沒要求的東西。
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 或以上版本" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 和 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux：Ubuntu 24.04 或以上版本" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MIT 授權" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">功能</a> ·
    <a href="#install">安裝</a> ·
    <a href="#keys">快速鍵</a> ·
    <a href="#privacy">隱私權</a> ·
    <a href="../../docs/guide.md">指南</a> ·
    <a href="../../CONTRIBUTING.md">參與貢獻</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Nimbra 的視窗：側邊欄裡有分類收件匣、信箱和標籤，旁邊是對話列表和一封開啟的郵件。" width="100%" />
  </picture>
</p>

<a id="features"></a>

## 功能

- **天生就快。** 原生 Rust，在 GPU 上繪製，不用 Electron。一打開就直接進入你的郵件。
- **一個鍵搞定一切。** `E` 完成，`H` 延後，`R` 回覆，`/` 搜尋，`⌘K` 能找到任何動作。
- **所有帳號，一個收件匣。** Gmail、Microsoft、IMAP 和 JMAP，一次搜尋就能涵蓋全部。
- **分類收件匣。** Gmail 的主要、最新快訊、促銷內容和社交網路，各有各的計數。
- **延後和提醒，** 取消寄出和稍後寄出，每個帳號都能用。
- **你的郵件留在你的電腦上，** 加密儲存，離線也能用。
- **搭配你的助理。** Claude、Cursor 或任何 MCP App，在你允許的帳號裡。
- **淺色和深色，** 郵件也會跟著變暗。
- **說你的語言，** 跟隨系統設定。

[它能做的一切](../../docs/guide.md#features)

## 帳號

| 帳號 | Nimbra 如何連線 |
| --- | --- |
| Gmail、Google Workspace | 在 Google 審核 Nimbra 期間，透過[應用程式密碼](https://nimbra.me/help/app-passwords#gmail)使用 IMAP 和 SMTP；之前已用 Google 登入的帳號會繼續使用 Gmail API |
| Outlook.com、Hotmail、Microsoft 365 | IMAP 和 SMTP，以 Microsoft 登入（OAuth、XOAUTH2） |
| Fastmail、Stalwart、任何 JMAP 伺服器 | JMAP，使用 API 權杖或密碼 |
| iCloud、Yahoo、Zoho 及其他 | IMAP 和 SMTP，使用密碼或應用程式密碼 |

只要伺服器支援，新郵件會立即送達（IMAP IDLE、JMAP push），而且只擷取有變動的內容（CONDSTORE）。密碼和登入資訊保存在系統的鑰匙圈中。尚不支援：POP3，以及透過 EWS 或 ActiveSync 連線的 Exchange 伺服器。詳情請見[連線你的郵件](../../docs/accounts.md)。

<a id="install"></a>

## 安裝

- **Mac**（macOS 12+）：[`Nimbra.dmg`](https://nimbra.me/download)，或 `brew install --cask nimbra-mail/tap/nimbra`
- **Windows**（10 和 11）：[`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest)。Windows 可能會警告發行者不明：選擇**其他資訊**，再選擇**仍要執行**。
- **Linux**（Ubuntu 24.04+、Debian；x86_64 和 arm64）：`sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra 在三個平台上都會自動更新。目前處於 Alpha 階段：難免有些粗糙。[連線你的郵件](../../docs/accounts.md)介紹了 Gmail、Microsoft、IMAP 和 JMAP，[CHANGELOG.md](../../CHANGELOG.md) 列出了新功能，[開發 Nimbra](../../docs/development.md) 說明了如何自行建置。

<a id="keys"></a>

## 快速鍵

| 按鍵 | 動作 |
| --- | --- |
| `J` / `K` | 下一個／上一個對話 |
| `E` | 標示為完成 |
| `H` | 延後 |
| `R` / `C` | 回覆／新郵件 |
| `/` | 搜尋 |
| `⌘K` | 輸入即可執行任何動作 |
| `?` | 所有快速鍵 |

每個按鍵都能在**設定 › 快速鍵**中更改。完整列表請見 [docs/keys.md](../../docs/keys.md)。

<a id="privacy"></a>

## 隱私權

- **沒有 Nimbra 伺服器。** Nimbra 直接與你的郵件伺服器溝通。
- **資料加密儲存，** 登入資訊和金鑰保存在鑰匙圈中（Windows 上為認證管理員，Linux 上為登入金鑰圈）。
- **郵件嚴格受限：** 不執行指令碼，除圖片外不載入任何遠端內容，在閱讀器中只有你要求時才顯示圖片。
- **助理只在你同意時啟用。** 預設關閉，僅限本機；助理讀取的郵件會傳送給它的供應商。
- **只有匿名使用次數：** 每天有多少台電腦開啟 Nimbra，附帶 App 和系統版本。不含任何關於你或你郵件的資訊。可在**設定 › 隱私權與安全性**中關閉；全部程式碼就在 [`src/usage.rs`](../../src/usage.rs) 裡。

[隱私權與安全性](../../docs/privacy.md)包含所有細節，連遙測事件本身也在內。

## 文件

- [使用 Nimbra](../../docs/guide.md)：閱讀、整理、延後、封鎖、撰寫
- [鍵盤快速鍵](../../docs/keys.md)
- [連線你的郵件](../../docs/accounts.md)
- [隱私權與安全性](../../docs/privacy.md)
- [助理（MCP）](../../docs/assistants.md)
- [開發 Nimbra](../../docs/development.md) 和[測試](../../docs/testing.md)

## 參與貢獻

歡迎修正錯誤；較大的改動請先發起討論。[CONTRIBUTING.md](../../CONTRIBUTING.md) 說明了如何執行專案以及好的改動是什麼樣子，[翻譯](../../CONTRIBUTING.md#translations)說明了如何協助翻譯。發現安全性問題？請私下回報：請見 [SECURITY.md](../../SECURITY.md)。有問題或想法？到 [Discord](https://nimbra.me/discord) 跟我們聊聊。

## 授權

[MIT](../../LICENSE)
