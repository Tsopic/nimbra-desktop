# Platforms

Nimbra is built for macOS first. The same code builds for Windows (a work in progress on
the `poc/windows` branch), and Linux is the next system it should run on. This page says how
the app keeps one codebase across them, and what each part does on each system.

## The rule: the app says what, a platform file says how

Screens, settings, mail and keys are written once. Whatever differs between systems sits
behind a small module with one function or type per capability, and the system-specific
code lives in that module only:

- **One module per capability.** The rest of the app calls `folders::data()`,
  `webview::HtmlView::place(...)` or `t!("key")` and never asks which system it is on.
- **`cfg` inside the module, not at the call site.** A screen does not grow
  `#[cfg(target_os = "windows")]` branches. When a capability has no equivalent on a
  system, its module gives a version that does nothing, or the closest fallback, with the
  same signature.
- **A file per platform when the code is large.** `src/webview/` has `mod.rs` (what every
  platform shares, and the contract each one keeps), `macos.rs`, `windows.rs` and
  `other.rs` (the fallback for systems with no version yet). Small differences stay in one
  file with `cfg` on the few lines that differ (`src/folders.rs`).
- **macOS behaviour does not change** to make room for another system. A platform file
  matches the Mac's behaviour with its own system's means. Shared code that is moved out
  of a Mac file must compute the same results (keep or add a test that says so).
- **Tests run on every system's CI.** A test that spells out something that differs by
  system (a key's label, a binding) states the expectation per system, or is marked
  `#[cfg(target_os = "macos")]` with a twin for the others.

Linux runs on X11 (XWayland under a Wayland session), with WebKitGTK for the emails and the
editor; see "Building and testing on Linux" below.

## What differs, and where

| Capability | Module | macOS | Windows | Linux |
| --- | --- | --- | --- | --- |
| App folders | `src/folders.rs` | `~/Library/Application Support`, `~/Library/Caches` | `%APPDATA%`, `%LOCALAPPDATA%` | XDG folders |
| Sign-ins | nimbra-core (`keyring`) | Keychain | Credential Manager | the Secret Service (GNOME Keyring, KWallet) |
| Words that name the computer | `locales/<id>/platform/` (`src/i18n.rs`) | this Mac, the Keychain, ⌘ | this PC, Credential Manager, Ctrl | this computer, the login keyring, Ctrl |
| Key labels | `src/shortcuts.rs` (`shown`, `glyph`) | ⇧⌘B | Ctrl+Shift+B | as Windows |
| `cmd` in key bindings | GPUI (`patches/gpui.patch`) | ⌘ | Ctrl | Ctrl |
| Emails in their own formatting | `src/webview/` | WKWebView | WebView2 | WebKitGTK (`linux.rs`), in an X11 window inside GPUI's |
| Message editor | `src/editor.rs` | WKWebView | WebView2 | WebKitGTK |
| System events (links, wake, appearance) | `src/integration.rs`, `src/freedesktop.rs` | AppKit | not yet | logind, NetworkManager, the Settings portal; the appearance from GPUI |
| Notifications | `src/notify.rs`, `src/notify_windows.rs`, `src/freedesktop.rs` | UserNotifications | toasts; a click comes back as a `nimbra:` link | Desktop Notifications over D-Bus (`freedesktop::notifications`) |
| Unread count on the app's icon | `src/system.rs`, `src/taskbar.rs`, `src/freedesktop.rs` | the Dock's badge | a red count over the taskbar button | Unity's LauncherEntry signal (GNOME's dock, KDE, Plank) |
| Open at login | `src/system.rs`, `src/freedesktop.rs` | Login Items | not yet | an XDG autostart entry (the Background portal in Flatpak) |
| Sidebar glass | `src/blur.rs`, `src/wallpaper.rs` | blurred wallpaper | flat | flat |
| Updates | `src/update.rs`, `src/update_windows.rs` | the DMG, checked by its Developer ID signature | the installer, checked by Nimbra's own Ed25519 signature | the package manager or Flatpak |
| Apple Contacts | `src/system_contacts.rs` | Contacts framework | none | none |
| Window frame and title bar | `src/main.rs`, GPUI | the app's own | the system's | the system's |
| One copy running | `src/one_instance.rs` | macOS's own | a named mutex; a second launch brings the first forward | a Unix socket in `$XDG_RUNTIME_DIR`; a second launch hands over its `mailto:` link |
| Another app icon (Settings › Appearance) | `src/app_icon.rs` | the Dock's, kept while closed by the Dock tile plug-in (`macos/DockTile`) | not offered | not offered |
| Icon and version of the program | `build.rs`, `assets/windows/nimbra.ico` | the bundle (`scripts/bundle-macos.sh`) | resources in nimbra.exe | the desktop file and icons (`linux/`) |
| Installing | `scripts/bundle-macos.sh`, `windows/installer.iss` | a DMG | an installer for this user (Inno Setup) | a .deb, an .rpm, a tarball, an AppImage and a Flatpak manifest (`scripts/bundle-linux.sh`, `scripts/appimage.sh`, `linux/`) |

