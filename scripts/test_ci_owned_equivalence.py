"""Build the historical CI selections against the shipped macOS Cargo lock."""
import argparse
import difflib
import json
import os
import re
import shutil
import subprocess
import tomllib
from pathlib import Path

from perf.test_text_scene_work import prepare
from prepare_gpui_kit_09_fixture import extract_verified_crate
from rustui_native import native_lock, native_run, selected_tests

ROOT = Path(__file__).resolve().parents[1]
KIT_TREE = "7fa360ad951364126c9d76b4842e2765b054c19f"
KIT_FILES = (
    "crates/assets/assets/icons/arrow-up.svg",
    "crates/assets/assets/icons/search.svg",
    "crates/base/src/dock/mod.rs",
    "examples/fixtures/test.md",
    "themes/aurora.json",
)
CASES = {
    "gpui": (
        "text_system::line_layout::tests::backend_wrapped_rows_use_row_local_bidi_geometry_for_caret_and_hits",
        "window::tests::inert_scope_skips_tab_and_rejects_direct_focus",
    ),
    "gpui_component": (
        "menu::popup_menu::tests::disabled_selected_popup_menu_item_ignores_confirm",
        "menu::popup_menu::tests::selection_recovery_skips_disabled_items_and_wraps",
        "input::syntax_context::tests::json_string_content_is_string_context",
        "input::syntax_context::tests::test_changed_source_matches_fresh_provider",
        "diff::tests::setting_or_clearing_a_syntax_highlighter_prepares_the_files_again",
    ),
    "gpui_macos": (
        "window::anchored_popup_placement_tests::anchor_and_gravity_flip_together_at_screen_edges",
        "window::anchored_popup_placement_tests::anchor_points_and_gravity_follow_top_left_popup_coordinates",
        "window::anchored_popup_placement_tests::anchor_rect_conversion_respects_parent_bounds_and_flip_state",
        "window::anchored_popup_placement_tests::fractional_logical_anchor_pixels_convert_to_appkit_points_without_scaling",
        "window::anchored_popup_placement_tests::gravity_flips_only_the_requested_axis",
        "window::anchored_popup_placement_tests::overflow_score_reports_only_clipped_distance",
        "window::anchored_popup_placement_tests::oversized_popup_resizes_to_negative_origin_visible_frame",
        "window::anchored_popup_placement_tests::screen_selection_handles_negative_stacked_origins_and_main_fallback",
        "window::tests::nested_grabbing_popups_dismiss_leaf_before_parent",
        "window::tests::parent_close_only_dismisses_managed_grabbing_popups",
    ),
}


def stage(fixture, archive):
    # Reuse Fast's pinned image, fonts and upstream perf attribute implementation.
    prepare(fixture)
    kit = fixture / "crates/rustui-gpui-component"
    (kit / "src").unlink()
    shutil.copytree(ROOT / "crates/rustui-gpui-component/src", kit / "src")
    # Relative include paths must resolve inside the staged workspace.
    for directory in ("examples", "themes"):
        dest = fixture / directory
        source = dest.resolve()
        dest.unlink()
        dest.mkdir()
        for child in source.iterdir():
            (dest / child.name).symlink_to(child)
    for name in KIT_FILES:
        destination = fixture / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        if not destination.resolve().is_relative_to(fixture):
            raise ValueError(f"fixture input would overwrite the checkout: {destination}")
        destination.write_bytes(subprocess.check_output(["git", "-C", ROOT, "show", f"{KIT_TREE}:{name}"]))

    # Cargo omits the dev edges of excluded packages. Restore only the macro
    # used by Kit's debug inspector tests, from Kit's original published lock.
    packages = tomllib.loads((kit / "Cargo.lock").read_text())["package"]
    indoc, = [p for p in packages if p["name"] == "indoc"]
    extract_verified_crate(archive, {**indoc, "archive_sha256": indoc["checksum"]},
                           fixture / "budget-vendor" / f"indoc-{indoc['version']}")
    # Cargo refuses to test an excluded package with any dev-dependency
    # declarations. Its Fast dev edge duplicates the selected RustUI test edge.
    manifest = kit / "Cargo.toml"
    text = manifest.read_text()
    dev = tomllib.loads(text)["dev-dependencies"]
    if set(dev) != {"gpui-fast", "indoc"} or set(dev["gpui-fast"]["features"]) != {
        "test-support", "windows-manifest-provided-by-host"
    }:
        raise ValueError("review changed Kit test dependencies")
    # Remove only those exact TOML tables; preserve every normal dependency.
    tables = re.split(r"(?=^\[)", text, flags=re.M)
    retained = [table for table in tables if not table.startswith("[dev-dependencies.")]
    retained.append(f'\n[dependencies.indoc]\nversion = "={indoc["version"]}"\n')
    manifest.write_text("".join(retained))


