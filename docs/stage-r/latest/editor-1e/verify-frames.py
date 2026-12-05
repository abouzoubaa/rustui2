"""Capture and compare the complete editor surface on a matched macOS host.

Run from the checkout being tested. The output directory must be new.
The reference is a JSON document written by this script with --capture-only.
Requires Pillow to decode the native PNGs.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

from PIL import Image

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("output", type=Path)
compare = parser.add_mutually_exclusive_group(required=True)
compare.add_argument("--reference", type=Path)
compare.add_argument("--capture-only", action="store_true")
args = parser.parse_args()
root = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
if sys.platform != "darwin":
    parser.error("the fixtures require native macOS and Metal")
sys.path.insert(0, str(root / "scripts"))
from stage_work_budget_fixture import stage

sha = subprocess.check_output(["git", "-C", root, "rev-parse", "HEAD"], text=True).strip()
subprocess.run(["git", "-C", root, "diff", "--quiet", "HEAD", "--", "apps", "crates", "Cargo.lock"], check=True)
out = args.output.resolve()
out.mkdir(parents=True, exist_ok=False)
source_test_commit = "d857ac633393c88b45bfdf3ff10bb6f16e6f9492"
test_path = "apps/rustui-lab/src/g0/first_paint_tests.rs"
tests = ["first_and_settled_delimiter", "wrapped_mixed_script_preedit", "reversed_selection_and_caret_return"]
names = {f"{case}-{stage}" for case in ("newline-middle", "block-close", "string-close") for stage in ("first", "settled")}
names.update(("arabic-preedit", "japanese-preedit", "selection-selected", "selection-away", "selection-returned"))
env = os.environ | {
    "CARGO_TARGET_DIR": str(Path.home() / ".cache/rustui-target"),
    "RUSTUI_G5_PROFILE": "1",
    "RUSTUI_DAMAGE": "0",
    "RUSTUI_G5_PREPAINT_VERIFY": "1",
    "RUSTUI_EDITOR_FRAME_OUTPUT": str(out),
}
with TemporaryDirectory(prefix="rustui-editor-frames-") as directory:
    fixture = Path(directory).resolve()
    stage(root, fixture)
    for src in (Path("apps/rustui-lab/src"), Path("crates/rustui-gpui-base/src")):
        staged = fixture / src
        assert staged.is_symlink()
        staged.unlink()
        shutil.copytree(root / src, staged)
    (fixture / test_path).write_bytes(subprocess.check_output(
        ["git", "-C", root, "show", f"{source_test_commit}:{test_path}"]))
    file = fixture / "crates/rustui-gpui-base/src/scrollbar.rs"
    code = file.read_text().replace("Instant::now()", "sample_clock()")
    pos = code.index("let now = sample_clock();", code.index("    fn prepaint("))
    code = code[:pos] + "SCROLL_FRAME.set(SCROLL_FRAME.get()+1);" + code[pos:]
    code += """
thread_local! {static SCROLL_FRAME:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}
fn sample_clock()->Instant {
 static ORIGIN:std::sync::OnceLock<Instant>=std::sync::OnceLock::new();
 *ORIGIN.get_or_init(Instant::now)+std::time::Duration::from_nanos(SCROLL_FRAME.get()*16_666_667)
}
"""
    file.write_text(code)
    for name in tests:
        subprocess.run([root / "scripts/with-pinned-toolchain", "cargo", "test", "-p", "rustui-lab",
                        "--lib", "--features", "headless-bench", "--locked", "--offline", name,
                        "--", "--nocapture", "--test-threads=1"], cwd=fixture, env=env, check=True)
frames = {}
for path in sorted(out.glob("*.png")):
    with Image.open(path) as img:
        assert img.size == (2400, 1600), (path, img.size)
        frames[path.stem] = hashlib.sha256(img.convert("RGBA").tobytes()).hexdigest()
if set(frames) != names:
    sys.exit(f"unexpected frame set: missing={names - frames.keys()} extra={frames.keys() - names}")
result = {"commit": sha, "macOS": platform.mac_ver()[0], "clock_source_sha256": hashlib.sha256(code.encode()).hexdigest(),
          "rgba_sha256": frames}
(out / "frames.json").write_text(json.dumps(result, indent=2) + "\n")
if args.reference:
    ref = json.loads(args.reference.read_text())
    if ref["clock_source_sha256"] != result["clock_source_sha256"]:
        sys.exit("the two fixtures used different scrollbar clock sources")
    mismatch = [name for name in sorted(names) if ref["rgba_sha256"].get(name) != frames[name]]
    if mismatch:
        sys.exit(f"complete RGBA surfaces differ: {mismatch}")
    print(f"All {len(frames)} full-size native readbacks match.")
