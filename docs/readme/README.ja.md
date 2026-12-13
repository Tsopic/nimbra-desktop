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
    <strong>日本語</strong> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <a href="README.md">その他</a>
  </p>

  <p><strong>圧倒的に速いメール。余計なものはなし。</strong></p>

  <p>
    macOS、Windows、Linux向けのネイティブなメールクライアント。Rustで書かれ、<a href="https://www.gpui.rs">GPUI</a>でGPU描画されます。<br />
    どの操作もキー1つ。メールはあなたのコンピュータに保存され、頼んでいないものは何も入っていません。
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12以降" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10および11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux：Ubuntu 24.04以降" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MITライセンス" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">機能</a> ·
    <a href="#install">インストール</a> ·
    <a href="#keys">キー操作</a> ·
    <a href="#privacy">プライバシー</a> ·
    <a href="../../docs/guide.md">ガイド</a> ·
    <a href="../../CONTRIBUTING.md">コントリビュート</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="Nimbraのウインドウ：分割受信ボックス、メールボックス、ラベルが並ぶサイドバー、スレッド一覧、開いたメール。" width="100%" />
  </picture>
</p>

<a id="features"></a>

## 機能

- **生まれつき速い。** GPUで描画するネイティブなRust製で、Electronは使っていません。起動するとすぐにメールが開きます。
- **すべてをキー1つで。** `E`で完了、`H`でスヌーズ、`R`で返信、`/`で検索。`⌘K`ならどんな操作も見つかります。
- **すべてのアカウントを1つの受信ボックスに。** Gmail、Microsoft、IMAP、JMAPを、まとめて1つの検索で探せます。
- **分割受信ボックス。** Gmailのメイン、新着、プロモーション、ソーシャルを、それぞれの件数付きで。
- **スヌーズとリマインダー、** 送信の取り消しとあとで送信を、すべてのアカウントで。
- **メールはあなたのコンピュータに保存され、** 暗号化されたまま、オフラインでも使えます。
- **アシスタントと連携。** Claude、Cursor、どんなMCPアプリでも、許可したアカウントで。
- **ライトとダーク、** メールもそれに合わせて暗くなります。
- **あなたの言語で、** システムの設定に合わせて表示します。

[できることのすべて](../../docs/guide.md#features)

## アカウント

| アカウント | Nimbraの接続方法 |
| --- | --- |
| Gmail、Google Workspace | GoogleによるNimbraの審査中は、[アプリパスワード](https://nimbra.me/help/app-passwords#gmail)でIMAPとSMTPを使用。以前にGoogleでサインインしたアカウントは引き続きGmail APIを使用 |
| Outlook.com、Hotmail、Microsoft 365 | IMAPとSMTP、Microsoftでサインイン（OAuth、XOAUTH2） |
| Fastmail、Stalwart、任意のJMAPサーバー | JMAP、APIトークンまたはパスワードで |
| iCloud、Yahoo、Zoho、その他すべて | IMAPとSMTP、パスワードまたはアプリパスワードで |

サーバーが対応していれば新着メールはすぐに届き（IMAP IDLE、JMAP push）、変更があった分だけを取得します（CONDSTORE）。パスワードとサインイン情報はシステムのキーチェーンに保存されます。まだ対応していないもの：POP3、およびEWSやActiveSync経由のExchangeサーバー。詳しくは[メールの接続](../../docs/accounts.md)をご覧ください。

<a id="install"></a>

## インストール

- **Mac**（macOS 12以降）：[`Nimbra.dmg`](https://nimbra.me/download)、または`brew install --cask nimbra-mail/tap/nimbra`
- **Windows**（10および11）：[`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest)。Windowsが不明な発行元について警告することがあります：**詳細情報**を選び、**実行**を選んでください。
- **Linux**（Ubuntu 24.04以降、Debian、x86_64およびarm64）：`sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbraは3つのどれでも自動でアップデートされます。現在はアルファ版なので、粗い部分もあります。Gmail、Microsoft、IMAP、JMAPについては[メールの接続](../../docs/accounts.md)、新機能は[CHANGELOG.md](../../CHANGELOG.md)、自分でビルドする方法は[Nimbraの開発](../../docs/development.md)をご覧ください。

<a id="keys"></a>

## キー操作

| キー | 操作 |
| --- | --- |
| `J` / `K` | 次/前のスレッド |
| `E` | 完了にする |
| `H` | スヌーズ |
| `R` / `C` | 返信/新規メッセージ |
| `/` | 検索 |
| `⌘K` | 入力してどんな操作でも |
| `?` | すべてのショートカット |

どのキーも**設定 › ショートカット**で変更できます。一覧は[docs/keys.md](../../docs/keys.md)にあります。

<a id="privacy"></a>

## プライバシー

- **Nimbraのサーバーはありません。** Nimbraはメールサーバーと直接やり取りします。
- **保存データは暗号化され、** サインイン情報と鍵はキーチェーン（Windowsでは資格情報マネージャー、Linuxではログインキーリング）に保存されます。
- **メールは厳重に制限：** スクリプトは実行せず、外部から読み込むのは画像だけ。リーダー表示では、頼んだときだけ画像を表示します。
- **アシスタントはあなたが許可したときだけ。** 初期設定はオフで、ローカルのみ。アシスタントが読んだメールは、その提供元に送られます。
- **集めるのは匿名の利用カウントだけ：** 1日に何台のコンピュータがNimbraを開いたかを、アプリとシステムのバージョンとともに。あなた自身やメールについては何も送りません。**設定 › プライバシーとセキュリティ**でオフにできます。コードは[`src/usage.rs`](../../src/usage.rs)がすべてです。

テレメトリのイベントも含め、詳細は[プライバシーとセキュリティ](../../docs/privacy.md)にまとめています。

## ドキュメント

- [Nimbraの使い方](../../docs/guide.md)：読む、整理する、スヌーズ、ブロック、書く
- [キーボードショートカット](../../docs/keys.md)
- [メールの接続](../../docs/accounts.md)
- [プライバシーとセキュリティ](../../docs/privacy.md)
- [アシスタント（MCP）](../../docs/assistants.md)
- [Nimbraの開発](../../docs/development.md)と[テスト](../../docs/testing.md)

## コントリビュート

バグ修正は歓迎します。大きな変更の場合は、まずディスカッションを始めてください。実行方法と良い変更の条件は[CONTRIBUTING.md](../../CONTRIBUTING.md)に、翻訳の手伝い方は[翻訳](../../CONTRIBUTING.md#translations)にあります。セキュリティの問題を見つけたら、非公開で報告してください：[SECURITY.md](../../SECURITY.md)をご覧ください。質問やアイデアは[Discord](https://nimbra.me/discord)でどうぞ。

## ライセンス

[MIT](../../LICENSE)
