#!/usr/bin/env bash
# Builds target/bundle/Nimbra.app (scripts/bundle-macos.sh) for Apple silicon with
# profile-guided optimization (PGO) of the app crate and nimbra-core, and measures it with
# synthetic native benchmarks. When any PGO step fails, it falls back to the normal build, so a
# bundle is always made. What happened is printed in "PGO TRAINING:" and "PGO USE:" lines and
# written to $NIMBRA_PERF_OUT/pgo-status.json.
#
#   scripts/pgo-macos.sh                build, train, rebuild with the profile, benchmark
#   scripts/pgo-macos.sh verify <app>   check a bundle's binaries: arm64, macOS 12 or older as
#                                        the minimum, no profiling instrumentation left in
#
# How: scripts/pgo-rustc-wrapper.sh (RUSTC_WRAPPER) adds -Cprofile-generate, then
# -Cprofile-use, to the crates `nimbra` and `nimbra_core` only, so every other crate is
# compiled once and reused. Cargo does not see those flags, so both crates are cleaned before
# each phase and the wrapper's log must show they were compiled again.
# Training is synthetic: `nimbra-perf --train` (src/bin/nimbra-perf.rs, nimbra-core's parsing
# and list code on made-up mail) and, when the app has the hook (src/perf_training.rs called
# from main.rs), demo runs of the app on its sample mail (NIMBRA_DEMO) in a throwaway HOME with
# an empty environment: no account, no keychain item, no network.
# The CPU target is the toolchain default for aarch64-apple-darwin (Apple M1), so the build
# runs on every Apple silicon Mac; flags that set a CPU are refused.
#
# Settings (environment):
#   NIMBRA_PGO=0            the normal build only (still benchmarked)
#   NIMBRA_PGO_STRICT=1     fail instead of falling back
#   NIMBRA_PGO_DIR          work folder (default target/pgo): raw and merged profiles, build
#                           logs. Not a report: keep it out of uploads.
#   NIMBRA_PERF_OUT         sanitized reports, numbers only (default target/bundle/perf)
#   NIMBRA_PERF_BASELINE=0  do not measure the normal build first (one compile less)
#   NIMBRA_PERF_RUNS        measured demo runs per build (default 3)
#   NIMBRA_PERF_IDLE_MS     idle window of each measured demo run (default 10000)
# Everything bundle-macos.sh reads (NIMBRA_SKIP_SIGN, NIMBRA_RELEASE, ...) is passed on.
# Written for macOS's bash 3.2 too.
set -euo pipefail
CALLER="$(pwd)"
cd "$(dirname "$0")/.."
ROOT="$(pwd)"

log() { printf 'pgo: %s\n' "$*"; }

# ------------------------------------------------------------------ verification

# The minimum macOS a Mach-O binary asks for (LC_BUILD_VERSION, or the older load command).
# Reads otool's whole output (no early exit, which would break the pipe under pipefail).
min_os() {
  otool -l "$1" | awk '
    /cmd LC_BUILD_VERSION/ { build = 1; next }
    build && $1 == "minos" && !found { print $2; found = 1 }
    /cmd LC_VERSION_MIN_MACOSX/ { old = 1; next }
    old && $1 == "version" && !found { print $2; found = 1 }'
}

# How many lines of <command output> match <pattern>; reads it all (grep -q would stop early
# and fail the pipe under pipefail).
count_matching() {
  local pattern="$1"
  shift
  { "$@" 2>/dev/null || true; } | grep -c -- "$pattern" || true
}

# Checks one shipped binary: arm64, runs on macOS 12 (as Info.plist says), not instrumented.
verify_binary() {
  local bin="$1" minos major
  if ! lipo "$bin" -verify_arch arm64; then
    echo "error: $(basename "$bin") has no arm64 code" >&2
    return 1
  fi
  minos="$(min_os "$bin")"
  major="${minos%%.*}"
  if [ -z "$minos" ] || [ "$major" -gt 12 ]; then
    echo "error: $(basename "$bin") needs macOS ${minos:-?}; Apple silicon Macs from macOS 12 must run it" >&2
    return 1
  fi
  if [ "$(count_matching '__llvm_prf_' otool -l "$bin")" -gt 0 ]; then
    echo "error: $(basename "$bin") still has profiling instrumentation (__llvm_prf_* sections)" >&2
    return 1
  fi
  if [ "$(count_matching '___llvm_profile_runtime' nm -a "$bin")" -gt 0 ]; then
    echo "error: $(basename "$bin") still links the profiling runtime" >&2
    return 1
  fi
  log "verified $(basename "$bin"): arm64, macOS $minos minimum, no instrumentation"
}

