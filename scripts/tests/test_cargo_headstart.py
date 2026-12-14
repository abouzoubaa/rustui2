from __future__ import annotations

import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
LAUNCHER = ROOT / "scripts" / "cargo-headstart"


class CargoHeadstartTests(unittest.TestCase):
    def isolated_launcher(self, root: Path) -> Path:
        # Toolchain plumbing tests must not inspect the caller's source stack.
        scripts = root / "launcher/scripts"
        scripts.mkdir(parents=True)
        for name in ("cargo-headstart", "rustdoc-headstart", "release_remap_flags.py"):
            target = scripts / name
            target.write_bytes((ROOT / "scripts" / name).read_bytes())
            target.chmod(0o755)
        uname = scripts / "uname"
        uname.write_text("#!/bin/sh\nprintf '%s\\n' Linux\n")
        uname.chmod(0o755)
        return scripts / "cargo-headstart"

    def test_tool_rustdoc_restores_library_path_and_preserves_caller_override(self) -> None:
        with tempfile.TemporaryDirectory(prefix="headstart docs ") as temporary:
            root = Path(temporary)
            launcher = self.isolated_launcher(root)
            host = re.search(r"^host: (.+)$", subprocess.check_output(
                ["rustc", "-vV"], text=True), re.MULTILINE)[1]
            stage = root / "rustc/build" / host
            rustc = stage / "stage1/bin/rustc"
            rustc.parent.mkdir(parents=True)
            rustc.write_text("#!/bin/sh\nexit 0\n")
            rustc.chmod(0o755)
            rustdoc = stage / "stage1-tools-bin/rustdoc-tool-binary"
            rustdoc.parent.mkdir(parents=True)
            rustdoc.write_text(
                f"#!{sys.executable}\nimport json, os, sys\n"
                "print(json.dumps({'library': os.environ.get('DYLD_LIBRARY_PATH'), 'args': sys.argv[1:]}))\n"
            )
            rustdoc.chmod(0o755)
            caller = root / "caller-rustdoc"
            caller.write_text("#!/bin/sh\nprintf '%s\\n' '{\"caller\": true}'\n")
            caller.chmod(0o755)
            cargo = root / "cargo/target/release/cargo"
            cargo.parent.mkdir(parents=True)
            cargo.write_text(
                "#!/usr/bin/env python3\nimport os, subprocess\n"
                "env = os.environ.copy()\nenv.pop('DYLD_LIBRARY_PATH', None)\n"
                "print(subprocess.check_output([env['RUSTDOC'], 'space argument'], env=env, text=True))\n"
            )
            cargo.chmod(0o755)
            env = os.environ.copy()
            for name in ("RUSTC", "RUSTDOC", "DYLD_LIBRARY_PATH"):
                env.pop(name, None)
            env["PATH"] = str(launcher.parent) + os.pathsep + env["PATH"]
            env["RUSTUI_HEADSTART_ROOT"] = str(root)
            env["CARGO_TARGET_DIR"] = str(root / "target")
            result = subprocess.run([str(launcher), "test", "--doc"], env=env,
                                    capture_output=True, text=True, check=True)
            payload = json.loads(result.stdout)
            self.assertEqual(payload["library"], str(stage / "stage1/lib"))
            self.assertEqual(payload["args"], ["space argument"])
            env["RUSTDOC"] = str(caller)
            result = subprocess.run([str(launcher), "test", "--doc"], env=env,
                                    capture_output=True, text=True, check=True)
            self.assertEqual(json.loads(result.stdout), {"caller": True})

    def test_explicit_rustc_is_preserved_and_default_stays_headstart(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            launcher = self.isolated_launcher(base)
            headstart = base / "headstart"
            cargo = headstart / "cargo" / "target" / "release" / "cargo"
            cargo.parent.mkdir(parents=True)
            cargo.write_text(
                "#!/usr/bin/env python3\n"
                "import json, os, sys\n"
                "print(json.dumps({'rustc': os.environ.get('RUSTC'), 'args': sys.argv[1:], 'encoded': os.environ.get('CARGO_ENCODED_RUSTFLAGS'), 'rustflags': os.environ.get('RUSTFLAGS')}))\n",
                encoding="utf-8",
            )
            cargo.chmod(0o755)

            host = re.search(
                r"^host: (.+)$",
                subprocess.check_output(["rustc", "-vV"], text=True),
                re.MULTILINE,
            )
            assert host is not None
            default_rustc = headstart / "rustc" / "build" / host[1] / "stage1" / "bin" / "rustc"
            default_rustc.parent.mkdir(parents=True)
            default_rustc.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            default_rustc.chmod(0o755)

            custom_rustc = base / "custom-rustc"
            custom_rustc.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            custom_rustc.chmod(0o755)

            env = os.environ.copy()
            env["PATH"] = str(launcher.parent) + os.pathsep + env["PATH"]
            env["RUSTUI_HEADSTART_ROOT"] = str(headstart)
            env["CARGO_TARGET_DIR"] = str(base / "target")
            env.pop("CARGO_ENCODED_RUSTFLAGS", None)
            env.pop("RUSTFLAGS", None)

            for requested_rustc, expected_rustc in (
                (str(custom_rustc), str(custom_rustc)),
                (None, str(default_rustc)),
            ):
                if requested_rustc is None:
                    env.pop("RUSTC", None)
                else:
                    env["RUSTC"] = requested_rustc
                result = subprocess.run(
                    [str(launcher), "check", "-p", "rustui"],
                    env=env,
                    text=True,
                    capture_output=True,
                    check=True,
                )
                payload = json.loads(result.stdout)
                self.assertEqual(payload["rustc"], expected_rustc)
                self.assertIn("-Zheadstart", payload["args"])
                self.assertEqual(payload["args"][-3:], ["check", "-p", "rustui"])


            # Opt-in release remapping must retain caller flag precedence and
            # one encoded argument for paths containing spaces.
            env["RUSTUI_REMAP_BUILD_PATHS"] = "1"
            env["CARGO_TARGET_DIR"] = str(base / "repro target with spaces")
            env["CARGO_HOME"] = str(base / "cargo home with spaces")
            mappings = [
                "--remap-path-prefix=" + str(launcher.parent.parent.resolve()) + "=/rustui/src",
                "--remap-path-prefix=" + str(Path(env["CARGO_TARGET_DIR"]).resolve()) + "=/rustui/build",
                "--remap-path-prefix=" + str(Path(env["CARGO_HOME"]).resolve()) + "=/rustui/cargo",
            ]
            for encoded, raw, expected in (
                ("--cfg\x1fencoded_caller", "--cfg ignored_raw", ["--cfg", "encoded_caller"]),
                (None, "-C opt-level=2", ["-C", "opt-level=2"]),
                ("", "--cfg ignored_raw", []),
            ):
                if encoded is None:
                    env.pop("CARGO_ENCODED_RUSTFLAGS", None)
                else:
                    env["CARGO_ENCODED_RUSTFLAGS"] = encoded
                env["RUSTFLAGS"] = raw
                result = subprocess.run([str(launcher), "build", "--release"], env=env,
                                        text=True, capture_output=True, check=True)
                payload = json.loads(result.stdout)
                self.assertEqual(payload["encoded"].split("\x1f"),
                                 expected + mappings + ["-Zmetadata-crate-hash=no"])
                self.assertEqual(payload["rustflags"], raw)
            env["RUSTUI_REMAP_BUILD_PATHS"] = "2"
            result = subprocess.run([str(launcher), "check"], env=env,
                                    text=True, capture_output=True)
            self.assertEqual(result.returncode, 2)
            self.assertIn("must be 0 or 1", result.stderr)


    def test_macos_dispatches_by_resolved_kit_layout(self) -> None:
        with tempfile.TemporaryDirectory(prefix="headstart Kit dispatch ") as temporary:
            root = Path(temporary)
            launcher = self.isolated_launcher(root)
            scripts = launcher.parent
            sdk = scripts.parent
            (sdk / "vendor/gpui-pre-macos-0.3.12/src").mkdir(parents=True)
            for name, label in (("apply_gpui_kit_09_stack.py", "catalog"),
                                ("check_latest_gpui_sources.py", "owned")):
                (scripts / name).write_text(
                    "import os, sys\n"
                    "with open(os.environ['DISPATCH_LOG'], 'a') as log:\n"
                    f"    print({label!r}, *sys.argv[1:], file=log)\n"
                    "print('verifier diagnostic')\n"
                )
            fake_bin = root / "bin"
            fake_bin.mkdir()
            for name, output in (("uname", "Darwin"), ("rustc", "host: aarch64-apple-darwin")):
                tool = fake_bin / name
                tool.write_text(f"#!/bin/sh\nprintf '%s\\n' '{output}'\n")
                tool.chmod(0o755)
            cargo = root / "cargo/target/release/cargo"
            cargo.parent.mkdir(parents=True)
            cargo.write_text(
                '#!/bin/sh\n'
                'case " $* " in\n'
                '  *" metadata "*) printf "%s\\n" "$KIT_METADATA" ;;\n'
                '  *) echo cargo >> "$DISPATCH_LOG"; printf "%s\\n" \'{"reason":"build-finished","success":true}\'; exit 23 ;;\n'
                'esac\n'
            )
            cargo.chmod(0o755)
            log = root / "dispatch.log"
            consumer = root / "consumer"
            consumer.mkdir()
            env = {
                **os.environ,
                "RUSTUI_HEADSTART_ROOT": str(root),
                "RUSTC": str(fake_bin / "rustc"),
                "PATH": str(fake_bin) + os.pathsep + os.environ["PATH"],
                "DISPATCH_LOG": str(log),
            }
            cases = (
                ("0.12.0", ["--locked", "--offline"], ["owned --local-only", "cargo"]),
                ("0.12.0", ["--frozen"], ["owned --local-only", "cargo"]),
                ("0.12.0", ["--locked"], ["owned", "cargo"]),
                ("0.9.1", ["--offline"], ["catalog --check", "cargo"]),
                ("0.10.0", ["--offline"], []),
            )
            env.pop("CARGO_NET_OFFLINE", None)
            for version, flags, expected in cases:
                with self.subTest(version=version, flags=flags):
                    log.write_text("")
                    package_id = f"gpui-component {version}"
                    env["KIT_METADATA"] = json.dumps({
                        "packages": [{
                            "id": package_id,
                            "name": "gpui-component",
                            "version": version,
                            "source": None,
                            "manifest_path": str(sdk / "crates/rustui-gpui-component/Cargo.toml"),
                        }],
                        "resolve": {"nodes": [{"id": package_id}]},
                    })
                    result = subprocess.run(
                        [str(launcher), "build", "--profile", "headstart", "--message-format=json", *flags],
                        cwd=consumer, env=env, capture_output=True, text=True,
                    )
                    self.assertEqual(log.read_text().splitlines(), expected)
                    if expected:
                        self.assertEqual(result.returncode, 23, result.stderr)
                        self.assertEqual(
                            [json.loads(line) for line in result.stdout.splitlines()],
                            [{"reason": "build-finished", "success": True}],
                        )
                        self.assertIn("verifier diagnostic", result.stderr)
                    else:
                        self.assertNotEqual(result.returncode, 0)
                        self.assertIn("Unsupported active Kit layout", result.stderr)
                        self.assertIn(version, result.stderr)


if __name__ == "__main__":
    unittest.main()
