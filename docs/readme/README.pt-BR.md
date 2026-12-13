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
    <strong>Português (Brasil)</strong> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <a href="README.md">Mais</a>
  </p>

  <p><strong>E-mail ultrarrápido. Sem excessos.</strong></p>

  <p>
    Um cliente de e-mail nativo para macOS, Windows e Linux, escrito em Rust e desenhado na GPU com <a href="https://www.gpui.rs">GPUI</a>.<br />
    Cada ação é uma tecla, seus e-mails ficam no seu computador e não há nada nele que você não tenha pedido.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 ou mais recente" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 e 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 ou mais recente" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Licença MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Recursos</a> ·
    <a href="#install">Instalação</a> ·
    <a href="#keys">Teclas</a> ·
    <a href="#privacy">Privacidade</a> ·
    <a href="../../docs/guide.md">Guia</a> ·
    <a href="../../CONTRIBUTING.md">Contribuir</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="A janela do Nimbra: a barra lateral com a Caixa de Entrada Dividida, as caixas de correio e os marcadores, a lista de conversas e um e-mail aberto." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Recursos

- **Rápido por natureza.** Rust nativo desenhado na GPU, sem Electron. Abre direto nos seus e-mails.
- **Uma tecla para tudo.** `E` concluir, `H` adiar, `R` responder, `/` buscar, e `⌘K` encontra qualquer ação.
- **Todas as contas em uma caixa de entrada.** Gmail, Microsoft, IMAP e JMAP, com uma só busca em todas elas.
- **Caixa de Entrada Dividida.** Principal, Atualizações, Promoções e Social do Gmail, cada uma com sua própria contagem.
- **Adiar e lembretes,** desfazer envio e enviar mais tarde, em todas as contas.
- **Seus e-mails ficam no seu computador,** criptografados, e funcionam offline.
- **Funciona com o seu assistente.** Claude, Cursor ou qualquer app MCP, nas contas que você permitir.
- **Claro e escuro,** com os e-mails escurecidos para combinar.
- **Fala o seu idioma,** o mesmo do seu sistema.

[Tudo o que ele faz](../../docs/guide.md#features)

## Contas

| Conta | Como o Nimbra se conecta |
| --- | --- |
| Gmail, Google Workspace | IMAP e SMTP com uma [senha de app](https://nimbra.me/help/app-passwords#gmail) enquanto o Google analisa o Nimbra; contas que já entraram com o Google continuam com a API do Gmail |
| Outlook.com, Hotmail, Microsoft 365 | IMAP e SMTP, com login da Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, qualquer servidor JMAP | JMAP, com um token de API ou a senha |
| iCloud, Yahoo, Zoho, qualquer outro | IMAP e SMTP, com a senha ou uma senha de app |

Os e-mails novos chegam na hora quando o servidor permite (IMAP IDLE, JMAP push), e só o que mudou é baixado (CONDSTORE). Senhas e logins ficam no chaveiro do seu sistema. Ainda sem suporte: POP3 e servidores Exchange via EWS ou ActiveSync. [Conectar seu e-mail](../../docs/accounts.md) tem os detalhes.

<a id="install"></a>

## Instalação

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download), ou `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 e 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). O Windows pode avisar sobre um editor desconhecido: escolha **Mais informações** e depois **Executar assim mesmo**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 e arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

O Nimbra se atualiza sozinho nos três. Ele está em versão alfa: espere algumas arestas. [Conectar seu e-mail](../../docs/accounts.md) cobre Gmail, Microsoft, IMAP e JMAP, o [CHANGELOG.md](../../CHANGELOG.md) traz as novidades e [Desenvolver o Nimbra](../../docs/development.md) explica como compilá-lo você mesmo.

<a id="keys"></a>

## Teclas

| Tecla | Ação |
| --- | --- |
| `J` / `K` | Conversa seguinte / anterior |
| `E` | Concluir |
| `H` | Adiar |
| `R` / `C` | Responder / nova mensagem |
| `/` | Buscar |
| `⌘K` | Qualquer ação, digitando |
| `?` | Todos os atalhos |

Qualquer tecla pode ser alterada em **Ajustes › Atalhos**. A lista completa está em [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Privacidade

- **Nenhum servidor do Nimbra.** O Nimbra fala direto com os seus servidores de e-mail.
- **Criptografado em repouso,** com os logins e a chave nas Chaves (o Gerenciador de Credenciais no Windows, o chaveiro de login no Linux).
- **E-mails blindados:** sem scripts, nada remoto além de imagens e, no leitor, imagens só quando você pede.
- **Assistentes só quando você quiser.** Desligados por padrão e só locais; os e-mails que um assistente lê vão para o provedor dele.
- **Só contagens de uso anônimas:** quantos computadores abrem o Nimbra por dia, com a versão do app e do sistema. Nada sobre você ou seus e-mails. Desative em **Ajustes › Privacidade e Segurança**; [`src/usage.rs`](../../src/usage.rs) é todo o código.

[Privacidade e segurança](../../docs/privacy.md) tem todos os detalhes, incluindo o evento de telemetria.

## Documentação

- [Usar o Nimbra](../../docs/guide.md): ler, organizar, adiar, bloquear, escrever
- [Atalhos de teclado](../../docs/keys.md)
- [Conectar seu e-mail](../../docs/accounts.md)
- [Privacidade e segurança](../../docs/privacy.md)
- [Assistentes (MCP)](../../docs/assistants.md)
- [Desenvolver o Nimbra](../../docs/development.md) e [testes](../../docs/testing.md)

## Contribuir

Correções de bugs são bem-vindas; para algo maior, abra uma discussão antes. O [CONTRIBUTING.md](../../CONTRIBUTING.md) explica como rodar o app e como é uma boa mudança, e [Traduções](../../CONTRIBUTING.md#translations), como ajudar a traduzir. Encontrou um problema de segurança? Informe em particular: veja o [SECURITY.md](../../SECURITY.md). Dúvidas ou ideias? Fale com a gente no [Discord](https://nimbra.me/discord).

## Licença

[MIT](../../LICENSE)