## Emails in their own formatting

`src/webview/mod.rs` lists what every platform's view must do. How each system does it:

| What | macOS (`macos.rs`) | Windows (`windows.rs`) | Linux (`linux.rs`) |
| --- | --- | --- | --- |
| The mail's scripts | blocked by the page's policy, and the web view's JavaScript off | blocked by the page's policy (JavaScript is on for Nimbra's own scripts: WebView2 runs none of their listeners without it) | blocked by the page's policy, and WebKitGTK's page JavaScript off (`enable-javascript-markup`); Nimbra's own scripts still run |
| Remote content, forms, `<base>`, `<link>` | blocked by the page's policy (shared) | the same | the same |
| Links | a click goes to the browser, `mailto:` to Nimbra's composer, nothing else leaves (WebKit's navigation type) | the same (WebView2's `IsUserInitiated`) | the same (WebKitGTK's navigation type and user gesture) |
| Downloads, pop-ups | refused | refused | refused |
| Shown inside its column | a clipping view around the web view | the view window's region | the view's X11 window shaped to its part (X Shape) |
| What the app draws on top (a floating reply) | a mask with a click-through view | a hole in the region (clicks there reach the app) | a hole in its shape, rounded row by row |
| The sidebar sliding over it | the clip stops short of it | the region stops short of it | the shape stops short of it |
| Scrolling over it | up and down go to the conversation (AppKit) | the same (the page hands the wheel to the app) | the same (the page hands the wheel to the app) |
| Very tall emails | one view as tall as the email | a view at most 4000 pt tall, its page scrolled to the part on screen | as Windows |
| Theme | the view's appearance | DevTools media emulation, this view only | GTK's prefer-dark setting, which sets `prefers-color-scheme` |
| Darkening light mail | `dark_mail.js` in its own WebKit world, put in for pages to darken | `dark_mail.js` in every page, acting only on a page carrying this view's random mark | as Windows |
| Its picture while things move | WebKit snapshot (TIFF) | WebView2 preview capture (PNG) | WebKitGTK snapshot (PNG, through cairo) |
| Copy, print | WebKit's own | WebView2's own; the print page sets the paper's margins | WebKitGTK's own |
| Its process going | reported, the view is made again | the same | the same |

## Notifications on Windows

`src/notify_windows.rs` gives a toast what the Mac's banner has: the sender and subject, the
sender's picture in a circle, Archive and Mark as Read, one per thread (shown again, it
replaces the one before), grouped by account, taken away when the thread is read or
archived in Nimbra, and Nimbra's own chime.

- Nimbra names itself to Windows at start, for this user (`HKCU`): its toasts' name and
  icon under the id `com.riangle.nimbra` (the Start menu shortcut carries the same id),
  and the `nimbra:` link a toast opens. The installer takes both away on uninstall.
