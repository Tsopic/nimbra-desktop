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
    <strong>简体中文</strong> ·
    <a href="README.md">更多</a>
  </p>

  <p><strong>极速邮件，毫无臃肿。</strong></p>

  <p>
    适用于 macOS、Windows 和 Linux 的原生邮件客户端，用 Rust 编写，借助 <a href="https://www.gpui.rs">GPUI</a> 在 GPU 上绘制。<br />
    每个操作只需一个键，你的邮件留在你的电脑上，里面没有任何你没要求的东西。
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 或更高版本" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 和 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux：Ubuntu 24.04 或更高版本" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MIT 许可证" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">功能</a> ·
    <a href="#install">安装</a> ·
    <a href="#keys">快捷键</a> ·
    <a href="#privacy">隐私</a> ·
    <a href="../../docs/guide.md">指南</a> ·
    <a href="../../CONTRIBUTING.md">参与贡献</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Nimbra 的窗口：侧边栏里有分类收件箱、邮箱和标签，旁边是对话列表和一封打开的邮件。" width="100%" />
  </picture>
</p>

<a id="features"></a>

## 功能

- **天生就快。** 原生 Rust，在 GPU 上绘制，不用 Electron。打开就直接进入你的邮件。
- **一个键搞定一切。** `E` 完成，`H` 延后，`R` 回复，`/` 搜索，`⌘K` 能找到任何操作。
- **所有账户，一个收件箱。** Gmail、Microsoft、IMAP 和 JMAP，一次搜索就能覆盖全部。
- **分类收件箱。** Gmail 的主要、动态、推广和社交，各有各的计数。
- **延后和提醒，** 撤销发送和稍后发送，每个账户都能用。
- **你的邮件留在你的电脑上，** 加密保存，离线也能用。
- **配合你的助手。** Claude、Cursor 或任何 MCP App，在你允许的账户里。
- **浅色和深色，** 邮件也会随之变暗。
- **说你的语言，** 跟随系统设置。

[它能做的一切](../../docs/guide.md#features)

## 账户

| 账户 | Nimbra 如何连接 |
| --- | --- |
| Gmail、Google Workspace | 在 Google 审核 Nimbra 期间，通过 [App 密码](https://nimbra.me/help/app-passwords#gmail)使用 IMAP 和 SMTP；之前已用 Google 登录的账户继续使用 Gmail API |
| Outlook.com、Hotmail、Microsoft 365 | IMAP 和 SMTP，用 Microsoft 登录（OAuth、XOAUTH2） |
| Fastmail、Stalwart、任何 JMAP 服务器 | JMAP，使用 API 令牌或密码 |
| iCloud、Yahoo、Zoho 及其他 | IMAP 和 SMTP，使用密码或 App 密码 |

只要服务器支持，新邮件会立即到达（IMAP IDLE、JMAP push），并且只获取有变化的内容（CONDSTORE）。密码和登录信息保存在系统的钥匙串中。暂不支持：POP3，以及通过 EWS 或 ActiveSync 连接的 Exchange 服务器。详情见[连接你的邮件](../../docs/accounts.md)。

<a id="install"></a>

## 安装

- **Mac**（macOS 12+）：[`Nimbra.dmg`](https://nimbra.me/download)，或 `brew install --cask nimbra-mail/tap/nimbra`
- **Windows**（10 和 11）：[`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest)。Windows 可能会提示发布者未知：选择**更多信息**，然后选择**仍要运行**。
- **Linux**（Ubuntu 24.04+、Debian；x86_64 和 arm64）：`sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra 在三个平台上都会自动更新。目前处于 Alpha 阶段：难免有些粗糙。[连接你的邮件](../../docs/accounts.md)介绍了 Gmail、Microsoft、IMAP 和 JMAP，[CHANGELOG.md](../../CHANGELOG.md) 列出了更新内容，[开发 Nimbra](../../docs/development.md) 说明了如何自己构建。

<a id="keys"></a>

## 快捷键

| 按键 | 操作 |
| --- | --- |
| `J` / `K` | 下一个/上一个对话 |
| `E` | 标记为完成 |
| `H` | 延后 |
| `R` / `C` | 回复/新邮件 |
| `/` | 搜索 |
| `⌘K` | 输入即可执行任何操作 |
| `?` | 所有快捷键 |

每个按键都可以在**设置 › 快捷键**中更改。完整列表见 [docs/keys.md](../../docs/keys.md)。

<a id="privacy"></a>

## 隐私

- **没有 Nimbra 服务器。** Nimbra 直接与你的邮件服务器通信。
- **数据加密存储，** 登录信息和密钥保存在钥匙串中（Windows 上为凭据管理器，Linux 上为登录密钥环）。
- **邮件严格受限：** 不运行脚本，除图片外不加载任何远程内容，在阅读器中只有你要求时才显示图片。
- **助手只在你同意时启用。** 默认关闭，仅限本地；助手读取的邮件会发送给它的提供商。
- **只有匿名使用计数：** 每天有多少台电脑打开 Nimbra，附带 App 和系统版本。不含任何关于你或你邮件的信息。可在**设置 › 隐私与安全性**中关闭；全部代码就在 [`src/usage.rs`](../../src/usage.rs) 里。

[隐私与安全](../../docs/privacy.md)包含所有细节，包括遥测事件本身。

## 文档

- [使用 Nimbra](../../docs/guide.md)：阅读、整理、延后、屏蔽、写邮件
- [键盘快捷键](../../docs/keys.md)
- [连接你的邮件](../../docs/accounts.md)
- [隐私与安全](../../docs/privacy.md)
- [助手（MCP）](../../docs/assistants.md)
- [开发 Nimbra](../../docs/development.md) 和[测试](../../docs/testing.md)

## 参与贡献

欢迎修复 bug；更大的改动请先发起讨论。[CONTRIBUTING.md](../../CONTRIBUTING.md) 介绍了如何运行项目以及好的改动是什么样子，[翻译](../../CONTRIBUTING.md#translations)介绍了如何帮忙翻译。发现安全问题？请私下报告：见 [SECURITY.md](../../SECURITY.md)。有问题或想法？来 [Discord](https://nimbra.me/discord) 和我们聊聊。

## 许可证

[MIT](../../LICENSE)
