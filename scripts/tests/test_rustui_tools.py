import json
from pathlib import Path
import runpy
import sys
import tempfile
import unittest
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
TOOLS = runpy.run_path(str(SCRIPTS / "rustui-tools"))
sys.path.pop(0)


class WorkflowCacheTests(unittest.TestCase):
    def test_fixture_reuses_linked_sources_and_keys_manifest_changes(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ("apps/Lab", "crates", "vendor"):
                (root / name).mkdir(parents=True)
            paths = ("Cargo.toml", "Cargo.lock", "apps/Lab/Cargo.toml",
                     "apps/Lab/lib.rs", "scripts/rustui-tools",
                     "scripts/stage_work_budget_fixture.py", "scripts/check_work_budgets.py")
            for name in paths:
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(name)
            fixture = TOOLS["budget_fixture"]
            with patch.dict(fixture.__globals__, ROOT=root, CACHE=root / "target/rustui-tools"):
                first = fixture()
                (root / "apps/Lab/lib.rs").write_text("edited source")
                self.assertEqual(fixture(), first)
                self.assertEqual((first / "apps/Lab/lib.rs").read_text(), "edited source")

                (root / "apps/Lab/Cargo.toml").write_text("edited manifest")
                second = fixture()
                self.assertNotEqual(first, second)
                self.assertEqual((second / "apps/Lab/Cargo.toml").read_text(), "edited manifest")
                (second / "apps/Lab/Cargo.toml").write_text("corrupt manifest")
                with self.assertRaisesRegex(ValueError, "fixture contents changed"):
                    fixture()

    def test_frozen_reference_rejects_changed_binary_and_inputs(self):
        with tempfile.TemporaryDirectory() as folder:
            bucket = Path(folder)
            build = bucket / "build"
            build.mkdir()
            for name in TOOLS["FROZEN"]:
                (build / name).write_text(name)
            inputs = {"revision": "example", "flags": ["--release", "--locked", "--offline"]}
            identity = {"inputs": inputs, "outputs": {
                name: TOOLS["digest"](build / name) for name in TOOLS["FROZEN"]
            }}
            (build / "identity.json").write_text(json.dumps(identity))
            frozen = build.rename(bucket / TOOLS["key"](identity))
            validate = TOOLS["validate_reference"]
            self.assertEqual(validate(bucket, inputs), frozen)
            with self.assertRaisesRegex(ValueError, "reference identity changed"):
                validate(bucket, dict(inputs, revision="different"))
            (frozen / "lab").write_text("changed binary")
            with self.assertRaisesRegex(ValueError, "reference contents changed"):
                validate(bucket, inputs)

    def test_reference_publication_reuses_the_same_read_only_entry(self):
        with tempfile.TemporaryDirectory() as folder:
            freeze = TOOLS["freeze_reference"]
            calls = []

            def run(command, *args, **options):
                calls.append(command[0])
                if command[0] == "/bin/bash":
                    build = command[-1]
                    build.mkdir()
                    for name in TOOLS["FROZEN"]:
                        (build / name).write_text(name)

            with patch.dict(freeze.__globals__, CACHE=Path(folder), run=run,
                            reference_environment=lambda cache: {},
                            reference_inputs=lambda source, env: {"revision": "example"}):
                first = freeze(Path(folder))
                self.assertEqual(freeze(Path(folder)), first)
                self.assertEqual(first.stat().st_mode & 0o777, 0o555)
                self.assertEqual((first / "identity.json").stat().st_mode & 0o777, 0o444)
                self.assertEqual(calls, ["/bin/bash", "shasum"])


if __name__ == "__main__":
    unittest.main()