- A click opens that link. Windows starts `nimbra.exe` with it; a second Nimbra hands it
  to the running one through a message-only window and ends. The link carries a random key
  kept in `%APPDATA%\Nimbra\notification-key`, and a link without it only brings Nimbra
  forward, so a web page opening `nimbra:` links can't archive anything.
- Windows plays only its own sounds for an app outside the Store, so the toast is silent
  and Nimbra plays `assets/sounds/mail.wav` itself, unless Windows is in Do not disturb, a
  presentation or a full-screen game.
- Settings › Notifications says when Windows has turned Nimbra's toasts off (Settings ›
  System › Notifications).

## Building and testing on Windows

CI builds, lints and tests on `windows-latest` (`.github/workflows/windows.yml`) and
uploads `nimbra.exe` (unsigned). Building on a PC needs Rust (MSVC), the Visual Studio Build
Tools, Strawberry Perl and NASM: `cargo build --release --features vendored-openssl`. From a Mac, `cargo xwin clippy --target x86_64-pc-windows-msvc` type-checks
the Windows build without linking it.

### Installer

CI builds `Nimbra-Setup-<version>.exe` from `windows/installer.iss` (Inno Setup 6) and
uploads it as `nimbra-windows-setup`. It installs for the signed-in user only, in
`%LOCALAPPDATA%\Programs\Nimbra`, so it needs no administrator password, and adds Nimbra to
the Start menu (a desktop shortcut if chosen) and to Settings > Apps for uninstalling.
Mail and settings stay in `%APPDATA%\Nimbra` and are kept when Nimbra is uninstalled.

- Like the Mac release, the build carries the Google and Microsoft sign-in clients and the
  usage counts' write-only key, from the repository secrets `NIMBRA_GOOGLE_CLIENT_ID`,
  `NIMBRA_GOOGLE_CLIENT_SECRET`, `NIMBRA_MICROSOFT_CLIENT_ID` and `NIMBRA_POSTHOG_KEY` (the
  same values as `~/.config/nimbra/oauth.env` and `build.env`). Launches are counted with
  `os` = `windows`, Mac ones with `macos` (`src/usage.rs`).
- `nimbra.exe` is built with the C runtime inside (`+crt-static`), so no Visual C++
  Redistributable is needed.
- WebView2 is part of Windows 11. On a PC without it, the installer runs Microsoft's
  WebView2 setup, which CI downloads and checks is signed by Microsoft.
- A running Nimbra is asked to quit before its files are replaced, so the same installer
  updates it (`/VERYSILENT` for the updater, with `/RELAUNCH=1` to open it again after).
- Not yet: registering Nimbra as the mail app for `mailto:` links. A link would need to
  reach a Nimbra already running, not only start one.

To build it on a PC: install Inno Setup 6, put `nimbra.exe` and `MicrosoftEdgeWebview2Setup.exe`
in a folder, then `ISCC /DAppVersion=<version> /DSourceDir=<folder> windows\installer.iss`.
Signing, when it is set up, signs `nimbra.exe` before it goes into the installer, and then
the installer.

### Updates

A Windows build updates itself like the Mac app, every few hours and from Settings, but
from a feed of its own: `latest-windows.json` on the newest (not pre-) GitHub release,
read through `releases/latest/download/`. The Mac's `latest.json` and its feed on
nimbra.me are unchanged.

- On a release tag, the `publish` job in `.github/workflows/windows.yml` attaches
  `Nimbra-Setup-<version>.exe`, a copy named `Nimbra-Setup.exe` (the website's download,
  through `releases/latest/download/`) and `latest-windows.json` to the release, and adds
  both installers to its `SHA256SUMS.txt`. The manifest holds
  the version, the installer's address and SHA-256, and an Ed25519 signature of
  `nimbra-windows-update\nversion=<version>\nsha256=<sha256>\n`. The job waits for
  the macOS release workflow to make the release first. The tag only builds once this workflow is
  on the tagged commit (main).