if [ "${1:-}" = verify ]; then
  app="${2:?usage: scripts/pgo-macos.sh verify <Nimbra.app>}"
  case "$app" in /*) ;; *) app="$CALLER/$app" ;; esac
  verify_binary "$app/Contents/MacOS/nimbra"
  verify_binary "$app/Contents/MacOS/nimbra-mcp"
  exit 0
fi
if [ $# -gt 0 ]; then
  echo "usage: scripts/pgo-macos.sh [verify <Nimbra.app>]" >&2
  exit 2
fi

# ------------------------------------------------------------------ settings

absolute() { case "$1" in /*) printf '%s\n' "$1" ;; *) printf '%s/%s\n' "$ROOT" "$1" ;; esac; }
PGO_DIR="$(absolute "${NIMBRA_PGO_DIR:-target/pgo}")"
OUT="$(absolute "${NIMBRA_PERF_OUT:-target/bundle/perf}")"
RUNS="${NIMBRA_PERF_RUNS:-3}"
IDLE_MS="${NIMBRA_PERF_IDLE_MS:-10000}"
WRAPPER="$ROOT/scripts/pgo-rustc-wrapper.sh"
RAW="$PGO_DIR/raw"
PROFILE="$PGO_DIR/merged.profdata"
WRAPPER_LOG="$PGO_DIR/wrapper.log"
# Only what this script makes: the folders may be shared.
rm -rf "$RAW" "$PROFILE" "$WRAPPER_LOG" "$PGO_DIR/use-build.log" "$PGO_DIR"/train-*.json
rm -f "$OUT"/harness-*.json "$OUT"/demo-*.json "$OUT/pgo-status.json" "$OUT/summary.md" "$OUT/summary.json"
mkdir -p "$RAW" "$OUT"

# The demo runs need the app to quit by itself (src/perf_training.rs): an instrumented build
# writes its profile only on a normal exit.
HOOK=0
if grep -q 'perf_training::install' src/main.rs; then
  HOOK=1
fi

training="not-run"
training_detail=""
use="not-run"
use_detail=""
use_crates=""
harness_profiles=0
demo_profiles=0
demo_runs_ok=0
profile_functions="null"
mismatch_warnings="null"

# Flags that pick a CPU would make a build only newer Apple silicon can run.
for name in RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS CARGO_TARGET_AARCH64_APPLE_DARWIN_RUSTFLAGS; do
  value="${!name:-}"
  case "$value" in
    *target-cpu* | *target-feature*)
      echo "error: $name sets target-cpu or target-feature; the build must run on every Apple silicon Mac (M1 and newer)" >&2
      exit 1
      ;;
  esac
done
for config in .cargo/config.toml .cargo/config; do
  if [ -f "$config" ] && grep -Eq 'target-cpu|target-feature' "$config"; then
    echo "error: $config sets target-cpu or target-feature; the build must run on every Apple silicon Mac" >&2
    exit 1
  fi
done
for config in "$HOME/.cargo/config.toml" "$HOME/.cargo/config"; do
  if [ -f "$config" ] && grep -Eq 'target-cpu|target-feature' "$config"; then
    echo "::warning title=PGO::$config mentions target-cpu or target-feature: check it does not apply to aarch64-apple-darwin"
  fi
done

# ------------------------------------------------------------------ steps

# The PGO crates, compiled again by the next build. Their dependencies stay.
clean_pgo_crates() {
  cargo clean --release -p nimbra -p nimbra-core
}

build_bins() {
  cargo build --release --bin nimbra --bin nimbra-perf
}

now_ms() { perl -MTime::HiRes=time -e 'printf "%d\n", time() * 1000'; }

# One demo run of the app on sample mail, in a throwaway HOME and an empty environment.
#   demo_run <variant> <settle ms> <idle ms> <report.json> <LLVM_PROFILE_FILE> [NAME=value...]
# Succeeds when the app quit by itself and reported "ok".
demo_run() {
  local variant="$1" settle="$2" idle="$3" report="$4" profile="$5"
  shift 5
  local box pid code=0 waited=0 limit
  box="$(mktemp -d "${TMPDIR:-/tmp}/nimbra-demo.XXXXXX")"
  mkdir -p "$box/home" "$box/tmp"
  # Half-seconds: the run's own settle and idle time, and 150 s for start-up (the app gives
  # up waiting for its first frame after 120 s).
  limit=$(((settle + idle) / 500 + 300))
  env -i \
    HOME="$box/home" CFFIXED_USER_HOME="$box/home" TMPDIR="$box/tmp/" \
    PATH=/usr/bin:/bin:/usr/sbin:/sbin USER="${USER:-runner}" LOGNAME="${LOGNAME:-runner}" \
    LANG=en_US.UTF-8 \
    NIMBRA_DEMO=1 NIMBRA_PERF_VARIANT="$variant" NIMBRA_PERF_SETTLE_MS="$settle" \
    NIMBRA_PERF_EXIT_AFTER_MS="$idle" NIMBRA_PERF_METRICS="$report" \
    NIMBRA_PERF_LAUNCHED_AT_MS="$(now_ms)" LLVM_PROFILE_FILE="$profile" \
    ${1+"$@"} \
    "$ROOT/target/release/nimbra" >"$box/output.log" 2>&1 &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do
    if [ "$waited" -ge "$limit" ]; then
      log "demo run $variant did not quit in time: stopped (no profile from it)"
      kill -TERM "$pid" 2>/dev/null || true
      sleep 2
      kill -KILL "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
      rm -rf "$box"
      return 1
    fi
    sleep 0.5
    waited=$((waited + 1))
  done
  wait "$pid" || code=$?
  rm -rf "$box"
  if [ "$code" -ne 0 ]; then
    log "demo run $variant exited with status $code"
    return 1
  fi
  if ! grep -q '"status": "ok"' "$report" 2>/dev/null; then
    log "demo run $variant did not report ok"
    return 1
  fi
}

# Synthetic benchmarks of the current target/release build, under <label>. Never fatal.
bench() {
  local label="$1" n=1
  log "benchmark ($label): nimbra-perf"
  target/release/nimbra-perf --label "$label" --out "$OUT/harness-$label.json" ||
    log "benchmark ($label): nimbra-perf failed"
  if [ "$HOOK" = 1 ]; then
    while [ "$n" -le "$RUNS" ]; do
      log "benchmark ($label): demo run $n of $RUNS (idle window $IDLE_MS ms)"
      demo_run "bench-$label" 3000 "$IDLE_MS" "$OUT/demo-$label-$n.json" \
        "${TMPDIR:-/tmp}/nimbra-unused-%p.profraw" ||
        log "benchmark ($label): demo run $n failed"
      n=$((n + 1))
    done
  else
    log "benchmark ($label): demo runs skipped (src/main.rs does not call perf_training::install)"
  fi
}

# Sets `reason` to why PGO cannot run here (empty when it can) and PROFDATA to the
# toolchain's own llvm-profdata (its profile format matches rustc's LLVM; Xcode's may not).
check_pgo() {
  local host sysroot
  reason=""
  PROFDATA=""
  if [ "${NIMBRA_PGO:-1}" = 0 ]; then
    reason="turned off (NIMBRA_PGO=0)"
  elif [ "$(uname -s)" != Darwin ] || [ "$(uname -m)" != arm64 ]; then
    reason="not an Apple silicon Mac"
  elif [ -n "${NIMBRA_MAC_TARGET:-}" ]; then
    reason="cross-target build (NIMBRA_MAC_TARGET)"
  elif [ -n "${RUSTC_WRAPPER:-}" ]; then
    reason="RUSTC_WRAPPER is already set"
  else
    host="$(rustc -vV | sed -n 's/^host: //p')"
    sysroot="$(rustc --print sysroot)"
    if [ "$host" != aarch64-apple-darwin ]; then
      reason="the Rust toolchain is not aarch64-apple-darwin"
    elif [ ! -x "$sysroot/lib/rustlib/$host/bin/llvm-profdata" ]; then
      reason="llvm-profdata missing (rustup component add llvm-tools)"
    elif ! ls "$sysroot/lib/rustlib/$host/lib"/libprofiler_builtins-*.rlib >/dev/null 2>&1; then
      reason="the toolchain has no profiler runtime"
    else
      PROFDATA="$sysroot/lib/rustlib/$host/bin/llvm-profdata"
    fi
  fi
}

# Instrumented build of the app and the harness, with the profile runtime linked.
instrument() {
  clean_pgo_crates || return 1
  : >"$WRAPPER_LOG"
  # The harness is instrumented too, so the profile runtime is linked into it.
  env RUSTC_WRAPPER="$WRAPPER" NIMBRA_PGO_MODE=generate \
    NIMBRA_PGO_CRATES="nimbra nimbra_core nimbra_perf" \
    NIMBRA_PGO_RAW_DIR="$RAW" NIMBRA_PGO_LOG="$WRAPPER_LOG" \
    cargo build --release --bin nimbra --bin nimbra-perf || return 1
  for crate in nimbra nimbra_core; do
    if ! grep -qx "generate $crate" "$WRAPPER_LOG"; then
      log "cargo did not compile $crate instrumented"
      return 1
    fi
  done
  if [ "$(count_matching '__llvm_prf_cnts' otool -l target/release/nimbra)" -eq 0 ]; then
    log "target/release/nimbra has no profile counters"
    return 1
  fi
}

# Runs the training workloads; sets harness_profiles, demo_profiles and demo_runs_ok.
train() {
  log "training: nimbra-perf --train"
  LLVM_PROFILE_FILE="$RAW/harness-%p-%m.profraw" target/release/nimbra-perf --train --label train ||
    log "training: nimbra-perf failed"
  harness_profiles="$(find "$RAW" -name 'harness-*.profraw' -size +0 | wc -l | tr -d ' ')"
  if [ "$HOOK" = 1 ]; then
    # Inbox, an open conversation, a search: each its own launch.
    demo_run train-inbox 1500 1500 "$PGO_DIR/train-inbox.json" "$RAW/demo-%p-%m.profraw" &&
      demo_runs_ok=$((demo_runs_ok + 1))
    demo_run train-thread 1500 1500 "$PGO_DIR/train-thread.json" "$RAW/demo-%p-%m.profraw" \
      NIMBRA_OPEN=0 && demo_runs_ok=$((demo_runs_ok + 1))
    demo_run train-search 1500 1500 "$PGO_DIR/train-search.json" "$RAW/demo-%p-%m.profraw" \
      NIMBRA_SEARCH=design && demo_runs_ok=$((demo_runs_ok + 1))
  fi
  demo_profiles="$(find "$RAW" -name 'demo-*.profraw' -size +0 | wc -l | tr -d ' ')"
  if [ "$harness_profiles" -eq 0 ] && [ "$demo_profiles" -eq 0 ]; then
    return 1
  fi
}

merge() {
  "$PROFDATA" merge -o "$PROFILE" "$RAW"/*.profraw || return 1
  [ -s "$PROFILE" ] || return 1
  profile_functions="$("$PROFDATA" show "$PROFILE" | awk '/^Total functions:/ && !n { print $3; n = 1 }')" ||
    profile_functions=""
  case "$profile_functions" in '' | *[!0-9]*) profile_functions="null" ;; esac
}

# The bundle, compiled with the profile; then checks cargo compiled both crates with it and
# nothing instrumented is left.
use_profile() {
  clean_pgo_crates || return 1
  : >"$WRAPPER_LOG"
  env RUSTC_WRAPPER="$WRAPPER" NIMBRA_PGO_MODE=use NIMBRA_PGO_CRATES="$use_crates" \
    NIMBRA_PGO_PROFILE="$PROFILE" NIMBRA_PGO_LOG="$WRAPPER_LOG" \
    scripts/bundle-macos.sh 2>&1 | tee "$PGO_DIR/use-build.log" || return 1
  mismatch_warnings="$(grep -Ec 'hash mismatch|profile data may be (out of date|corrupt)' "$PGO_DIR/use-build.log" || true)"
  for crate in $use_crates; do
    if ! grep -qx "use $crate" "$WRAPPER_LOG"; then
      log "cargo did not compile $crate with the profile"
      return 1
    fi
  done
  verify_binary target/release/nimbra || return 1
  verify_binary target/release/nimbra-mcp || return 1
}

normal_bundle() {
  clean_pgo_crates
  scripts/bundle-macos.sh
  verify_binary target/release/nimbra
  verify_binary target/release/nimbra-mcp
}

fallback() {
  use="fallback"
  use_detail="$1"
  echo "::warning title=PGO::PGO not applied ($1): building the normal release bundle"
  if [ "${NIMBRA_PGO_STRICT:-0}" = 1 ]; then
    echo "PGO USE: FAILED ($1), and NIMBRA_PGO_STRICT=1" >&2
    exit 1
  fi
  normal_bundle
}

write_status() {
  local rustc_version macos cpu hook=false
  [ "$HOOK" = 1 ] && hook=true
  rustc_version="$(rustc -V 2>/dev/null | tr -d '"\\')"
  macos="$(sw_vers -productVersion 2>/dev/null | tr -d '"\\' || true)"
  cpu="$(sysctl -n machdep.cpu.brand_string 2>/dev/null | tr -d '"\\' || true)"
  cat >"$OUT/pgo-status.json" <<JSON
{
  "schema": 1,
  "training": "$training",
  "training_detail": "$training_detail",
  "use": "$use",
  "use_detail": "$use_detail",
  "pgo_crates": "$use_crates",
  "harness_profiles": $harness_profiles,
  "demo_profiles": $demo_profiles,
  "demo_training_runs_ok": $demo_runs_ok,
  "profile_functions": $profile_functions,
  "profile_mismatch_warnings": $mismatch_warnings,
  "demo_hook": $hook,
  "rustc": "$rustc_version",
  "macos": "$macos",
  "cpu": "$cpu"
}
JSON
}

# ------------------------------------------------------------------ run

scripts/gpui-patch.sh sync
# Clean first in any case: cargo cannot tell a cached PGO or instrumented build of these
# crates from a normal one.
clean_pgo_crates

check_pgo
baseline_measured=0
if [ "${NIMBRA_PERF_BASELINE:-1}" = 1 ]; then
  log "baseline: normal release build"
  build_bins
  bench baseline
  baseline_measured=1
fi

if [ -n "$reason" ]; then
  training="skipped"
  training_detail="$reason"
  use="skipped"
  use_detail="$reason"
  log "PGO skipped: $reason"
  normal_bundle
  [ "$baseline_measured" = 1 ] || bench normal
else
  log "instrumenting nimbra and nimbra_core"
  if ! instrument; then
    training="failed"
    training_detail="instrumented build failed"
    fallback "instrumented build failed"
  elif ! train; then
    training="failed"
    training_detail="no profile was written"
    fallback "no training profile"
  else
    training="ok"
    if [ "$demo_profiles" -gt 0 ]; then
      use_crates="nimbra nimbra_core"
      training_detail="nimbra-perf and $demo_runs_ok of 3 demo runs"
    else
      # Only the harness ran: it covers nimbra-core, not the app crate.
      use_crates="nimbra_core"
      if [ "$HOOK" = 1 ]; then
        training_detail="nimbra-perf only: every demo run failed"
      else
        training_detail="nimbra-perf only: src/main.rs does not call perf_training::install"
      fi
    fi
    if ! merge; then
      fallback "llvm-profdata merge failed"
    elif ! use_profile; then
      fallback "the build with the profile failed or did not verify"
    else
      use="applied"
      use_detail="profile-use on: $use_crates"
      bench pgo
    fi
  fi
  if [ "$use" = fallback ]; then
    [ "$baseline_measured" = 1 ] || bench normal
  fi
fi

write_status
if command -v python3 >/dev/null; then
  python3 -I scripts/perf-summary.py "$OUT" || log "summary failed"
  if [ -n "${GITHUB_STEP_SUMMARY:-}" ] && [ -f "$OUT/summary.md" ]; then
    cat "$OUT/summary.md" >>"$GITHUB_STEP_SUMMARY"
  fi
fi

echo "=================================================================="
case "$training" in
  ok) echo "PGO TRAINING: OK ($training_detail; $harness_profiles harness and $demo_profiles demo profiles)" ;;
  *) echo "PGO TRAINING: ${training} (${training_detail})" ;;
esac
case "$use" in
  applied)
    echo "PGO USE: APPLIED to $use_crates (profile: $profile_functions functions, $mismatch_warnings mismatch warnings)"
    echo "::notice title=PGO::applied to $use_crates; training: $training_detail"
    ;;
  fallback) echo "PGO USE: FALLBACK ($use_detail): target/bundle/Nimbra.app is a normal release build" ;;
  *) echo "PGO USE: ${use} (${use_detail}): target/bundle/Nimbra.app is a normal release build" ;;
esac
echo "Reports: $OUT"
echo "=================================================================="
