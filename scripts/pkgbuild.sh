#!/usr/bin/env bash
# Writes the PKGBUILD of `nimbra-bin` for Arch Linux (and Manjaro, EndeavourOS) to stdout:
# the release's tarballs, unpacked into /usr, each checked by its SHA-256.
#
#   scripts/pkgbuild.sh <version> <folder with both tarballs> > PKGBUILD
#
# The Linux workflow attaches it to every release, so on Arch:
#
#   curl -LO https://github.com/nimbra-mail/desktop/releases/latest/download/PKGBUILD
#   makepkg -si
#
# The same file goes to the AUR as nimbra-bin (with `makepkg --printsrcinfo > .SRCINFO`).
set -euo pipefail

version="${1:?usage: pkgbuild.sh <version> <folder>}"
folder="${2:?usage: pkgbuild.sh <version> <folder>}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "error: not a version: $version" >&2; exit 1; }

sum() {
  local file="$folder/nimbra-$version-linux-$1.tar.gz"
  [ -f "$file" ] || { echo "error: no $file" >&2; exit 1; }
  sha256sum "$file" | cut -d' ' -f1
}
x86_64="$(sum x86_64)"
aarch64="$(sum aarch64)"

cat <<EOF
# Maintainer: Nimbra <hello@nimbra.me>
# Made by scripts/pkgbuild.sh in github.com/nimbra-mail/desktop for each release.
pkgname=nimbra-bin
pkgver=$version
pkgrel=1
pkgdesc="A calm, fast email client"
arch=('x86_64' 'aarch64')
url="https://nimbra.me"
license=('MIT')
# The libraries the binary links (OpenSSL 3's libcrypto: Arch's openssl is 4), and Vulkan
# and fontconfig, which it opens at run time. WPE WebKit comes inside (/usr/lib/nimbra), with
# what it takes from the system: its sandbox (bubblewrap, xdg-dbus-proxy), TLS
# (glib-networking) and screen readers (at-spi2-core). Spell checking (Enchant, inside)
# reads the system's Hunspell dictionaries.
depends=('glibc' 'libgcc' 'libstdc++' 'glib2' 'libsoup3' 'libxkbcommon' 'libxkbcommon-x11'
         'libxcb' 'openssl-3' 'freetype2' 'fontconfig' 'vulkan-icd-loader' 'hicolor-icon-theme'
         'bubblewrap' 'xdg-dbus-proxy' 'glib-networking' 'at-spi2-core' 'libepoxy' 'libdrm'
         'expat' 'libgcrypt' 'libseccomp' 'libtasn1' 'libwebp' 'lcms2' 'sqlite' 'harfbuzz'
         'libpng' 'xz' 'zlib' 'mesa')
optdepends=('vulkan-driver: drawing on the GPU'
            'hunspell-en_us: spell checking in English (or another hunspell-* dictionary)'
            'org.freedesktop.secrets: keeping sign-ins (GNOME Keyring, KWallet)')
provides=('nimbra')
conflicts=('nimbra')
options=('!strip' '!debug')
source_x86_64=("https://github.com/nimbra-mail/desktop/releases/download/v\${pkgver}/nimbra-\${pkgver}-linux-x86_64.tar.gz")
source_aarch64=("https://github.com/nimbra-mail/desktop/releases/download/v\${pkgver}/nimbra-\${pkgver}-linux-aarch64.tar.gz")
sha256sums_x86_64=('$x86_64')
sha256sums_aarch64=('$aarch64')

package() {
  cd "nimbra-\${pkgver}-linux-\${CARCH}"
  install -Dm755 bin/nimbra "\$pkgdir/usr/bin/nimbra"
  install -Dm755 bin/nimbra-mcp "\$pkgdir/usr/bin/nimbra-mcp"
  if [ -d lib/nimbra ]; then
    install -d "\$pkgdir/usr/lib"
    cp -a lib/nimbra "\$pkgdir/usr/lib/nimbra"
  fi
  install -Dm644 share/applications/com.riangle.nimbra.desktop -t "\$pkgdir/usr/share/applications"
  install -Dm644 share/metainfo/com.riangle.nimbra.metainfo.xml -t "\$pkgdir/usr/share/metainfo"
  local icon
  for icon in share/icons/hicolor/*/apps/com.riangle.nimbra.png; do
    install -Dm644 "\$icon" "\$pkgdir/usr/\$icon"
  done
  install -Dm644 LICENSE -t "\$pkgdir/usr/share/licenses/\$pkgname"
}
EOF
