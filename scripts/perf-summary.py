#!/usr/bin/env python3
"""Summarizes scripts/pgo-macos.sh's reports in <dir>: writes <dir>/summary.md and
<dir>/summary.json and prints the Markdown.

Reads only the reports the script writes (pgo-status.json, harness-<label>.json,
demo-<label>-<n>.json): names, statuses and numbers. Run with `python3 -I`.
"""

import json
import pathlib
import re
import statistics
import sys

LABELS = ["baseline", "normal", "pgo"]
DEMO_METRICS = [
    ("launch_to_first_frame_ms", "Launch to first frame (ms)"),
    ("install_to_first_frame_ms", "Window open to first frame (ms)"),
    ("cpu_to_first_frame_ms", "CPU time to first frame (ms)"),
    ("idle_cpu_percent", "Idle CPU (% of one core)"),
    ("idle_cpu_ms", "Idle CPU time in window (ms)"),
    ("peak_rss_mb", "Peak resident memory (MB)"),
]


def load(path):
    try:
        return json.loads(path.read_text())
    except (OSError, ValueError):
        return None


def number(value):
    return value if isinstance(value, (int, float)) and not isinstance(value, bool) else None


def median(values):
    values = [v for v in values if v is not None]
    return statistics.median(values) if values else None


def show(value):
    if value is None:
        return "n/a"
    if isinstance(value, float) and not value.is_integer():
        return f"{value:.2f}"
    return f"{int(value):,}"


def change(before, after):
    if before is None or after is None or before == 0:
        return "n/a"
    return f"{(after - before) / before * 100:+.1f}%"


def main():
    if len(sys.argv) != 2:
        print("usage: perf-summary.py <reports dir>", file=sys.stderr)
        return 2
    out = pathlib.Path(sys.argv[1])
    status = load(out / "pgo-status.json") or {}

    harness = {}
    for label in LABELS:
        report = load(out / f"harness-{label}.json")
        if report:
            harness[label] = {
                w.get("name"): number(w.get("median_ns"))
                for w in report.get("workloads", [])
                if isinstance(w, dict) and isinstance(w.get("name"), str)
            }

    demo = {}
    for label in LABELS:
        runs = []
        for path in sorted(out.glob(f"demo-{label}-*.json")):
            if not re.fullmatch(rf"demo-{label}-\d+\.json", path.name):
                continue
            report = load(path)
            if report and report.get("status") == "ok":
                runs.append(report)
        if runs:
            demo[label] = {
                "runs": len(runs),
                **{key: median(number(r.get(key)) for r in runs) for key, _ in DEMO_METRICS},
            }

    labels = [label for label in LABELS if label in harness or label in demo]
    before = "baseline" if "baseline" in labels else None
    after = "pgo" if "pgo" in labels else None

    lines = ["## Nimbra macOS (Apple silicon) PGO and native benchmarks", ""]
    lines.append(f"- PGO training: **{status.get('training', 'unknown')}**"
                 + (f" ({status['training_detail']})" if status.get("training_detail") else ""))
    lines.append(f"- PGO use: **{status.get('use', 'unknown')}**"
                 + (f" ({status['use_detail']})" if status.get("use_detail") else ""))
    for key, name in [("profile_functions", "Profiled functions"),
                      ("profile_mismatch_warnings", "Profile mismatch warnings"),
                      ("cpu", "Runner CPU"), ("macos", "macOS"), ("rustc", "rustc")]:
        if status.get(key) not in (None, ""):
            lines.append(f"- {name}: {status[key]}")
    lines.append("")
    lines.append("Synthetic data only (sample mail, made-up messages). One runner, runs in "
                 "sequence: treat differences under about 5% as noise.")
    lines.append("")

    if harness:
        lines.append("### nimbra-perf (median ns per iteration)")
        lines.append("")
        header = "| Workload | " + " | ".join(l for l in labels if l in harness)
        header += " | Change |" if before and after else " |"
        lines.append(header)
        lines.append("|" + "---|" * (header.count("|") - 1))
        names = []
        for label in labels:
            for name in harness.get(label, {}):
                if name not in names:
                    names.append(name)
        for name in names:
            row = [show(harness[l].get(name)) for l in labels if l in harness]
            if before and after and before in harness and after in harness:
                row.append(change(harness[before].get(name), harness[after].get(name)))
            lines.append(f"| {name} | " + " | ".join(row) + " |")
        lines.append("")

    if demo:
        lines.append("### Demo app runs (median of runs)")
        lines.append("")
        shown = [l for l in labels if l in demo]
        header = "| Metric | " + " | ".join(f"{l} ({demo[l]['runs']} runs)" for l in shown)
        header += " | Change |" if before in demo and after in demo else " |"
        lines.append(header)
        lines.append("|" + "---|" * (header.count("|") - 1))
        for key, name in DEMO_METRICS:
            row = [show(demo[l].get(key)) for l in shown]
            if before in demo and after in demo:
                row.append(change(demo[before].get(key), demo[after].get(key)))
            lines.append(f"| {name} | " + " | ".join(row) + " |")
        lines.append("")
    elif not status.get("demo_hook", False):
        lines.append("Demo app runs skipped: src/main.rs does not call perf_training::install.")
        lines.append("")

    text = "\n".join(lines)
    (out / "summary.md").write_text(text)
    (out / "summary.json").write_text(json.dumps(
        {"schema": 1, "status": status, "harness": harness, "demo": demo}, indent=2) + "\n")
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
