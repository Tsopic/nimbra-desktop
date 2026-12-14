#!/usr/bin/env bash
# RUSTC_WRAPPER for profile-guided optimization (scripts/pgo-macos.sh). Cargo runs it as
# `pgo-rustc-wrapper.sh <rustc> <args...>`. It adds the PGO flags to the crates named in
# NIMBRA_PGO_CRATES (by --crate-name) and passes every other rustc call through unchanged,
# so third-party crates are never instrumented and stay reusable from the cache.
#
#   NIMBRA_PGO_MODE      generate | use | off (anything else: off)
#   NIMBRA_PGO_CRATES    space-separated crate names (default "nimbra nimbra_core")
#   NIMBRA_PGO_RAW_DIR   generate: where an instrumented program writes .profraw by default
#   NIMBRA_PGO_PROFILE   use: the merged .profdata
#   NIMBRA_PGO_LOG       optional: one line "<mode> <crate>" per compile this wrapper changed
#
# Cargo does not see flags added here: its fingerprints do not change, so pgo-macos.sh
# cleans the PGO crates (`cargo clean --release -p ...`) before each phase to make cargo
# compile them again, and checks NIMBRA_PGO_LOG to prove it did.
# Written for macOS's bash 3.2 too: no arrays expanded empty under `set -u`.
set -eu

rustc="$1"
shift

mode="${NIMBRA_PGO_MODE:-off}"
crates=" ${NIMBRA_PGO_CRATES:-nimbra nimbra_core} "

name=""
want_name=0
for arg in "$@"; do
  if [ "$want_name" = 1 ]; then
    name="$arg"
    break
  fi
  case "$arg" in
    --crate-name) want_name=1 ;;
    --crate-name=*) name="${arg#--crate-name=}"; break ;;
  esac
done

# Not one of ours (a dependency, a build script, a proc macro, `rustc -vV`): unchanged.
case "$crates" in
  *" $name "*) ;;
  *) exec "$rustc" "$@" ;;
esac
[ -n "$name" ] || exec "$rustc" "$@"

note() {
  if [ -n "${NIMBRA_PGO_LOG:-}" ]; then
    printf '%s %s\n' "$1" "$name" >>"$NIMBRA_PGO_LOG"
  fi
}

case "$mode" in
  generate)
    dir="${NIMBRA_PGO_RAW_DIR:?NIMBRA_PGO_RAW_DIR is not set}"
    note generate
    exec "$rustc" "$@" "-Cprofile-generate=$dir"
    ;;
  use)
    profile="${NIMBRA_PGO_PROFILE:?NIMBRA_PGO_PROFILE is not set}"
    if [ ! -s "$profile" ]; then
      echo "pgo-rustc-wrapper: profile $profile is missing or empty" >&2
      exit 1
    fi
    note use
    exec "$rustc" "$@" "-Cprofile-use=$profile"
    ;;
  *)
    exec "$rustc" "$@"
    ;;
esac
