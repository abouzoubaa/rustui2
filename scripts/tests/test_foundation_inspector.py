"""Build the owned Kit crates with inspector enabled and exercise their reflection API."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[2]


class FoundationInspectorTests(unittest.TestCase):
    def test_inspector(self):
        workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory)
            manifest = [
                "[workspace]", "[package]", 'name = "rustui-inspector-proof"',
                'version = "0.0.0"', 'edition = "2024"', "[dependencies]",
            ]
            for alias, package in [
                ("gpui", "gpui-fast"), ("gpui_macros", "gpui-fast-macros"),
                ("gpui-base", "gpui-base"), ("gpui-component", "gpui-component"),
            ]:
                path = json.dumps(str(ROOT / "crates" / f"rustui-{package}"))
                manifest.append(
                    f'{alias} = {{ package = "{package}", path = {path}, features = ["inspector"] }}'
                )
            manifest.append("[patch.crates-io]")
            for name, spec in workspace["patch"]["crates-io"].items():
                path = json.dumps(str(ROOT / spec["path"]))
                manifest.append(f"{name} = {{ path = {path} }}")
            (fixture / "Cargo.toml").write_text("\n".join(manifest) + "\n")
            (fixture / "src").mkdir()
            shutil.copy(Path(__file__).with_name("inspector_reflection.rs"), fixture / "src/lib.rs")
            shutil.copy(ROOT / "Cargo.lock", fixture / "Cargo.lock")
            env = os.environ.copy()
            env.setdefault("CARGO_TARGET_DIR", str(Path.home() / ".cache/rustui-target"))
            subprocess.run(
                [ROOT / "scripts/with-pinned-toolchain", "cargo", "test", "--offline",
                 "--manifest-path", fixture / "Cargo.toml", "--lib"],
                cwd=ROOT, env=env, check=True,
            )


if __name__ == "__main__":
    unittest.main()
