import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from check_platform_dependency_graphs import ZED_ENGINES, check_graph


class PlatformDependencyGraphTests(unittest.TestCase):
    def setUp(self):
        self.fast = f"gpui-fast v0.1.20 ({ROOT / 'crates/rustui-gpui-fast'})"

    def test_allows_fast_and_shared_helpers(self):
        output = f"{self.fast}\n\n{self.fast} (*)\ngpui-pre-http-client v0.3.15\ngpui-pre-derive-refineable v0.3.15"
        self.assertEqual(check_graph(output, ROOT), (3, []))

    def test_rejects_original_engine_and_its_platform_crates(self):
        for engine in ZED_ENGINES:
            with self.subTest(engine=engine):
                _, errors = check_graph(f"{self.fast}\n{engine} v0.3.15", ROOT)
                self.assertEqual(errors, [f"Zed engine is reachable: {engine} v0.3.15"])

    def test_rejects_a_second_fast_version_and_an_archived_source(self):
        archived = ROOT / "archive/fake"
        _, errors = check_graph(f"{self.fast}\ngpui-fast v0.1.14\nfake v1.0.0 ({archived})", ROOT)
        self.assertEqual(len(errors), 2)
        self.assertIn("archived crate is reachable", errors[0])
        self.assertIn("expected the single owned gpui-fast", errors[1])


class OwnedFastFeatureTests(unittest.TestCase):
    def test_base_test_support_reaches_owned_fast_platform_only_when_enabled(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory)
            component = json.dumps(str(ROOT / "crates/rustui-gpui-component"))
            (fixture / "Cargo.toml").write_text(
                '[workspace]\n'
                '[package]\n'
                'name = "fast-platform-feature-proof"\n'
                'version = "0.0.0"\n'
                'edition = "2024"\n'
                '[lib]\n'
                'path = "lib.rs"\n'
                '[dependencies.gpui-component]\n'
                f'path = {component}\n'
                '[features]\n'
                'test-support = ["gpui-component/test-support"]\n'
            )
            (fixture / "lib.rs").touch()
            shutil.copyfile(ROOT / "Cargo.lock", fixture / "Cargo.lock")
            tree = [
                ROOT / "scripts/with-pinned-toolchain", "cargo", "tree", "--offline",
                "--manifest-path", fixture / "Cargo.toml", "--target", "x86_64-pc-windows-msvc",
                "--edges", "normal,build", "--prefix", "none", "--format", "{p} [{f}]",
            ]
            default_graph = subprocess.check_output(tree, cwd=ROOT, text=True)
            test_graph = subprocess.check_output(
                [*tree, "--locked", "--features", "test-support"], cwd=ROOT, text=True,
            )

        platform = f"gpui-fast-platform v0.1.20 ({ROOT / 'crates/rustui-gpui-fast-platform'})"
        windows = f"gpui-fast-windows v0.1.20 ({ROOT / 'crates/rustui-gpui-fast-windows'})"
        for package in (platform, windows):
            with self.subTest(package=package):
                self.assertNotIn(package, default_graph)
                features = {
                    feature
                    for line in test_graph.splitlines() if line.startswith(f"{package} [")
                    for feature in line.partition("[")[2].partition("]")[0].split(",")
                }
                self.assertIn("test-support", features)


    def test_base_and_assets_keep_owned_fast_fixture_dependencies(self):
        crates = ROOT / "crates"
        base = tomllib.loads((crates / "rustui-gpui-base/Cargo.toml").read_text())
        assets = tomllib.loads((crates / "rustui-gpui-kit-assets/Cargo.toml").read_text())
        for manifest in (base, assets):
            with self.subTest(crate=manifest["package"]["name"]):
                platform = manifest["dev-dependencies"]["gpui-fast-platform"]
                self.assertEqual(platform["path"], "../rustui-gpui-fast-platform")
                self.assertEqual(platform["package"], "gpui-fast-platform")
                self.assertEqual(platform["version"], "=0.1.20")
                self.assertFalse(platform["default-features"])
                expected = {"font-kit", "wayland", "runtime_shaders", "multithreaded", "x11"}
                if manifest is base:
                    expected.add("bench-support")
                self.assertEqual(set(platform["features"]), expected)

        dev = base["dev-dependencies"]
        self.assertEqual(dev["criterion"]["version"], "0.8")
        self.assertEqual(dev["indoc"]["version"], "2")
        self.assertEqual(dev["gpui-fast"]["package"], "gpui-fast")
        self.assertEqual(dev["gpui-fast"]["version"], "=0.1.20")
        self.assertEqual(set(dev["gpui-fast"]["features"]), {
            "windows-manifest-provided-by-host", "test-support", "bench-support",
        })

    def test_owned_fast_routes_preserve_the_archive_wiring(self):
        macos = 'cfg(target_os = "macos")'
        windows = 'cfg(target_os = "windows")'
        routes = (
            ("fast", None, "dependencies", "gpui_macros", "fast-macros"),
            ("fast-platform", None, "dependencies", "gpui", "fast"),
            ("fast-platform", macos, "dependencies", "gpui_macos", "fast-macos"),
            ("fast-platform", windows, "dependencies", "gpui", "fast"),
            ("fast-macos", None, "dependencies", "gpui", "fast"),
            ("fast-macos", macos, "dependencies", "gpui_apple", "fast-apple"),
            ("fast-apple", None, "dependencies", "gpui", "fast"),
            ("base", None, "dependencies", "gpui-fast", "fast"),
            ("base", None, "dependencies", "gpui-fast-platform", "fast-platform"),
            ("base", None, "dev-dependencies", "gpui-fast", "fast"),
            ("base", None, "dev-dependencies", "gpui-fast-platform", "fast-platform"),
            ("component", None, "dependencies", "gpui-fast", "fast"),
            ("kit-assets", None, "dependencies", "gpui-fast", "fast"),
        )
        manifests = {
            name: tomllib.loads((ROOT / "crates" / f"rustui-gpui-{name}" / "Cargo.toml").read_text())
            for name, *_ in routes
        }
        for owner, target, kind, alias, dependency in routes:
            with self.subTest(crate=owner, target=target, kind=kind, alias=alias):
                manifest = manifests[owner]
                section = manifest["target"][target] if target else manifest
                spec = section[kind][alias]
                self.assertEqual(spec["path"], f"../rustui-gpui-{dependency}")
                self.assertEqual(spec["package"], f"gpui-{dependency}")
                self.assertEqual(spec["version"], "=0.1.20")

        for name in ("base", "component", "kit-assets"):
            with self.subTest(crate=name):
                manifest = manifests[name]
                self.assertEqual(manifest["features"]["default"], ["gpui-fast"])
                self.assertNotIn("gpui-pre", manifest["features"])
                self.assertNotIn("gpui", manifest["dependencies"])
