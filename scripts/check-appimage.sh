#!/usr/bin/env bash
# Runs the AppImage on a clean distribution with no WPE WebKit, as a desktop has it: only what the AppImage takes from the system (X11, Mesa's GL, EGL, GLES and
# Vulkan, fontconfig, GnuTLS, D-Bus, and bubblewrap and xdg-dbus-proxy for WPE WebKit's
# sandbox). Every library inside must resolve, and Nimbra must start with its web engine's
# processes from inside. Run as root in the distribution's container:
#
#   scripts/check-appimage.sh <fedora|debian|opensuse|arch> <the AppImage>
#
# debian is any Debian or Ubuntu.
set -euo pipefail
distro=$1
appimage="$(readlink -f "$2")"

case "$distro" in
  fedora)
    dnf -y -q install xorg-x11-server-Xvfb mesa-dri-drivers mesa-libEGL libglvnd-gles \
      mesa-vulkan-drivers vulkan-loader fontconfig dejavu-sans-fonts gnutls \
      libxkbcommon-x11 dbus-daemon procps-ng findutils bubblewrap xdg-dbus-proxy >/dev/null ;;
  debian)
    apt-get update -qq
    # GnuTLS is libgnutls30t64 from Debian 13 and Ubuntu 24.04, libgnutls30 before.
    gnutls=libgnutls30t64
    apt-cache show "$gnutls" >/dev/null 2>&1 || gnutls=libgnutls30
    DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends xvfb \
      libgl1-mesa-dri libegl1 libgles2 mesa-vulkan-drivers libvulkan1 fontconfig \
      fonts-dejavu-core "$gnutls" libxkbcommon-x11-0 dbus-daemon procps bubblewrap \
      xdg-dbus-proxy >/dev/null ;;
  opensuse)
    zypper -nq in xorg-x11-server-Xvfb Mesa-dri Mesa-libEGL1 Mesa-libGLESv2-2 libvulkan1 \
      libvulkan_lvp fontconfig dejavu-fonts libgnutls30 libxkbcommon-x11-0 dbus-1-daemon \
      dbus-1-tools procps findutils gawk bubblewrap xdg-dbus-proxy >/dev/null ;;
  arch)
    # pacman's own sandbox (Landlock) is refused inside a container.
    pacman -Syu --noconfirm --needed --disable-sandbox xorg-server-xvfb mesa vulkan-swrast \
      vulkan-icd-loader fontconfig ttf-dejavu gnutls libxkbcommon-x11 dbus procps-ng \
      findutils bubblewrap xdg-dbus-proxy >/dev/null ;;
  *) echo "error: unknown distribution $distro" >&2; exit 1 ;;
esac
if compgen -G '/usr/lib*/libWPEWebKit-2.0.so*' >/dev/null ||
  compgen -G '/usr/lib/*/libWPEWebKit-2.0.so*' >/dev/null; then
  echo "error: this $distro has WPE WebKit: the check would prove nothing" >&2
  exit 1
fi

work="$(mktemp -d)"
cd "$work"
"$appimage" --appimage-extract >/dev/null
root="$work/squashfs-root"

# Every library of every program and module inside resolves, from inside or the system.
# (ldd prints no "not found" for files that are not programs or libraries.)
missing=""
while IFS= read -r -d '' file; do
  found="$(LD_LIBRARY_PATH="$root/usr/lib" ldd "$file" 2>/dev/null | awk '/not found/{printf "%s ", $1}' || true)"
  [ -z "$found" ] || missing+="${file#"$root"/}: $found"$'\n'
done < <(find "$root/usr/bin" "$root/usr/lib" -type f -print0)
if [ -n "$missing" ]; then
  printf 'error: libraries not found on %s:\n%s' "$distro" "$missing" >&2
  exit 1
fi
echo "Every library resolves on $distro"

# The web engine inside, and the processes it starts.
[ -d "$root/usr/lib/wpe-webkit-2.0" ] || { echo "error: no WPE WebKit inside" >&2; exit 1; }
engines=(wpe-webkit-2.0/WPEWebProcess wpe-webkit-2.0/WPENetworkProcess)

# WPE WebKit's sandbox: bubblewrap needs user namespaces, which a container started without
# them (Docker's default seccomp profile, as in CI) refuses. Nimbra then keeps its own reader
# and never turns the sandbox off itself; for the check it is turned off here, which Nimbra
# honours, and the rest is checked.
if ! bwrap --ro-bind / / --unshare-all true 2>/dev/null; then
  echo "bubblewrap can't run in this container: WPE WebKit's sandbox is off for the check"
  export WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1
fi

# Started on a virtual display: Nimbra, and its web engine's processes from inside. On the sample
# mail (NIMBRA_DEMO), whose open message is a web view: with no account, a release build
# opens on Welcome, which has none.
export HOME="$work/home" DISPLAY=:99 NIMBRA_DEMO=1
mkdir -p "$HOME"
Xvfb :99 -screen 0 1440x900x24 >/dev/null 2>&1 &
sleep 2
dbus-run-session -- "$root/AppRun" >"$work/out.log" 2>&1 &
ok=""
for _ in $(seq 1 30); do
  sleep 2
  if pgrep -f "$root/usr/bin/nimbra" >/dev/null; then
    ok=1
    for process in "${engines[@]}"; do
      pgrep -f "$process" >/dev/null || ok=""
    done
    [ -z "$ok" ] || break
  fi
done
pkill -f "$root/usr/bin/nimbra" || true
if [ -z "$ok" ]; then
  echo "error: Nimbra or its web engine's processes did not start on $distro" >&2
  tail -20 "$work/out.log" "$HOME/.cache/nimbra/nimbra.log" >&2 2>/dev/null || true
  exit 1
fi
echo "Nimbra and its web engine's processes (${engines[*]}) start on $distro"
