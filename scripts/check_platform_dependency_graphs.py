#!/usr/bin/env python3
"""Require the owned Fast engine in each supported platform's locked Cargo graph."""
from pathlib import Path
import subprocess


ROOT = Path(__file__).resolve().parents[1]
TARGETS = (
    "aarch64-apple-darwin",
    "x86_64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
    "wasm32-unknown-unknown",
)
ZED_ENGINES = {
    "gpui-pre" + suffix for suffix in
    ("", "-platform", "-macos", "-apple", "-ios", "-linux", "-windows", "-web", "-wgpu", "-macros")
}


def check_graph(output, root):
    packages = {line.strip().removesuffix(" (*)") for line in output.splitlines() if line.strip()}
    fast_engines = set()
    errors = []
    for package in sorted(packages):
        name, version, *source = package.split(maxsplit=2)
        if name in ZED_ENGINES:
            errors.append(f"Zed engine is reachable: {package}")
        origin = source[0] if source else ""
        if origin.startswith("(") and origin.endswith(")"):
            path = Path(origin[1:-1]).resolve()
            if path.is_relative_to(root / "archive"):
                errors.append(f"archived crate is reachable: {package}")
        else:
            path = None
        if name == "gpui-fast":
            fast_engines.add((version, path))
    expected = {("v0.1.20", root / "crates/rustui-gpui-fast")}
    if fast_engines != expected:
        errors.append(f"expected the single owned gpui-fast v0.1.20, got {fast_engines}")
    return len(packages), errors


def main():
    failed = False
    for target in TARGETS:
        output = subprocess.check_output(
            ["cargo", "tree", "--workspace", "--locked", "--offline", "--target", target,
             "--edges", "normal,build,dev", "--prefix", "none", "--format", "{p}"],
            cwd=ROOT, text=True,
        )
        count, errors = check_graph(output, ROOT)
        if errors:
            failed = True
            print(f"{target}: " + "\n".join(errors), flush=True)
        else:
            print(f"{target}: {count} packages, zero Zed engines, one owned Fast 0.1.20", flush=True)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
