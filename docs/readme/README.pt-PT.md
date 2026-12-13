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
    <strong>Português (Portugal)</strong> ·
    <a href="README.md">Mais</a>
  </p>

  <p><strong>E-mail ultrarrápido. Sem excessos.</strong></p>

  <p>
    Um cliente de e-mail nativo para macOS, Windows e Linux, escrito em Rust e desenhado na GPU com <a href="https://www.gpui.rs">GPUI</a>.<br />
    Cada ação é uma tecla, o seu correio fica no seu computador e não tem nada que não tenha pedido.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 ou posterior" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 e 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 ou posterior" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Licença MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Funcionalidades</a> ·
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
    <img src="../../.github/assets/showcase-light.png" alt="A janela do Nimbra: a barra lateral com a caixa de entrada dividida, as caixas de correio e as etiquetas, a lista de conversas e um e-mail aberto." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Funcionalidades

- **Rápido por natureza.** Rust nativo desenhado na GPU, sem Electron. Abre diretamente no seu correio.
- **Uma tecla para tudo.** `E` concluído, `H` adiar, `R` responder, `/` pesquisar, e `⌘K` encontra qualquer ação.
- **Todas as contas numa só caixa de entrada.** Gmail, Microsoft, IMAP e JMAP, com uma só pesquisa em todas.
- **Caixa de entrada dividida.** Principal, Atualizações, Promoções e Social do Gmail, cada uma com a sua contagem.
- **Adiar e lembretes,** anular envio e enviar mais tarde, em todas as contas.
- **O seu correio fica no seu computador,** encriptado, e funciona offline.
- **Funciona com o seu assistente.** Claude, Cursor ou qualquer app MCP, nas contas que permitir.
- **Claro e escuro,** com os e-mails escurecidos a condizer.
- **Fala a sua língua,** a mesma do seu sistema.

[Tudo o que faz](../../docs/guide.md#features)

## Contas

| Conta | Como o Nimbra se liga |
| --- | --- |
| Gmail, Google Workspace | IMAP e SMTP com uma [palavra-passe de app](https://nimbra.me/help/app-passwords#gmail) enquanto a Google analisa o Nimbra; as contas que já iniciaram sessão com a Google mantêm a API do Gmail |
| Outlook.com, Hotmail, Microsoft 365 | IMAP e SMTP, com sessão iniciada na Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, qualquer servidor JMAP | JMAP, com um token de API ou a palavra-passe |
| iCloud, Yahoo, Zoho, qualquer outra | IMAP e SMTP, com a palavra-passe ou uma palavra-passe de app |

O correio novo chega de imediato quando o servidor o permite (IMAP IDLE, JMAP push), e só é transferido o que mudou (CONDSTORE). As palavras-passe e as sessões ficam no porta-chaves do seu sistema. Ainda não suportado: POP3 e servidores Exchange via EWS ou ActiveSync. [Ligar o seu correio](../../docs/accounts.md) tem os pormenores.

<a id="install"></a>

## Instalação

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download), ou `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 e 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). O Windows pode avisar de um fabricante desconhecido: escolha **Mais informações** e depois **Executar mesmo assim**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 e arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

O Nimbra atualiza-se sozinho nos três. Está em fase alfa: conte com algumas arestas por limar. [Ligar o seu correio](../../docs/accounts.md) cobre Gmail, Microsoft, IMAP e JMAP, o [CHANGELOG.md](../../CHANGELOG.md) tem as novidades e [Desenvolver o Nimbra](../../docs/development.md) explica como o compilar.

<a id="keys"></a>

## Teclas

| Tecla | Ação |
| --- | --- |
| `J` / `K` | Conversa seguinte / anterior |
| `E` | Marcar como concluído |
| `H` | Adiar |
| `R` / `C` | Responder / nova mensagem |
| `/` | Pesquisar |
| `⌘K` | Qualquer ação, escrevendo-a |
| `?` | Todos os atalhos |

Qualquer tecla pode ser alterada em **Definições › Atalhos**. A lista completa está em [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Privacidade

- **Nenhum servidor do Nimbra.** O Nimbra fala diretamente com os seus servidores de correio.
- **Encriptado em repouso,** com as sessões e a chave no Porta-chaves (o Gestor de Credenciais no Windows, o porta-chaves de sessão no Linux).
- **E-mails blindados:** sem scripts, nada remoto além de imagens e, no leitor, imagens só quando pede.
- **Assistentes só quando quiser.** Desligados por predefinição e apenas locais; o correio que um assistente lê vai para o fornecedor dele.
- **Apenas contagens de utilização anónimas:** quantos computadores abrem o Nimbra por dia, com a versão da app e do sistema. Nada sobre si ou o seu correio. Desative em **Definições › Privacidade e segurança**; [`src/usage.rs`](../../src/usage.rs) é todo o código.

[Privacidade e segurança](../../docs/privacy.md) tem todos os pormenores, incluindo o evento de telemetria.

## Documentação

- [Utilizar o Nimbra](../../docs/guide.md): ler, organizar, adiar, bloquear, escrever
- [Atalhos de teclado](../../docs/keys.md)
- [Ligar o seu correio](../../docs/accounts.md)
- [Privacidade e segurança](../../docs/privacy.md)
- [Assistentes (MCP)](../../docs/assistants.md)
- [Desenvolver o Nimbra](../../docs/development.md) e [testes](../../docs/testing.md)

## Contribuir

As correções de erros são bem-vindas; para algo maior, abra primeiro uma discussão. O [CONTRIBUTING.md](../../CONTRIBUTING.md) explica como o executar e como é uma boa alteração, e [Traduções](../../CONTRIBUTING.md#translations), como ajudar a traduzir. Encontrou um problema de segurança? Comunique-o em privado: consulte o [SECURITY.md](../../SECURITY.md). Dúvidas ou ideias? Fale connosco no [Discord](https://nimbra.me/discord).

## Licença

[MIT](../../LICENSE)
