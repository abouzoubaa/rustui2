"""Build and run the R-PERF-1e source-row observer on an isolated macOS checkout."""

import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tempfile

from instrument import instrument


REPO = Path(__file__).resolve().parents[6]
REVISIONS = {
    "tag": "b9a7a5040188eb7ff44677c3e7476fdb8022e594",
    "before": "09cfef33f8dc45932660ff689c7cf422cba514af",
    "after": "d857ac633393c88b45bfdf3ff10bb6f16e6f9492",
    "gutter": "69adc672b37c6dc92c085c86ee72dffe90e52a8a",
}
PHASES = (
    "row bookkeeping", "prior-row exact search", "miss text and run materialization",
    "wrap geometry and run slicing", "style and decoration assembly", "font-run resolution",
    "exact frame cache", "recent cache and dispatch", "deep copy into recent cache",
    "platform setup and line metrics", "native attributes other", "CTLine creation",
    "output font resolution", "glyph conversion", "per-row rope and display map",
    "CF string creation/insertion", "sized native font lookup", "CF apply font attribute",
)
COUNTERS = (
    "no prior compatible settings", "exact row predicate calls", "exact row hits",
    "materialized text bytes", "cloned TextRuns", "copied subline UTF8 bytes",
    "current shape hits", "previous shape hits", "frame misses", "recent shape hits",
    "recent misses", "copied recent-layout glyphs", "same-index candidate",
    "line-count difference", "emitted platform glyphs", "created CFMutableAttributedString",
    "inserted CFString", "CF font attribute calls",
)
# Each ROW includes four fixed-size Rust arrays and the separately escaped source text.
ROW = re.compile(r'ROW (\d+) (\[.*?\]) (\[.*?\]) (\[.*?\]) (\[.*?\]) (".*")')


def git(*args):
    return subprocess.check_output(["git", "-C", REPO, *args], text=True).strip()


def row_records(trace):
    case = None
    edit = frame = 0
    last = None
    for line in trace.read_text().splitlines():
        if line.startswith("CASE "):
            _, case, index = line.split()
            edit, frame, last = int(index), 0, None
        if not line.startswith("ROW "):
            continue
        match = ROW.fullmatch(line)
        if not match or not case:
            raise ValueError(f"Unexpected observer record: {line}")
        row = int(match[1])
        ns, allocations, sizes, counts, text = map(json.loads, match.groups()[1:])
        if sum(ns) != counts[-1] or any(ns[len(PHASES):]):
            raise ValueError(f"Source phases do not close for {case}, edit {edit}, row {row}")
        if last is not None and row <= last:
            frame += 1
        last = row
        record = dict(workload=case, edit=edit, frame=frame, buffer_row=row, text=text)
        for suffix, values in (("_ns", ns), ("_allocation_calls", allocations), ("_requested_bytes", sizes)):
            record.update({phase + suffix: value for phase, value in zip(PHASES, values)})
        record.update(zip(COUNTERS, counts))
        record["bracket ns"] = counts[-1]
        yield record


def run_observer(binary, output, env):
    data = []
    for mode in ("timing", "cache-reasons"):
        reason = mode == "cache-reasons"
        for group in ("typing-newline", "typing-edit-matrix"):
            trace = output / f"{mode}-{group}.txt"
            with trace.open("x") as handle:
                subprocess.run(
                    [binary, group, "2" if reason else "12"],
                    stdout=handle, stderr=subprocess.STDOUT, check=True,
                    env={**env, **({"RP_REASONS": "1"} if reason else {})},
                )
            if not reason:
                data.extend(row_records(trace))
    per_case = {name: min(row["edit"] for row in data if row["workload"] == name)
                for name in {row["workload"] for row in data}}
    if set(per_case) != {"newline-middle", "block-close", "string-close"}:
        raise ValueError(f"Missing observer workload: {per_case}")
    with (output / "rows.csv").open("x", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=data[0], lineterminator="\n")
        writer.writeheader()
        writer.writerows(row for row in data if row["edit"] != per_case[row["workload"]])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("arm", choices=REVISIONS)
    parser.add_argument("output", type=Path, help="new directory for the raw records")
    parser.add_argument("--gutter", action="store_true", help="capture the native gutter probe records")
    args = parser.parse_args()
    if args.gutter and args.arm not in ("after", "gutter"):
        parser.error("gutter profiling requires the source-only or gutter revision")
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        parser.error("this observer uses Darwin foreground-thread CPU time and native CoreText")
    if git("rev-parse", "v0.6.0^{commit}") != REVISIONS["tag"]:
        parser.error("v0.6.0 does not identify the recorded baseline")
    output = args.output.resolve()
    if output.is_relative_to(REPO):
        parser.error("choose a new directory outside the repository")
    output.mkdir(parents=True, exist_ok=False)
    sys.path.insert(0, str(REPO / "scripts"))
    from stage_work_budget_fixture import stage

    with tempfile.TemporaryDirectory(prefix="rustui-source-rows-") as tmp:
        checkout = Path(tmp, "checkout").resolve()
        fixture = Path(tmp, "fixture").resolve()
        fixture.mkdir()
        sha = REVISIONS[args.arm]
        git("worktree", "add", "--detach", str(checkout), sha)
        try:
            stage(checkout, fixture)
            instrument(args.arm, fixture)
            cargo = [REPO / "scripts/with-pinned-toolchain", "cargo", "bench", "--no-run",
                     "-p", "rustui-lab", "--bench", "headless", "--features", "headless-bench",
                     "--locked", "--offline", "--message-format=json-render-diagnostics"]
            env = dict(os.environ, CARGO_TARGET_DIR=str(Path.home() / ".cache/rustui-target"),
                       RUSTUI_G5_PROFILE="1", GPUI_FAST_NO_DISPLAY_SYNC="0", RUSTUI_DAMAGE="0")
            env.pop("RP_REASONS", None)
            env.pop("RP_GUTTER", None)
            result = subprocess.check_output(cargo, cwd=fixture, env=env, text=True)
            artifacts = [json.loads(line) for line in result.splitlines() if line.startswith("{")]
            (binary,) = [Path(a["executable"]) for a in artifacts
                         if a.get("executable") and a["target"]["name"] == "headless"]
            with binary.open("rb") as handle:
                checksum = hashlib.file_digest(handle, "sha256").hexdigest()
            details = dict(revision=sha, binary_sha256=checksum, machine=platform.machine(),
                           command=[str(x) for x in cargo], lock_sha256=hashlib.sha256(
                               (fixture / "Cargo.lock").read_bytes()).hexdigest())
            (output / "build.json").write_text(json.dumps(details, indent=2) + "\n")
            if args.gutter:
                for group in ("typing-newline", "typing-edit-matrix"):
                    with (output / f"gutter-{group}.txt").open("x") as handle:
                        subprocess.run([binary, group, "12"], stdout=handle, stderr=subprocess.STDOUT,
                                       env={**env, "RP_GUTTER": "1"}, check=True)
            else:
                run_observer(binary, output, env)
        finally:
            git("worktree", "remove", str(checkout))


if __name__ == "__main__":
    main()
