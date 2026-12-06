#!/usr/bin/env python3
"""Run the native R-PERF-1 crate tests with Fast's unpublished test fixtures."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from stage_work_budget_fixture import stage

# The v0.1.20 mirror and upstream release have this same tree.
TREE = "f9cedb93af1cd0369f59d1c8fce8cdb0027e55a7"
CORE = Path("crates/rustui-gpui-fast")
APPLE = Path("crates/rustui-gpui-fast-apple")


def upstream(path):
    return subprocess.check_output(["git", "-C", ROOT, "show", f"{TREE}:{path}"])


def prepare(root):
    stage(ROOT, root)
    for package in (CORE, APPLE):
        # include_bytes! walks up from the physical src directory.
        for child in ("src", "examples"):
            dest = root / package / child
            if dest.is_symlink():
                source = dest.resolve()
                dest.unlink()
                shutil.copytree(source, dest)
    assets = root / "assets"
    source = assets.resolve()
    assets.unlink()
    assets.mkdir()
    for child in source.iterdir():
        if child.name != "fonts":
            (assets / child.name).symlink_to(child, target_is_directory=child.is_dir())
    files = {
        CORE / "examples/image/exif-orientation-rotate-180.jpg":
            "crates/gpui/examples/image/exif-orientation-rotate-180.jpg",
        Path("crates/util_macros/src/util_macros.rs"): "crates/util_macros/src/util_macros.rs",
        Path("tooling/perf/src/lib.rs"): "tooling/perf/src/lib.rs",
        Path("tooling/perf/src/implementation.rs"): "tooling/perf/src/implementation.rs",
    }
    for font in ("lilex/Lilex-Regular.ttf", "ibm-plex-sans/IBMPlexSans-Regular.ttf",
                 "sbix-test/SbixTest.ttf"):
        path = Path("assets/fonts") / font
        files[path] = path
    for dest, blob in files.items():
        path = root / dest
        if not path.resolve().is_relative_to(root):
            raise ValueError(f"fixture path escapes the temporary workspace: {path}")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(upstream(blob))

    for dest, source in [
        ("crates/gpui/src/fast/rounded_clip_fixtures.rs", CORE / "src/fast/rounded_clip_fixtures.rs"),
        ("crates/gpui_linux/src/fast/composition/occluders.rs",
         "vendor/gpui-fast-linux-0.1.20/src/fast/composition/occluders.rs"),
    ]:
        path = root / dest
        if not path.resolve().is_relative_to(root):
            raise ValueError(f"fixture path escapes the temporary workspace: {path}")
        path.parent.mkdir(parents=True)
        path.symlink_to(ROOT / source)

    # Supply the two upstream path dependencies of the core library's #[perf]
    # tests. Their workspace manifest entries belong to the upstream workspace.
    (root / "tooling/perf/Cargo.toml").write_text(
        '[package]\nname="perf"\nversion="0.1.0"\nedition="2024"\n'
        '[features]\ncli=["dep:serde_json"]\n[dependencies]\n'
        'collections={package="gpui-pre-collections",version="=0.3.15"}\n'
        'serde={version="1",features=["derive"]}\nserde_json={version="1",optional=true}\n'
    )
    (root / "crates/util_macros/Cargo.toml").write_text(
        '[package]\nname="util_macros"\nversion="0.1.0"\nedition="2024"\n'
        '[lib]\npath="src/util_macros.rs"\nproc-macro=true\n[dependencies]\nquote="1"\n'
        'syn={version="2",features=["full","extra-traits","clone-impls","parsing","printing"]}\n'
        'perf={path="../../tooling/perf",default-features=false}\n'
    )
    with (root / CORE / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[dependencies.util_macros]\npath="../util_macros"\n')


def locked_packages(root):
    with (root / "Cargo.lock").open("rb") as lock:
        return {(p["name"], p["version"], p.get("source")) for p in tomllib.load(lock)["package"]}


def run(root):
    prepare(root)
    cargo = [ROOT / "scripts/with-pinned-toolchain", "cargo"]
    env = {**os.environ, "CARGO_TARGET_DIR": os.environ.get(
        "CARGO_TARGET_DIR", str(Path.home() / ".cache/rustui-target"))}
    before = locked_packages(root)
    subprocess.run(cargo + ["update", "-p", "gpui-fast", "--offline"], cwd=root, env=env, check=True)
    expected = before | {("perf", "0.1.0", None), ("util_macros", "0.1.0", None)}
    if locked_packages(root) != expected:
        raise ValueError("unexpected change to the fixture's locked package set")
    tests = {
        "gpui": [
            "fast::scene::tests::sprite_keys_use_one_word_only_when_all_four_fields_fit",
            "fast::scene::tests::sprite_sort_keeps_every_bit_of_its_keys",
            "fast::scene::tests::sprite_sort_is_a_stable_sort_by_order_texture_and_tile",
            "fast::tests::layers::footprints::a_rotated_sprite_change_dirties_every_tile_it_turns_into",
            "fast::tests::interactive_text::the_stretches_are_where_the_index_under_the_pointer_is_clickable",
        ],
        "gpui_apple": [
            "text_system::tests::syntax_runs_read_native_metrics_once_per_face_across_sizes",
            "fast::damage::frame::proof::policy::tests::large_and_unsupported_runs_do_not_alternate_retained_and_direct",
        ],
    }
    build = subprocess.run(cargo + [
        "test", "-p", "gpui-fast", "-p", "gpui-fast-apple", "-p", "rustui", "--lib",
        "--features", "rustui/test-support", "--no-run", "--message-format=json-render-diagnostics",
        "--locked", "--offline",
    ], cwd=root, env=env, stdout=subprocess.PIPE, text=True, check=True)
    binaries = {}
    for line in build.stdout.splitlines():
        item = json.loads(line)
        if item.get("executable") and item["target"]["name"] in tests:
            binaries[item["target"]["name"]] = item["executable"]
    for target, names in tests.items():
        binary = binaries[target]
        available = subprocess.check_output([binary, "--list"], cwd=root, text=True).splitlines()
        for name in names:
            if f"{name}: test" not in available:
                raise ValueError(f"missing test {name}")
            subprocess.run([binary, name, "--exact"], cwd=root, env=env, check=True)


if __name__ == "__main__":
    if sys.platform != "darwin":
        raise SystemExit("The CoreText and Metal controls require macOS.")
    tree = subprocess.run(["git", "-C", ROOT, "cat-file", "-e", TREE + "^{tree}"], capture_output=True)
    if tree.returncode:
        raise SystemExit("Fetch origin vendor/gpui-fast to supply Fast 0.1.20's test fixtures.")
    with tempfile.TemporaryDirectory(prefix="rustui-text-scene-work-") as temp:
        run(Path(temp).resolve())
