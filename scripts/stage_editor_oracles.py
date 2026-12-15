"""Prepare the published Kit library's private editor tests against RustUI's offline graph."""
import argparse
import json
from pathlib import Path
import re
import shutil
import sys
import tomllib


def manifest_for_tests(source, root):
    manifest = (source / "Cargo.toml").read_text()
    # A library tested as a standalone workspace also resolves *inactive*
    # registry features and upstream's dev tools. RustUI vendors its own graph.
    locked = {p["name"] for p in tomllib.loads((root / "Cargo.lock").read_text())["package"]}
    tables = re.split(r"(?=^\[)", manifest, flags=re.MULTILINE)
    omitted = set()
    for index, table in enumerate(tables):
        header = re.match(r'^\[(?:.*\.)?(dev-dependencies|dependencies)\.([\w-]+)\]\n', table)
        if not header:
            continue
        kind, alias = header.groups()
        table_data = tomllib.loads(table)
        if "target" in table_data:
            # This block contains a single Cargo target selector.
            (table_data,) = table_data["target"].values()
        dependency = table_data[kind][alias]
        if dependency.get("package", alias) not in locked:
            if kind != "dev-dependencies" and not dependency.get("optional"):
                raise ValueError(f"Required dependency missing from Cargo.lock: {alias}")
            omitted.add(alias)
            tables[index] = ""
        elif kind == "dev-dependencies":
            # bench-support brings the unpublished allocator fixture used by
            # the separate Lab. The editor oracles use Fast's test window.
            tables[index] = table.replace('    "bench-support",\n', '')

    for index, table in enumerate(tables):
        if table.startswith("[features]"):
            features = tomllib.loads(table)["features"]
            supported = {"default", "gpui-fast", "test-support", "tree-sitter", "tree-sitter-rust"}
            selected = {name: edges for name, edges in features.items() if name in supported}
            for name, edges in selected.items():
                for edge in edges:
                    dependency = edge.removeprefix("dep:").split("/")[0].rstrip("?")
                    if dependency in omitted:
                        raise ValueError(f"Feature {name} requires missing dependency {edge}")
            tables[index] = "[features]\n" + "".join(
                f"{json.dumps(name)} = {json.dumps(edges)}\n" for name, edges in selected.items()
            )
    manifest = re.sub(r'path = "(\.\./[^"]+)"', lambda m: "path = " + json.dumps(str((source / m[1]).resolve())), "".join(tables))
    return manifest + "\n[workspace]\n" + patch_sources(root)


def patch_sources(root):
    patches = tomllib.loads((root / "Cargo.toml").read_text())["patch"]["crates-io"]
    return "[patch.crates-io]\n" + "".join(
        f"{json.dumps(name)} = {{ path = {json.dumps(str(root / spec['path']))} }}\n"
        for name, spec in patches.items()
    )


def stage_native_text(root, fixture):
    # Run the actual Fast font and CoreText tests as an external consumer.
    # Their package-wide dev dependencies are outside the shipped workspace.
    fixture.mkdir()
    fast = root / "crates/rustui-gpui-fast"
    apple = root / "crates/rustui-gpui-fast-apple"
    manifest = f"""[workspace]
[package]
name = "rustui-native-text-oracles"
version = "0.0.0"
edition = "2024"
[lib]
path = "oracles.rs"
[dependencies]
anyhow = "1"
gpui = {{ package = "gpui-fast", path = {json.dumps(str(fast))}, features = ["test-support"] }}
gpui_apple = {{ package = "gpui-fast-apple", path = {json.dumps(str(apple))}, features = ["test-support", "font-kit"] }}
"""
    (fixture / "Cargo.toml").write_text(manifest + patch_sources(root))
    shutil.copy2(root / "Cargo.lock", fixture / "Cargo.lock")
    (fixture / "oracles.rs").write_text(
        "pub use gpui::*;\npub use gpui_apple::AppleTextSystem;\n"
        + f'#[path = {json.dumps(str(fast / "src/fast/tests/font_resolution.rs"))}] mod font_resolution;\n'
        + f'#[path = {json.dumps(str(apple / "src/fast/truncation_tests.rs"))}] mod truncation;\n'
    )


def stage(root, fixture, package):
    source = root / "crates" / f"rustui-gpui-{package}"
    shutil.copytree(source, fixture)
    # Keep all private tests for the highlighter and the visible-row cache.
    # Other upstream unit modules use fixtures excluded from the .crate.
    related = {
        "src/input/base/prepaint_reuse.rs",
        "src/input/editor/display_map/text_wrapper.rs",
        "src/text/editor_host.rs",
    }
    for path in (fixture / "src").rglob("*.rs"):
        if path.parent == fixture / "src/highlighter" or path.relative_to(fixture).as_posix() in related:
            continue
        text = path.read_text()
        text = re.sub(
            r"#\[cfg\((?:test|all\(test,[^\n]+\))\)\](?=\s*(?:#\[[^\n]+\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(?!longest_line_reuse_tests\b))",
            "#[cfg(any())]", text,
        )
        path.write_text(text)
    (fixture / "Cargo.toml").write_text(manifest_for_tests(source, root))
    shutil.copy2(root / "Cargo.lock", fixture / "Cargo.lock")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    if sys.platform == "darwin":
        stage_native_text(root, args.destination / "native-text")
    for package in ("base", "component"):
        stage(root, args.destination / package, package)
