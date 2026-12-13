#!/usr/bin/env bash
# Builds Nimbra for Linux and packs it three ways, in dist/:
#
#   nimbra-<version>-linux-<arch>.tar.gz   the binary, desktop file, metainfo and icons, with
#                                          install.sh (into ~/.local, no root) and uninstall.sh;
#                                          it updates itself (src/update_linux.rs)
#   nimbra_<version>_<debarch>.deb         the same, installed into /usr (Ubuntu 24.04)
#   nimbra-<version>-1.<arch>.rpm          the same, installed into /usr (Fedora, openSUSE)
#
# A release build carries the Google and Microsoft sign-in clients and the usage counts'
# key, as the Mac one does (scripts/bundle-macos.sh): from the environment (CI passes the
# repository secrets), or with NIMBRA_RELEASE=1 from ~/.config/nimbra/oauth.env. The .deb and
# the .rpm add Nimbra's package source, and the system updates them; the tarball's Nimbra
# updates itself.
#
# NIMBRA_BINARY=<path> packs that binary and skips the build. CARGO_TARGET_DIR is honoured.
# Needs dpkg-deb for the .deb and rpmbuild for the .rpm (each is skipped without its tool).
set -euo pipefail
cd "$(dirname "$0")/.."

APP_ID=com.riangle.nimbra
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
ARCH="$(uname -m)"
DIST=dist

# Build-time settings for official builds (the usage-count key), kept outside the repo.
# Without the file the build sends no usage counts.
BUILD_ENV="${HOME}/.config/nimbra/build.env"
if [ -f "$BUILD_ENV" ]; then
  set -a
  # shellcheck disable=SC1090
  . "$BUILD_ENV"
  set +a
fi

# The sign-in clients, read from oauth.env line by line and never run as a script, unless
# the environment already has them (as in CI).
OAUTH_ENV="${HOME}/.config/nimbra/oauth.env"
if [ "${NIMBRA_RELEASE:-}" = "1" ] && [ -z "${NIMBRA_BUILTIN_GOOGLE_CLIENT_ID:-}" ] && [ -f "$OAUTH_ENV" ]; then
  oauth_value() {
    sed -n "s/^[[:space:]]*$1[[:space:]]*=[[:space:]]*//p" "$OAUTH_ENV" | head -1 | tr -d '"'
  }
  export NIMBRA_BUILTIN_GOOGLE_CLIENT_ID="$(oauth_value NIMBRA_GOOGLE_CLIENT_ID)"
  export NIMBRA_BUILTIN_GOOGLE_CLIENT_SECRET="$(oauth_value NIMBRA_GOOGLE_CLIENT_SECRET)"
  export NIMBRA_BUILTIN_MICROSOFT_CLIENT_ID="$(oauth_value NIMBRA_MICROSOFT_CLIENT_ID)"
fi
if [ "${NIMBRA_RELEASE:-}" = "1" ]; then
  for name in NIMBRA_BUILTIN_GOOGLE_CLIENT_ID NIMBRA_BUILTIN_GOOGLE_CLIENT_SECRET NIMBRA_BUILTIN_MICROSOFT_CLIENT_ID; do
    [ -n "${!name:-}" ] || { echo "error: $name is empty: set it or check $OAUTH_ENV" >&2; exit 1; }
  done
  echo "Including the Google and Microsoft sign-in clients"
  # Release builds look for new versions in the website's manifest; the system installs
  # them from the APT or DNF repository (src/update_linux.rs). Others never.
  export NIMBRA_UPDATE_FEED="${NIMBRA_UPDATE_FEED:-https://nimbra.me/releases/latest.json}"
fi

if [ -n "${NIMBRA_BINARY:-}" ]; then
  BINARY="$NIMBRA_BINARY"
  echo "Packing $BINARY (no build)"
else
  scripts/gpui-patch.sh sync
  cargo build --release
  BINARY="${CARGO_TARGET_DIR:-target}/release/nimbra"
fi
[ -x "$BINARY" ] || { echo "error: no binary at $BINARY" >&2; exit 1; }

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$DIST"