- The private key is the `NIMBRA_WINDOWS_UPDATE_KEY` secret of the `windows-release`
  environment, seen by that job only and only for a release tag, with a copy kept off the repo
  by the owner ([Releasing](releasing.md#on-github)). The public key is built in (`KEY` in
  `src/update_windows.rs`). Losing the private key means a new key, and every PC
  installing the next version by hand once.
- Nimbra downloads the installer, keeps it only if the checksum and the signature match,
  and runs it quietly once it quits. Only a copy the installer put in place updates itself
  (it has `unins000.exe` beside it).
- This stands apart from Microsoft signing below: once that is on, the installer is
  signed as well, and the update check stays the same.

### Signing

Windows has no notarization: a signed `nimbra.exe` (Authenticode) shows Nimbra's name as its
publisher, and SmartScreen stops warning once signed downloads have built a reputation.
CI signs with Azure Artifact Signing (formerly Trusted Signing), where Microsoft holds the
key and checks who we are. Nothing secret is stored in the repo or in GitHub: the `sign`
job in `.github/workflows/windows.yml` signs in to Azure with GitHub's short-lived OIDC
token, and Azure accepts it only from this repo's `windows-signing` environment.

The job is off until the repository variable `WINDOWS_SIGNING` is `on`. To set it up:

1. In Azure, an Artifact Signing account and a Public Trust certificate profile, once the
   organization's identity validation is approved.
2. An app registration (Microsoft Entra ID) with a federated credential for GitHub:
   organization `nimbra-mail`, repository `desktop`, entity type Environment,
   environment `windows-signing`. Give it the **Artifact Signing Certificate Profile
   Signer** role on the certificate profile, and nothing else.
3. In GitHub, the `windows-signing` environment, limited to the branches that may sign
   (deployment branches), with secrets `AZURE_CLIENT_ID`, `AZURE_TENANT_ID` and
   `AZURE_SUBSCRIPTION_ID`, and variables `ARTIFACT_SIGNING_ENDPOINT` (the account's
   region, such as `https://weu.codesigning.azure.net/`), `ARTIFACT_SIGNING_ACCOUNT`
   and `ARTIFACT_SIGNING_PROFILE`.
4. The repository variable `WINDOWS_SIGNING` = `on`.

The signed file is uploaded as `nimbra-windows-signed`; the job fails unless Windows reads
its signature as valid and timestamped. An installer, once there is one, is signed the
same way after it is built.

## Building and testing on Linux

Nimbra on Linux draws through X11, and through XWayland in a Wayland session: GPUI is built
without its Wayland feature, so WebKitGTK 4.1 can be embedded in the app's window. It is
built and tested on Ubuntu 24.04. The build needs, from apt:

```sh
sudo apt install build-essential pkg-config cmake clang perl libssl-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libx11-dev libx11-xcb-dev \
  libxcb1-dev libxcb-shape0-dev libxcb-xfixes0-dev libvulkan-dev \
  libfontconfig-dev libfreetype-dev \
  libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev \
  libdbus-1-dev libzstd-dev
```

Then `scripts/gpui-patch.sh sync` once, and `cargo run` or `cargo build --release`, as on a
Mac. OpenSSL comes from the system (`libssl3`): no `vendored-openssl` here.

The interface's scale comes from `Xft.dpi` (192 is 2×), or `GPUI_X11_SCALE_FACTOR` when set.
Under XWayland with neither, it is 1, as for GTK and Qt apps: XWayland gives each monitor's
physical size, not the scale the desktop was set to (`patches/gpui.patch`).

In a virtual machine with a virtio GPU (render node vendor `0x1af4`: QEMU, UTM), Mesa's virgl
OpenGL driver passes GPUI's surface check but never presents a frame, so the window would stay
empty. `main` sets `LIBGL_ALWAYS_SOFTWARE=1` there (software OpenGL, llvmpipe), unless it is
set already, and logs it (Settings › Diagnostics). A VM Vulkan driver (Venus) is still taken
first when there is one. Physical hardware never reports that vendor, so nothing changes there.

CI builds, lints and tests on `ubuntu-24.04` (x86_64) and `ubuntu-24.04-arm` (arm64)
(`.github/workflows/linux.yml`). The tests need no display. Each build packs the .deb, the
.rpm and the tarball, checks the desktop file and the metainfo, installs the .deb to see its
dependencies resolve, and uploads them as `nimbra-linux-x86_64` and `nimbra-linux-aarch64`.
`check-rpm` then installs the .rpm in a `fedora:latest` container and checks that every
library the binary links resolves.

### Packages

`scripts/bundle-linux.sh` builds the release binary and packs it three ways, in `dist/`:

- `nimbra-<version>-linux-<arch>.tar.gz`: the binary, the desktop file, the metainfo and
  the icons, with `install.sh`, which installs for this user into `~/.local` (no root),
  and `uninstall.sh`. The installed desktop file runs the binary by its full path. It
  updates itself (see below).
- `nimbra_<version>_<debarch>.deb`: the same files in `/usr`, made with plain
  `dpkg-deb`. Its dependencies are Ubuntu 24.04's package names (WebKitGTK 4.1, GTK 3,
  xkbcommon, xcb, Vulkan, OpenSSL, fontconfig, FreeType). dpkg's own triggers refresh the
  desktop database and the icon cache.
