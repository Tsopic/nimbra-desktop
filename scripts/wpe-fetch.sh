#!/usr/bin/env bash
# Downloads the WPE WebKit that linux/wpe.lock pins for this machine, checks it by the lock's
# SHA-256, unpacks it, and prints the folder (the same layout scripts/wpe-build.sh makes):
#
#   scripts/wpe-fetch.sh [<folder>]
#
# It comes from this repo's release wpe-<version>-<build>, which .github/workflows/wpe.yml
# made: wpewebkit-<version>-<build>-linux-<machine>.tar.xz. CI and the release use it; nothing
# there builds WebKit. Default folder: ~/.cache/nimbra-wpe/fetched-<version>-<build>-<machine>,
# kept and checked again (by a stamp of the SHA-256) on the next run.
#
# Exits 3, printing nothing on stdout, when the lock pins nothing for this machine yet (before
# the first run of the workflow), so a caller can tell that from a failed check.
set -euo pipefail
cd "$(dirname "$0")/.."

REPO="${NIMBRA_WPE_REPO:-nimbra-mail/desktop}"
machine="$(uname -m)"
lock() { sed -n "s/^$1=//p" linux/wpe.lock; }
version="$(lock version)"
build="$(lock build)"
sha="$(lock "${machine}_sha256")"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] && [[ "$build" =~ ^[0-9]+$ ]] ||
  { echo "error: linux/wpe.lock has no version or build" >&2; exit 1; }
if [ -z "$sha" ]; then
  echo "linux/wpe.lock pins no WPE WebKit for $machine yet (scripts/wpe-bump.sh build)" >&2
  exit 3
fi
[[ "$sha" =~ ^[0-9a-f]{64}$ ]] || { echo "error: ${machine}_sha256 in linux/wpe.lock is not a SHA-256" >&2; exit 1; }

name="wpewebkit-$version-$build-linux-$machine.tar.xz"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/nimbra-wpe"
out="${1:-$cache/fetched-$version-$build-$machine}"
if [ -f "$out/.fetched" ] && [ "$(cat "$out/.fetched")" = "$sha" ]; then
  echo "$out"
  exit 0
fi

mkdir -p "$cache"
part="$(mktemp "$cache/$name.XXXXXX")"
trap 'rm -f "$part"' EXIT
curl -sSfL --retry 3 -o "$part" "https://github.com/$REPO/releases/download/wpe-$version-$build/$name"
echo "$sha  $part" | sha256sum -c --quiet - ||
  { echo "error: $name is not the file linux/wpe.lock pins" >&2; exit 1; }
rm -rf "$out"
mkdir -p "$out"
tar -C "$out" --no-same-owner -xJf "$part"
[ -f "$out/lib/libWPEWebKit-2.0.so.1" ] || { echo "error: $name has no libWPEWebKit-2.0.so.1" >&2; exit 1; }
echo "$sha" >"$out/.fetched"
echo "$out"
