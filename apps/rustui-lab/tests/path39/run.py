"""Standalone, main-thread functional check. Run from the workspace root under rustui_native.py."""
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent


def build(out):
    # Use the release Lab graph, without Cargo's dev feature unification or libtest workers.
    with (out / "lab.jsonl").open("x") as log:
        subprocess.run(["cargo", "build", "--release", "-p", "rustui-lab", "--lib", "--offline",
                        "--locked", "--features", "frame-observation",
                        "--message-format=json-render-diagnostics"], stdout=log, check=True)
    rows = [json.loads(line) for line in (out / "lab.jsonl").read_text().splitlines()]
    # Cargo may place each crate in a separate output directory.
    dependencies = {Path(p).parent for row in rows if row["reason"] == "compiler-artifact"
                    for p in row["filenames"] if p.endswith((".rlib", ".dylib"))}
    args = [f"-Ldependency={directory}" for directory in sorted(dependencies)]
    for row in rows:
        if row["reason"] == "build-script-executed":
            args.extend(f"-L{path}" for path in row["linked_paths"])
    for name in ("gpui", "gpui_platform", "gpui_macos", "rustui", "rustui_lab"):
        row, = (r for r in rows if r["reason"] == "compiler-artifact"
                and r["target"]["name"] == name and r["profile"]["opt_level"] == "3")
        if "frame-observation" not in row["features"] or row["profile"]["test"]:
            raise RuntimeError(f"wrong observer build: {row}")
        lib, = (p for p in row["filenames"] if p.endswith(".rlib"))
        print(name, row["features"], lib, flush=True)
        if name in ("gpui", "gpui_platform"):
            args.extend(["--extern", f"{name}={lib}"])
    obj = out / "layers.o"
    subprocess.run(["xcrun", "clang", "-fobjc-arc", "-Wall", "-Werror", "-c",
                    HERE / "layers.m", "-o", obj], check=True)
    exe = out / "path39"
    subprocess.run([os.environ["RUSTC"], "--edition=2024", "-C", "opt-level=3",
                    "-C", "lto=thin", "-C", "codegen-units=1",
                    "-C", f"link-arg={obj}", "-l", "framework=AppKit", "-l", "framework=QuartzCore",
                    *args, HERE / "app.rs", "-o", exe], check=True)
    return exe


def check(exe, enabled):
    env = {k: v for k, v in os.environ.items() if not k.startswith(("GPUI_", "RUSTUI_", "DYLD_"))}
    env["GPUI_FAST_NO_DISPLAY_SYNC"] = str(int(enabled))
    print("GPUI_FAST_NO_DISPLAY_SYNC", int(enabled), "step fullscreen base overlay1 overlay2", flush=True)
    # The timeout only bounds a stuck process. No durations enter any assertion.
    with exe.with_suffix(".on" if enabled else ".off").open("x") as raw:
        result = subprocess.run([exe], env=env, stdout=raw, timeout=90)
    trace = Path(raw.name).read_text()
    print(trace, end="", flush=True)
    result.check_returncode()
    rows = [line.split() for line in trace.splitlines()]
    if [r[0] for r in rows] != ["windowed", "will-enter", "did-enter", "will-exit", "did-exit", "restored"]:
        raise RuntimeError("incomplete AppKit lifecycle")
    if [rows[i][1] for i in (0, 2, 4, 5)] != ["0", "1", "0", "0"]:
        raise RuntimeError("window did not enter and leave native fullscreen")
    observations = [r[2:] for r in rows]
    on, off = ["1"] * 3, ["0"] * 3
    checks = {
        "windowed": observations[0] == off,
        "fullscreen": observations[2] == on,
        "transitions": observations == [off, on, on, on, off, off],
    }
    print("experiment assertions:", checks, flush=True)
    if enabled:
        if not all(checks.values()):
            raise RuntimeError("display sync policy failed")
    elif observations != [on] * 6:
        raise RuntimeError("expected synchronized layers throughout the default control")


if __name__ == "__main__":
    subprocess.run([sys.executable, "scripts/rustui_native.py", "--held"], check=True,
                   pass_fds=(int(os.environ["RUSTUI_NATIVE_LOCK_FD"]),))
    output = Path(sys.argv[1]).resolve()
    output.mkdir(parents=True, exist_ok=False)
    program = build(output)
    check(program, False)
    check(program, True)