- `nimbra-<version>-1.<arch>.rpm`: the same files in `/usr`, for Fedora (40 or later) and
  openSUSE Tumbleweed, made with `rpmbuild` (apt's `rpm` package on the Ubuntu runner).
  rpmbuild reads its dependencies from the binary, as library names
  (`libwebkit2gtk-4.1.so.0()(64bit)`), which both distributions resolve to their own
  packages; Vulkan and fontconfig, opened at run time, are named in the spec. It installs
  Nimbra's DNF repository (`/etc/yum.repos.d/nimbra.repo`, and on openSUSE the same in
  `/etc/zypp/repos.d`, written by its `%post` and removed with it) and the key
  (`/usr/share/nimbra/nimbra.asc`, a copy of `linux/nimbra-archive-key.asc`), so dnf,
  zypper and GNOME Software bring new versions. dnf imports the key from the repository's
  `gpgkey=` the first time it updates from it; rpm can't import one while it installs a
  package.

`scripts/appimage.sh` packs a binary as `nimbra-<version>-linux-<arch>.AppImage`: one file
that runs on most desktops with WebKitGTK, GTK, GLib and libsoup inside it (with linuxdeploy
and its GTK plugin, appimagetool and the AppImage runtime, each pinned to a version and its
SHA-256). CI's `appimage` job builds that binary again in an Ubuntu 22.04 container and packs
it there, with 22.04's WebKitGTK (which Ubuntu still updates), so it needs glibc 2.35, not
24.04's 2.39: Debian 12 and Ubuntu 22.04 run it too. From the system it takes only glibc
(2.35 or newer), the graphics drivers, X11 and Wayland's client libraries, fontconfig,
FreeType, and GnuTLS with p11-kit, so TLS finds each distribution's trusted certificates.
`linux/AppRun` starts it: it points GTK and GIO at the files inside, keeps the host's own
values as `NIMBRA_HOST_<name>`, and the programs Nimbra opens (a link's browser, an
attachment's app, the log folder) get those back (`restore_host_environment`, in the GPUI
patch), so they never load the AppImage's GTK. Links go through the system's `xdg-open`
there, not GIO, whose launcher (`gio-launch-desktop`) is not inside. WebKitGTK starts its helper processes from a
path built into the library; the script rewrites it to `././/lib/…`, which finds them from
the folder AppRun starts Nimbra in. `check-appimage` (`scripts/check-appimage.sh`) runs it on
Fedora, Debian 12 and 13, and openSUSE, and on Arch for x86_64, with no WebKitGTK or GTK installed:
every library resolves, and Nimbra starts with WebKit's processes.