# Lays out <root>/<prefix>: bin/nimbra and the share/ files, as they install.
lay_out() {
  local root=$1
  install -Dm755 "$BINARY" "$root/bin/nimbra"
  # The assistants' helper (`src/bin/nimbra-mcp.rs`), built beside the app.
  install -Dm755 "$(dirname "$BINARY")/nimbra-mcp" "$root/bin/nimbra-mcp"
  if command -v strip >/dev/null; then
    strip --strip-unneeded "$root/bin/nimbra" "$root/bin/nimbra-mcp"
  fi
  install -Dm644 "linux/$APP_ID.desktop" "$root/share/applications/$APP_ID.desktop"
  install -Dm644 "linux/$APP_ID.metainfo.xml" "$root/share/metainfo/$APP_ID.metainfo.xml"
  local icon size
  for icon in linux/icons/*/"$APP_ID.png"; do
    size="$(basename "$(dirname "$icon")")"
    install -Dm644 "$icon" "$root/share/icons/hicolor/$size/apps/$APP_ID.png"
  done
}

# The tarball.
name="nimbra-$VERSION-linux-$ARCH"
tree="$scratch/$name"
lay_out "$tree"
install -m644 LICENSE "$tree/LICENSE"

cat >"$tree/install.sh" <<'EOF'
#!/usr/bin/env bash
# Installs Nimbra for this user only, into ~/.local (or PREFIX), with no root. It updates
# itself there.
# Nimbra needs WebKitGTK 4.1 and GTK 3, which most desktops have; on Ubuntu or Debian:
#   sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0 libxkbcommon-x11-0 libvulkan1
set -euo pipefail
cd "$(dirname "$0")"
PREFIX="${PREFIX:-$HOME/.local}"
APP_ID=com.riangle.nimbra

install -Dm755 bin/nimbra "$PREFIX/bin/nimbra"
install -Dm755 bin/nimbra-mcp "$PREFIX/bin/nimbra-mcp"
# The launcher runs the binary by its full path: ~/.local/bin is not always on the PATH
# the desktop starts apps with.
mkdir -p "$PREFIX/share/applications"
sed "s|^Exec=nimbra |Exec=$PREFIX/bin/nimbra |" "share/applications/$APP_ID.desktop" \
  >"$PREFIX/share/applications/$APP_ID.desktop"
chmod 644 "$PREFIX/share/applications/$APP_ID.desktop"
install -Dm644 "share/metainfo/$APP_ID.metainfo.xml" "$PREFIX/share/metainfo/$APP_ID.metainfo.xml"
for icon in share/icons/hicolor/*/apps/"$APP_ID.png"; do
  install -Dm644 "$icon" "$PREFIX/$icon"
done

if command -v update-desktop-database >/dev/null; then
  update-desktop-database -q "$PREFIX/share/applications" || true
fi
if command -v gtk-update-icon-cache >/dev/null; then
  gtk-update-icon-cache -q -t "$PREFIX/share/icons/hicolor" || true
fi
echo "Nimbra is installed in $PREFIX. Uninstall with ./uninstall.sh"
EOF

cat >"$tree/uninstall.sh" <<'EOF'
#!/usr/bin/env bash
# Takes away what install.sh put in ~/.local (or PREFIX). Mail and settings stay, in
# ~/.local/share/nimbra.
set -euo pipefail
PREFIX="${PREFIX:-$HOME/.local}"
APP_ID=com.riangle.nimbra

rm -f "$PREFIX/bin/nimbra" "$PREFIX/bin/nimbra-mcp" \
  "$PREFIX/share/applications/$APP_ID.desktop" \
  "$PREFIX/share/metainfo/$APP_ID.metainfo.xml" \
  "$PREFIX"/share/icons/hicolor/*/apps/"$APP_ID.png"

if command -v update-desktop-database >/dev/null; then
  update-desktop-database -q "$PREFIX/share/applications" || true
fi
if command -v gtk-update-icon-cache >/dev/null && [ -d "$PREFIX/share/icons/hicolor" ]; then
  gtk-update-icon-cache -q -t "$PREFIX/share/icons/hicolor" || true
fi
echo "Nimbra is uninstalled from $PREFIX"
EOF
chmod 755 "$tree/install.sh" "$tree/uninstall.sh"

tarball="$DIST/$name.tar.gz"
tar -C "$scratch" --owner=0 --group=0 --numeric-owner -czf "$tarball" "$name"
echo "$tarball"

# The .deb.
pack_deb() {
debarch="$(dpkg --print-architecture)"
root="$scratch/deb"
lay_out "$root/usr"
install -Dm644 LICENSE "$root/usr/share/doc/nimbra/copyright"
# Nimbra's package source (nimbra.me/apt, served from the GitHub releases by the website) and
# the key its index is signed with, so the system's updates bring new versions. The source
# is a conffile: one the person edits or removes stays as they left it.
install -Dm644 linux/nimbra-archive-keyring.gpg "$root/usr/share/keyrings/nimbra-archive-keyring.gpg"
mkdir -p "$root/etc/apt/sources.list.d"
cat >"$root/etc/apt/sources.list.d/nimbra.sources" <<EOF
Types: deb
URIs: https://nimbra.me/apt
Suites: stable
Components: main
Architectures: $debarch
Signed-By: /usr/share/keyrings/nimbra-archive-keyring.gpg
EOF
chmod 644 "$root/etc/apt/sources.list.d/nimbra.sources"
mkdir -p "$root/DEBIAN"
echo /etc/apt/sources.list.d/nimbra.sources >"$root/DEBIAN/conffiles"
# dpkg's triggers refresh the desktop database and the icon cache: no maintainer scripts.
# The t64 names are Ubuntu 24.04's; each also provides the older name.
cat >"$root/DEBIAN/control" <<EOF
Package: nimbra
Version: $VERSION
Architecture: $debarch
Maintainer: Nimbra <hello@nimbra.me>
Installed-Size: $(du -sk "$root/usr" "$root/etc" | awk '{s+=$1} END {print s}')
Depends: libc6 (>= 2.39), libwebkit2gtk-4.1-0, libgtk-3-0t64 | libgtk-3-0, libxkbcommon0, libxkbcommon-x11-0, libxcb1, libvulkan1, libssl3t64 | libssl3, libfontconfig1, libfreetype6
Recommends: mesa-vulkan-drivers, packagekit
Section: mail
Priority: optional
Homepage: https://nimbra.me
Description: A calm, fast email client
 A native email client written in Rust and drawn on the GPU. Every action is
 one key, your mail stays on your computer, and there is nothing in it you did
 not ask for. Gmail, Microsoft and any IMAP account, split inbox, snooze and
 reminders.
EOF
deb="$DIST/nimbra_${VERSION}_${debarch}.deb"
dpkg-deb --build --root-owner-group -Zxz "$root" "$deb" >/dev/null
echo "$deb"
}

# The .rpm: the same files in /usr, and Nimbra's package source (nimbra.me/rpm, served from
# the GitHub releases by the website, its packages signed with the APT repository's key), so
# dnf, zypper and GNOME Software bring new versions. dnf takes the key from the source's
# gpgkey= the first time it updates from it: rpm cannot import a key while installing a
# package (its database is locked). openSUSE reads its sources from /etc/zypp/repos.d, so
# the package writes that one when zypper is there and leaves Fedora's alone. rpmbuild reads
# the libraries the binary links from the binary itself (libwebkit2gtk-4.1.so.0()(64bit) and
# so on), so the one package installs on Fedora and openSUSE alike, whatever each names its
# packages. Vulkan and fontconfig are opened at run time, so they are named here.
# metadata_expire=1h: dnf reads the source's lists again after an hour, not its default 48
# hours, so a new version is seen soon after its release (the lists are a few kilobytes).
pack_rpm() {
local top="$scratch/rpmbuild" tree="$scratch/rpm"
lay_out "$tree/usr"
install -Dm644 LICENSE "$tree/usr/share/licenses/nimbra/LICENSE"
install -Dm644 linux/nimbra-archive-key.asc "$tree/usr/share/nimbra/nimbra.asc"
mkdir -p "$tree/etc/yum.repos.d" "$top"
cat >"$tree/etc/yum.repos.d/nimbra.repo" <<'EOF'
[nimbra]
name=Nimbra
baseurl=https://nimbra.me/rpm/$basearch
enabled=1
gpgcheck=1
repo_gpgcheck=1
gpgkey=file:///usr/share/nimbra/nimbra.asc
metadata_expire=1h
EOF
chmod 644 "$tree/etc/yum.repos.d/nimbra.repo"
cat >"$top/nimbra.spec" <<EOF
Name: nimbra
Version: $VERSION
Release: 1
Summary: A calm, fast email client
License: MIT
URL: https://nimbra.me
Requires: libvulkan.so.1()(64bit)
Requires: libfontconfig.so.1()(64bit)
# Packed from a binary already built and stripped: no debug package, no build-id links,
# and none of the distribution's post-install steps.
%global debug_package %{nil}
%global _build_id_links none
%global __spec_install_post %{nil}

%description
A native email client written in Rust and drawn on the GPU. Every action is one key, your
mail stays on your computer, and there is nothing in it you did not ask for. Gmail,
Microsoft and any IMAP account, split inbox, snooze and reminders.

%install
cp -a "$tree/." "%{buildroot}/"

# openSUSE: the same source for zypper, unless one is there already (left as the person
# left it). Taken away with the package.
%post
if [ -d /etc/zypp/repos.d ] && [ ! -e /etc/zypp/repos.d/nimbra.repo ]; then
  sed 's/^enabled=1\$/enabled=1\ntype=rpm-md\nautorefresh=1/' /etc/yum.repos.d/nimbra.repo \
    >/etc/zypp/repos.d/nimbra.repo || :
fi

%postun
if [ "\$1" = 0 ]; then
  rm -f /etc/zypp/repos.d/nimbra.repo
fi

%files
%license /usr/share/licenses/nimbra/LICENSE
%config(noreplace) /etc/yum.repos.d/nimbra.repo
/usr/share/nimbra/nimbra.asc
/usr/bin/nimbra
/usr/bin/nimbra-mcp
/usr/share/applications/$APP_ID.desktop
/usr/share/metainfo/$APP_ID.metainfo.xml
/usr/share/icons/hicolor/*/apps/$APP_ID.png
EOF
rpmbuild -bb --quiet --target "$ARCH" --define "_topdir $top" "$top/nimbra.spec" >/dev/null
local rpm="$DIST/nimbra-$VERSION-1.$ARCH.rpm"
mv "$top/RPMS/$ARCH/nimbra-$VERSION-1.$ARCH.rpm" "$rpm"
echo "$rpm"
}

if command -v dpkg-deb >/dev/null; then
  pack_deb
else
  echo "dpkg-deb not found: no .deb" >&2
fi
if command -v rpmbuild >/dev/null; then
  pack_rpm
else
  echo "rpmbuild not found: no .rpm" >&2
fi
