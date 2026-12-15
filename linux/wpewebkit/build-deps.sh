#!/usr/bin/env bash
# Installs what scripts/wpe-build.sh needs on Ubuntu 22.04, as root: in the container
# .github/workflows/wpe.yml builds in, and in one to try the build on any machine:
#
#   podman run --rm -v "$PWD:/src" -w /src ubuntu:22.04 \
#     bash -c 'linux/wpewebkit/build-deps.sh && scripts/wpe-build.sh /src/target/wpewebkit'
#
# GCC 12 (WebKit's minimum), CMake, Ninja, the generators' Perl, Python and Ruby, gpgv for
# the signature, patchelf and binutils for the folder, and the libraries
# linux/wpewebkit/nimbra.cmake builds with (Hunspell for Enchant). bubblewrap and
# xdg-dbus-proxy: CMake checks the sandbox's programs.
set -euo pipefail
apt-get update
DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
  ca-certificates curl git xz-utils file gpgv patchelf binutils \
  build-essential g++-12 cmake ninja-build perl python3 ruby gperf pkg-config \
  libglib2.0-dev libharfbuzz-dev libicu-dev libjpeg-dev libepoxy-dev \
  libgcrypt20-dev libsoup-3.0-dev libtasn1-6-dev libxkbcommon-dev libxml2-dev \
  libpng-dev libsqlite3-dev libwebp-dev zlib1g-dev libfreetype-dev \
  libfontconfig-dev libwoff-dev liblcms2-dev libseccomp-dev bubblewrap \
  xdg-dbus-proxy libgbm-dev libdrm-dev libegl-dev libgles-dev libenchant-2-dev \
  libhunspell-dev libatk1.0-dev libatk-bridge2.0-dev libavif-dev