On a release, `publish` also attaches Arch's `PKGBUILD` (`nimbra-bin`), written by
`scripts/pkgbuild.sh` with the tarballs' SHA-256s: `makepkg -si` with it installs that
version on Arch, Manjaro and EndeavourOS. Its dependencies are Arch's package names;
`openssl-3`, as Arch's `openssl` is OpenSSL 4. The same file goes to the AUR as
`nimbra-bin` (with `makepkg --printsrcinfo > .SRCINFO`) once it takes new accounts. The
same package, built by `scripts/arch-repo.sh`, is in Nimbra's pacman repository
(`https://nimbra.me/arch/$arch`, x86_64 and aarch64 for Arch Linux ARM: the package only
copies files, so the official x86_64 container makes both), which people add once (the downloads page
shows how); someone who installed with the PKGBUILD moves to it with `pacman -Syu`.

`NIMBRA_BINARY=<path>` packs a binary already built and skips the build. Like the Mac and
Windows releases, a release build carries the Google and Microsoft sign-in clients and the
usage counts' key: CI passes the repository secrets to its build step, and on a computer
`NIMBRA_RELEASE=1` reads them from `~/.config/nimbra/oauth.env`. Mail and settings live in
`~/.local/share/nimbra` (the XDG folders) and stay when Nimbra is uninstalled.

What the packages install comes from `linux/`:

- `com.riangle.nimbra.desktop`: the app's launcher. The id is the one the Mac bundle and
  Windows use, and the X11 window's class (`StartupWMClass`), so the dock matches the window
  to its icon. `Exec=nimbra %u` and `MimeType=x-scheme-handler/mailto;` let Nimbra be the
  mail app for `mailto:` links.
- `com.riangle.nimbra.metainfo.xml`: the AppStream entry software centers show. Add a
  `<release>` for each version. Check it with `appstreamcli validate --no-net`, and the
  desktop file with `desktop-file-validate`.
- `icons/<size>x<size>/com.riangle.nimbra.png`, from 16 to 512 px, made by
  `scripts/linux-icons.sh` from the app icon (`assets/AppIcon.icon`, through Icon Composer
  on a Mac). The PNGs are committed; run the script again when the icon changes.

