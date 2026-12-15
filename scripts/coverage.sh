#!/usr/bin/env bash
# Test coverage of the app's own code, by file: `scripts/coverage.sh` prints the table,
# `scripts/coverage.sh --html` writes target/llvm-cov/html/index.html as well.
# Needs cargo-llvm-cov (`cargo install cargo-llvm-cov`). Left out: the files that are
# almost all calls into AppKit and WebKit, which only a running app on a Mac exercises.
set -euo pipefail
cd "$(dirname "$0")/.."
ignore='src/(webview/macos|wallpaper|blur|tray_macos|system_contacts_macos)\.rs$'
cargo llvm-cov --ignore-filename-regex "$ignore" "$@"
