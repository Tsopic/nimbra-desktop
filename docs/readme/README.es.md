<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/icon-dark.png" />
    <img src="../../.github/assets/icon-light.png" alt="Nimbra" width="128" height="128" />
  </picture>

  <h1>Nimbra</h1>

  <p>
    <a href="../../README.md">English</a> ·
    <strong>Español</strong> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.pt-BR.md">Português (Brasil)</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh-Hans.md">简体中文</a> ·
    <a href="README.md">Más</a>
  </p>

  <p><strong>Correo ultrarrápido. Sin lastre.</strong></p>

  <p>
    Un cliente de correo nativo para macOS, Windows y Linux, escrito en Rust y dibujado en la GPU con <a href="https://www.gpui.rs">GPUI</a>.<br />
    Cada acción es una tecla, tu correo se queda en tu equipo y no trae nada que no hayas pedido.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 o posterior" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 y 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 o posterior" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="Licencia MIT" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Funciones</a> ·
    <a href="#install">Instalar</a> ·
    <a href="#keys">Teclas</a> ·
    <a href="#privacy">Privacidad</a> ·
    <a href="../../docs/guide.md">Guía</a> ·
    <a href="../../CONTRIBUTING.md">Contribuir</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../.github/assets/showcase-dark.png" />
    <img src="../../.github/assets/showcase-light.png" alt="La ventana de Nimbra: la barra lateral con la bandeja dividida, los buzones y las etiquetas, la lista de conversaciones y un correo abierto." width="100%" />
  </picture>
</p>

<a id="features"></a>

## Funciones

- **Rápido por naturaleza.** Rust nativo dibujado en la GPU, sin Electron. Se abre directamente en tu correo.
- **Una tecla para todo.** `E` hecho, `H` posponer, `R` responder, `/` buscar, y `⌘K` encuentra cualquier acción.
- **Todas las cuentas en una bandeja.** Gmail, Microsoft, IMAP y JMAP, con una sola búsqueda para todas.
- **Bandeja dividida.** Principal, Notificaciones, Promociones y Social de Gmail, cada una con su propio contador.
- **Posponer y recordatorios,** deshacer envío y enviar más tarde, en todas las cuentas.
- **Tu correo se queda en tu equipo,** cifrado, y funciona sin conexión.
- **Funciona con tu asistente.** Claude, Cursor o cualquier app MCP, en las cuentas que permitas.
- **Claro y oscuro,** con los correos oscurecidos a juego.
- **Habla tu idioma,** el mismo que tu sistema.

[Todo lo que hace](../../docs/guide.md#features)

## Cuentas

| Cuenta | Cómo se conecta Nimbra |
| --- | --- |
| Gmail, Google Workspace | IMAP y SMTP con una [contraseña de aplicación](https://nimbra.me/help/app-passwords#gmail) mientras Google revisa Nimbra; las cuentas que ya iniciaron sesión con Google siguen con la API de Gmail |
| Outlook.com, Hotmail, Microsoft 365 | IMAP y SMTP, con inicio de sesión de Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, cualquier servidor JMAP | JMAP, con un token de API o la contraseña |
| iCloud, Yahoo, Zoho, cualquier otra | IMAP y SMTP, con la contraseña o una contraseña de aplicación |

El correo nuevo llega al instante donde el servidor lo permite (IMAP IDLE, JMAP push), y solo se descarga lo que ha cambiado (CONDSTORE). Las contraseñas y los inicios de sesión se quedan en el llavero de tu sistema. Aún no se admiten: POP3 y los servidores Exchange mediante EWS o ActiveSync. [Conectar tu correo](../../docs/accounts.md) tiene los detalles.

<a id="install"></a>

## Instalar

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download), o `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 y 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Puede que Windows avise de un editor desconocido: elige **Más información** y después **Ejecutar de todas formas**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 y arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`

Nimbra se actualiza solo en los tres. Está en fase alfa: cuenta con algunas asperezas. [Conectar tu correo](../../docs/accounts.md) cubre Gmail, Microsoft, IMAP y JMAP, [CHANGELOG.md](../../CHANGELOG.md) tiene las novedades y [Desarrollar Nimbra](../../docs/development.md) explica cómo compilarlo tú mismo.

<a id="keys"></a>

## Teclas

| Tecla | Acción |
| --- | --- |
| `J` / `K` | Conversación siguiente / anterior |
| `E` | Marcar como hecho |
| `H` | Posponer |
| `R` / `C` | Responder / nuevo mensaje |
| `/` | Buscar |
| `⌘K` | Cualquier acción, escribiéndola |
| `?` | Todos los atajos |

Puedes cambiar cualquier tecla en **Ajustes › Atajos**. La lista completa está en [docs/keys.md](../../docs/keys.md).

<a id="privacy"></a>

## Privacidad

- **Sin servidor de Nimbra.** Nimbra habla directamente con tus servidores de correo.
- **Cifrado en reposo,** con los inicios de sesión y la clave en el llavero (el Administrador de credenciales en Windows, el anillo de claves de inicio de sesión en Linux).
- **Correo blindado:** sin scripts, nada remoto salvo imágenes y, en el lector, imágenes solo cuando las pides.
- **Asistentes solo cuando tú digas.** Desactivados por defecto y solo en local; el correo que lee un asistente va a su proveedor.
- **Solo recuentos de uso anónimos:** cuántos equipos abren Nimbra cada día, con la versión de la app y del sistema. Nada sobre ti ni sobre tu correo. Desactívalo en **Ajustes › Privacidad y seguridad**; [`src/usage.rs`](../../src/usage.rs) es todo el código.

[Privacidad y seguridad](../../docs/privacy.md) tiene todos los detalles, incluido el evento de telemetría.

## Documentación

- [Usar Nimbra](../../docs/guide.md): leer, organizar, posponer, bloquear, escribir
- [Atajos de teclado](../../docs/keys.md)
- [Conectar tu correo](../../docs/accounts.md)
- [Privacidad y seguridad](../../docs/privacy.md)
- [Asistentes (MCP)](../../docs/assistants.md)
- [Desarrollar Nimbra](../../docs/development.md) y [pruebas](../../docs/testing.md)

## Contribuir

Las correcciones de errores son bienvenidas; para algo más grande, abre primero una discusión. [CONTRIBUTING.md](../../CONTRIBUTING.md) explica cómo ejecutarlo y cómo es un buen cambio, y [Traducciones](../../CONTRIBUTING.md#translations), cómo ayudar a traducir. ¿Has encontrado un problema de seguridad? Infórmalo en privado: consulta [SECURITY.md](../../SECURITY.md). ¿Preguntas o ideas? Habla con nosotros en [Discord](https://nimbra.me/discord).

## Licencia

[MIT](../../LICENSE)