def verify_lock(fixture):
    def packages(path):
        return {
            (p["name"], p["version"], p.get("source")): p
            for p in tomllib.loads(path.read_text())["package"]
        }

    shipped = packages(ROOT / "Cargo.lock")
    staged = packages(fixture / "Cargo.lock")
    helpers = {
        ("indoc", "2.0.7", "registry+https://github.com/rust-lang/crates.io-index"),
        ("perf", "0.1.0", None),
        ("util_macros", "0.1.0", None),
    }
    if staged.keys() - shipped.keys() != helpers or shipped.keys() - staged.keys():
        raise ValueError("staged package set differs beyond the three test helpers")
    for key, original in shipped.items():
        expected = original.copy()
        addition = {"gpui-component": "indoc", "gpui-fast": "util_macros"}.get(key[0])
        if addition:
            expected["dependencies"] = sorted([*original["dependencies"], addition])
        if staged[key] != expected:
            raise ValueError(f"shipped lock entry differs for {key}: {staged[key]} vs {expected}")


def run(evidence, archive, fd):
    fixture = evidence / "workspace"
    fixture.mkdir()
    stage(fixture, archive)
    env = {**os.environ, "CARGO_TARGET_DIR": str(Path.home() / ".cache/rustui-target")}
    cargo = [str(ROOT / "scripts/with-pinned-toolchain"), "cargo", "--config",
             f"source.vendored-sources.directory='{fixture / 'budget-vendor'}'"]

    def capture(name, command, cwd=fixture):
        print(name, command, flush=True)
        with (evidence / f"{name}.out").open("x") as out, (evidence / f"{name}.err").open("x") as err:
            result = native_run(fd, command, cwd=cwd, env=env, stdout=out, stderr=err)
        (evidence / f"{name}.exit").write_text(f"{result.returncode}\n")
        result.check_returncode()
        return (evidence / f"{name}.out").read_text()

    capture("resolve", cargo + ["update", "-p", "gpui-fast", "-p", "gpui-component", "--offline"])
    verify_lock(fixture)
    packages = ["-p", "rustui", "-p", "gpui-component", "-p", "gpui-fast", "-p", "gpui-fast-macos"]
    tree = ["tree", "--target", "aarch64-apple-darwin", *packages, "--features",
            "rustui/test-support", "--locked", "--offline", "-e", "normal,build,dev", "--format", "{p} [{f}]"]

    def feature_nodes(output):
        return set(re.findall(r"^[│ ├─└]*(\S+ v\S+.*?\])(?: \(\*\))?$", output, re.M))

    shipped_tree = capture("shipped-tree", cargo[:2] + tree, ROOT)
    shipped = feature_nodes(shipped_tree)
    staged = feature_nodes(capture("staged-tree", cargo + tree).replace(str(fixture), str(ROOT)))
    if not shipped or not staged:
        raise ValueError("Cargo reported an empty native dependency tree")
    difference = {"only_shipped": sorted(shipped - staged), "only_staged": sorted(staged - shipped)}
    (evidence / "feature-difference.json").write_text(json.dumps(difference, indent=2) + "\n")
    # Pruning only affects the display. Cargo still resolves all features with
    # the instrumentation enabled. Compare normal, build and dev edges verbatim.
    projected = capture("projected-tree", cargo + tree + ["--prune", "util_macros", "--prune", "indoc"])
    projected = projected.replace(str(fixture), str(ROOT))
    (evidence / "shipped-edges.diff").write_text("".join(difflib.unified_diff(
        shipped_tree.splitlines(True), projected.splitlines(True), "shipped", "instrumented"
    )))
    output = capture("build", cargo + ["test", *packages, "--lib", "--features",
                     "rustui/test-support", "--locked", "--offline", "--no-run",
                     "--message-format=json-render-diagnostics"])
    tests = {}
    for row in map(json.loads, output.splitlines()):
        if row.get("executable") and row["target"]["name"] in CASES:
            tests[row["target"]["name"]] = row["executable"]
    for target, names in CASES.items():
        log = capture(target, [tests[target], "--exact", "--test-threads=1", *names])
        passed = re.findall(r"^test (\S+) \.\.\. ok$", log, re.M)
        if sorted(selected_tests(log)) != sorted(names) or sorted(passed) != sorted(names):
            raise ValueError(f"incomplete {target} test selection")
    helpers = {"indoc", "util_macros", "perf"}
    if shipped_tree != projected or shipped != {node for node in staged if node.split()[0] not in helpers}:
        raise ValueError(f"native dependency graphs differ. See {evidence / 'shipped-edges.diff'}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("evidence", type=Path, help="new directory for the fixture and raw results")
    parser.add_argument("indoc_archive", type=Path, help="indoc-2.0.7.crate from the Cargo cache")
    args = parser.parse_args()
    evidence = args.evidence.resolve()
    evidence.mkdir()
    with native_lock() as lock:
        run(evidence, args.indoc_archive.resolve(), lock)
