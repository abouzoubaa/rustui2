"""Run the gutter guards from a checkout of the candidate. Requires the Fast vendor branch."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

root = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
sys.path.insert(0, str(root / "scripts"))
from stage_work_budget_fixture import stage

# This commit's tree is the verified vendor/gpui-fast v0.1.20 release tree.
vendor_commit = "431221c22512fd71dbfc8eabb46836229b4948a2"
assets = (
    "assets/fonts/lilex/Lilex-Regular.ttf",
    "assets/fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf",
    "assets/fonts/sbix-test/SbixTest.ttf",
)
env = os.environ | {"CARGO_TARGET_DIR": str(Path.home() / ".cache" / "rustui-target")}
cargo = [str(root / "scripts/with-pinned-toolchain"), "cargo", "test", "--locked", "--offline"]
lock_hash = hashlib.sha256((root / "Cargo.lock").read_bytes()).digest()

subprocess.run(cargo + ["-p", "rustui", "--test", "rendering_parity",
                       "gutter_digit_pair_probes_keep_native_positions_and_fallback_fonts",
                       "--", "--test-threads=1"], cwd=root, env=env, check=True)
with TemporaryDirectory(prefix="rustui-gutter-native-") as directory:
    scratch = Path(directory).resolve()
    stage(root, scratch)
    manifest = scratch / "Cargo.toml"
    contents = manifest.read_text()
    package_line = '    "crates/rustui-gpui-fast-apple",\n'
    assert package_line in contents.partition("members = [")[0]
    manifest.write_text(contents.replace(package_line, "", 1).replace(
        "members = [", "members = [\n" + package_line, 1))
    apple = scratch / "crates/rustui-gpui-fast-apple/Cargo.toml"
    benchmark_feature = 'bench-support = ["gpui/bench-support"]'
    assert benchmark_feature in apple.read_text()
    # Workspace membership resolves optional benchmark dependencies absent from
    # the offline release vendor directory. This fixture enables only native tests.
    apple.write_text(apple.read_text().replace(benchmark_feature, ""))
    # rustc follows directory symlinks before resolving the historical test
    # fixture's relative include paths. Make those source directories local.
    apple_src = apple.parent / "src"
    assert apple_src.is_symlink()
    apple_src.unlink()
    shutil.copytree(root / "crates/rustui-gpui-fast-apple/src", apple_src)
    asset_root = scratch / "assets"
    assert asset_root.is_symlink()
    asset_root.unlink()
    shutil.copytree(root / "assets", asset_root)
    for asset in assets:
        path = scratch / asset
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(subprocess.check_output(
            ["git", "-C", str(root), "show", f"{vendor_commit}:{asset}"]))
    shared_fixture = Path("src/fast/rounded_clip_fixtures.rs")
    historical_path = scratch / "crates/gpui" / shared_fixture
    historical_path.parent.mkdir(parents=True)
    historical_path.symlink_to(root / "crates/rustui-gpui-fast" / shared_fixture)
    linux = root / "vendor/gpui-fast-linux-0.1.20"
    occluders = Path("src/fast/composition/occluders.rs")
    expected = json.loads((linux / ".cargo-checksum.json").read_text())["files"][occluders.as_posix()]
    assert hashlib.sha256((linux / occluders).read_bytes()).hexdigest() == expected
    linux_path = scratch / "crates/gpui_linux" / occluders
    linux_path.parent.mkdir(parents=True)
    linux_path.symlink_to(linux / occluders)
    subprocess.run(cargo + ["-p", "gpui-fast-apple", "--lib", "--features",
                           "font-kit,runtime_shaders,test-support,objc2-core-video/CVBase",
                           "native_digit_probes_read_immutable_style_once_per_face",
                           "--", "--test-threads=1"], cwd=scratch, env=env, check=True)
    assert hashlib.sha256((scratch / "Cargo.lock").read_bytes()).digest() == lock_hash
