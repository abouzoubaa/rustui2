#!/usr/bin/env python3
"""Bind the native release recipe to the approved stacks and locked Darwin graph."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import sys

from check_latest_gpui_sources import imports


ROOT = Path(__file__).resolve().parents[1]
CHECKS = (
    ("scripts/check_latest_gpui_sources.py",),
    ("scripts/apply_cosmic_bidi_initial_span_patch.py", "--check"),
    ("scripts/verify_dependency_boundary.py",),
    ("scripts/check_vendor_origins.py",),
)
# These entries are also the inventory of executables and checked-in inputs of
# the build/package tail. A new verifier must acquire an explicit disposition.
RECIPE_PATHS = {
    "scripts/check_native_release.py", "scripts/native-release/focused-element.swift",
    "examples/external-consumer/Cargo.toml",
    "scripts/release_remap_flags.py", "scripts/collect_dependency_notices.py",
    "docs/release/notice-supplements/manifest.json", "docs/release/notice-supplements",
    "apps/rustui-playground/package-app.sh",
}


def validate_recipe(source, root):
    body = source.split("  macos)\n", 1)[1].split("\n    ;;", 1)[0]
    paths = set(re.findall(r"(?:scripts|examples|apps|docs|vendor|patches|crates)/[\w./-]+", body))
    # The examples directory of a Cargo target is generated output.
    paths.discard("examples/native_release_focus")
    if paths != RECIPE_PATHS:
        raise ValueError(f"native recipe inputs changed: unexpected {sorted(paths - RECIPE_PATHS)}, "
                         f"missing {sorted(RECIPE_PATHS - paths)}")
    for path in paths:
        if not (root / path).exists():
            raise ValueError(f"missing native release input: {path}")
    for command in CHECKS:
        for arg in command:
            if "/" in arg and not (root / arg).is_file():
                raise ValueError(f"missing release verifier or approved stack: {arg}")
    if body.count("python3 scripts/check_native_release.py --verify") != 1:
        raise ValueError("macos must execute the native approved-stack verifier once")
    return set(re.findall(r"\bpinned_cargo [^\n]*? -p ([\w-]+)", body))


def dependencies(metadata, root, include_dev=False):
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    packages = {p["id"]: p for p in metadata["packages"]}
    pending = [root]
    seen = set()
    while pending:
        current = pending.pop()
        if current in seen:
            continue
        seen.add(current)
        for dep in nodes[current]["deps"]:
            if any(k["kind"] != "dev" or (include_dev and current == root) for k in dep["dep_kinds"]):
                pending.append(dep["pkg"])
    return [packages[k] for k in seen]


def check_identity(packages, root, name, version, source, directory):
    actual = [(p["version"], p["source"], Path(p["manifest_path"]).resolve())
              for p in packages if p["name"] == name]
    expected = [(version, source, (root / directory / "Cargo.toml").resolve())]
    if actual != expected:
        raise ValueError(f"native {name}: expected {expected}, resolved {actual}")


def metadata(manifest):
    return json.loads(subprocess.check_output(
        [ROOT / "scripts/with-pinned-toolchain", "cargo", "metadata", "--manifest-path", manifest,
         "--format-version", "1", "--filter-platform", "aarch64-apple-darwin", "--locked", "--offline"],
        cwd=ROOT))


def preflight():
    cargo_targets = validate_recipe((ROOT / "scripts/verify-release.sh").read_text(), ROOT)
    sources = imports()

    for manifest, app in [("Cargo.toml", "rustui-playground"),
                          ("examples/external-consumer/Cargo.toml", "rustui-external-consumer-example")]:
        graph = metadata(manifest)
        selected = next(p for p in graph["packages"] if p["name"] == app and p["id"] in graph["workspace_members"])
        packages = dependencies(graph, selected["id"])
        for row in sources:
            check_identity(packages, ROOT, row["name"], row["version"], None, row["path"])
        retired = {"gpui-pre", "gpui-pre-macos", "gpui-pre-platform", "gpui-pre-apple",
                   "gpui-pre-ios", "gpui-pre-linux", "gpui-pre-windows", "gpui-pre-web",
                   "gpui-pre-wgpu", "gpui-pre-macros", "block"}
        unexpected = sorted({p["name"] for p in packages} & retired)
        if unexpected:
            raise ValueError(f"{app}: retired native dependency reachable: {unexpected}")
        if manifest == "Cargo.toml":
            by_name = {p["name"]: p for p in graph["packages"] if p["id"] in graph["workspace_members"]}
            if cargo_targets - by_name.keys():
                raise ValueError(f"unknown Cargo release targets: {cargo_targets - by_name.keys()}")
            rustui = by_name["rustui"]
            for name, kind in [("native_release_focus", "example"), ("native_release_controls", "test")]:
                if not any(t["name"] == name and kind in t["kind"] and Path(t["src_path"]).is_file() for t in rustui["targets"]):
                    raise ValueError(f"missing RustUI release {kind}: {name}")
            cosmic = json.loads((ROOT / "patches/approved/cosmic-text-initial-bidi-span-v1.json").read_text())
            if "vendor/cosmic-text-0.19.0/src/shape.rs" not in cosmic["files"]:
                raise ValueError("cosmic-text proof lost its approved source")
            check_identity(dependencies(graph, rustui["id"], include_dev=True), ROOT, "cosmic-text",
                           "0.19.0", None, "vendor/cosmic-text-0.19.0")
        print(f"{app}: locked Darwin graph uses verified owned Fast 0.1.20 and Kit 0.12.0", flush=True)


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    group = args.add_mutually_exclusive_group(required=True)
    group.add_argument("--preflight", action="store_true")
    group.add_argument("--verify", action="store_true")
    options = args.parse_args()
    failures = []
    try:
        preflight()
    except (RuntimeError, ValueError, KeyError, OSError, subprocess.CalledProcessError) as exc:
        failures.append(f"preflight: {exc}")
    if options.verify:
        for check in CHECKS:
            result = subprocess.run([sys.executable, *check], cwd=ROOT)
            if result.returncode:
                failures.append(f"{' '.join(check)} (exit {result.returncode})")
    if failures:
        sys.exit("Native release verification failures:\n" + "\n".join(failures))