On Linux the system updates the packages: the .deb adds Nimbra's APT repository (`https://nimbra.me/apt stable main`, signed with the key in `linux/nimbra-archive-keyring.gpg`), the .rpm its DNF repository (`https://nimbra.me/rpm/$basearch`), and on Arch people add its pacman repository (`https://nimbra.me/arch/$arch`), so the system's updates bring new versions. All three are signed with the one key (`DFD9 A1F5 CE28 3D88 4C38 6096 E9C5 9CB2 22B3 28D5`, in the `NIMBRA_APT_SIGNING_KEY` secret of the `linux-release` environment, see [Releasing](releasing.md#on-github)). In the app, the check reads the Mac's feed for the newest version only (`src/update_linux.rs`); for the .deb and the .rpm, **Update** asks PackageKit to install it from that source (trusted packages only; the desktop asks for the password), and a restart opens it. It refreshes the package lists first, and once more forced when the version isn't in them yet (dnf keeps lists it thinks are fresh; the .rpm's source sets `metadata_expire=1h`). A version the system installed meanwhile is offered as a restart too. At each release the Linux workflow signs the .rpm packages and the three indexes (`scripts/apt-index.sh`, `scripts/rpm-repo.sh`, `scripts/arch-repo.sh`) and attaches them to the GitHub Release; the website serves the indexes from the newest release that has them and redirects everything else there. Each index goes up after its packages, so it never names one not yet there.

The tarball's Nimbra updates itself, as on Windows: a copy outside `/usr`, `/app`, `/nix` and `/snap`, not in a Flatpak, in a folder the person can write to (`~/.local/bin` after `install.sh`). It reads `releases/latest/download/latest-linux-<machine>.json` on GitHub, which the publish job writes last: the version, the tarball for that machine, its SHA-256, and an Ed25519 signature of `nimbra-linux-update`, the machine, the version and the checksum, made with the Windows update key (`NIMBRA_WINDOWS_UPDATE_KEY`; the text is Linux's own, so a Windows signature never passes for it). The app checks the signature and the checksum, unpacks only `bin/nimbra` into `~/.cache/nimbra/update`, and once Nimbra quits the new binary is copied beside the old one and renamed over it, then opened if the person asked for a restart.

The AppImage updates itself the same way, when its runtime says which file it is (`APPIMAGE`, with this binary inside `APPDIR`) and that file's folder is writable. Its feed is `latest-appimage-<machine>.json`, signed over the same text with a `kind=appimage` line, so a tarball's signature never passes for an AppImage's, nor the other way. The new AppImage is checked, kept in `~/.cache/nimbra/update`, and once Nimbra quits copied beside the old file and renamed over it, under the old file's name.

On a release tag, the `publish` job in `.github/workflows/linux.yml` attaches both packages
for both architectures to the GitHub Release and adds them to its `SHA256SUMS.txt`, after
`scripts/release` has made the release. It and the Windows `publish` job edit that file one
at a time (a shared concurrency group).

`linux/com.riangle.nimbra.yml` is the Flatpak manifest: GNOME 51 runtime, Rust from
rust-lang.org (checked by SHA-256, as the SDK's rust-stable extension can trail GPUI's
minimum), X11 only. Flathub builds offline, so every crate comes from
`linux/cargo-sources.json`, which is not in the repo. Make it from Cargo.lock with
`flatpak-cargo-generator.py` (from github.com/flatpak/flatpak-builder-tools, `cargo/`)
whenever Cargo.lock changes, then build from the repo's root:

```sh
python3 flatpak-cargo-generator.py Cargo.lock -o linux/cargo-sources.json
flatpak install --user flathub org.gnome.Sdk//51
flatpak-builder --user --install --force-clean build-flatpak linux/com.riangle.nimbra.yml
```

The generator leaves out the patched GPUI (Cargo.lock names its crates by their paths),
so the manifest has each of GPUI 0.3.0's patched crates as a source of its own, checked by
the SHA-256s in `scripts/gpui-patch.sh`, and applies `patches/gpui.patch` to them before
building, as `sync` does. A build from the checkout carries no sign-in clients or usage key.

Flathub builds from its own repo, `flathub/com.riangle.nimbra`, which holds the manifest and
`cargo-sources.json` for the current release. After each release, make both with
`scripts/flathub.sh <version> <folder>` and open a pull request there with them; Flathub's
bot builds it, and merging publishes it. The script takes this manifest from the release's
tag, builds from that tag and commit instead of the checkout, and adds the Google and
Microsoft sign-in clients from `~/.config/nimbra/oauth.env`. They are public in that repo
on purpose: an installed app cannot keep a secret (both providers treat desktop clients as
public, and PKCE protects the sign-in), and every release binary already carries them. The
usage key stays out, and a Flathub build has no update feed: Flathub updates it.

The metainfo's screenshots are served by the website (`public/flathub/` in nimbra-mail/website,
at `https://nimbra.me/flathub/`), so they must be deployed before Flathub builds. They are
window captures on Fedora (GNOME) of the sample data: `NIMBRA_DEMO=1` with `NIMBRA_OPEN=0`
(dark and light) and `NIMBRA_SCREEN=zero`. Retake them when the window changes much.
