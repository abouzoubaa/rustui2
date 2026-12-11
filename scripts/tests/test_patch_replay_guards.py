from __future__ import annotations

import difflib
import hashlib
import io
import json
from pathlib import Path
import sys
import tarfile
import tempfile
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))

import apply_f0_fast_candidate_patch as fast
import apply_gpui_kit_09_stack as kit
import refresh_owned_fast_sources as refresh
from scripts.tests import release_source_fixture


OWNED = "crates/rustui-gpui-fast/src/lib.rs"
VENDOR = "vendor/gpui-base-0.9.1/src/lib.rs"
MIRROR = "crates/rustui-gpui-base/src/lib.rs"
BEFORE = b"pub const VERSION: u32 = 1;\n"
AFTER = b"pub const VERSION: u32 = 2;\n"


def write(root, relative, data):
    path = root / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
    return path


def digest(data):
    return hashlib.sha256(data).hexdigest()


def patch_entry(root, relative, patch_name="sample.patch"):
    diff = "".join(difflib.unified_diff(
        BEFORE.decode().splitlines(keepends=True),
        AFTER.decode().splitlines(keepends=True),
        fromfile=f"a/{relative}",
        tofile=f"b/{relative}",
    ))
    contents = (f"diff --git a/{relative} b/{relative}\n" + diff).encode()
    patch_file = write(root, patch_name, contents)
    entry = {
        "patch": patch_name,
        "patch_sha256": digest(contents),
        "files": {
            relative: {"pre_sha256": digest(BEFORE), "post_sha256": digest(AFTER)},
        },
    }
    manifest = patch_file.with_suffix(".json")
    manifest.write_text(json.dumps(entry))
    return entry, manifest


def shipping_tree(parent):
    shipping = parent / "shipping"
    write(shipping, ".git", b"gitdir: ../linked-worktree\n")
    target = write(shipping, OWNED, BEFORE)
    return shipping, target


class PatchReplayGuardTests(unittest.TestCase):
    def test_fast_applier_refuses_owned_root_and_round_trips_fixture(self):
        with tempfile.TemporaryDirectory() as temporary:
            scratch = Path(temporary)
            shipping, production = shipping_tree(scratch)
            _, manifest = patch_entry(scratch, OWNED)
            fixture = scratch / "fixture"
            staged = write(fixture, OWNED, BEFORE)

            with self.assertRaisesRegex(ValueError, "explicit isolated"):
                fast.run(manifest, "--apply")
            with self.assertRaisesRegex(ValueError, "refuses a repository checkout"):
                fast.run(manifest, "--apply", shipping)
            if sys.platform != "win32":
                aliased = scratch / "aliased-fixture"
                aliased.mkdir()
                (aliased / "crates").symlink_to(shipping / "crates", target_is_directory=True)
                with self.assertRaisesRegex(ValueError, "non-regular target"):
                    fast.run(manifest, "--apply", aliased)
            fast.run(manifest, "--apply", fixture)
            self.assertEqual(staged.read_bytes(), AFTER)
            fast.run(manifest, "--reverse", fixture)
            self.assertEqual(staged.read_bytes(), BEFORE)
            self.assertEqual(production.read_bytes(), BEFORE)

    def test_kit_replay_refuses_owned_source_and_refreshes_explicit_fixture(self):
        with tempfile.TemporaryDirectory() as temporary:
            scratch = Path(temporary)
            shipping, production = shipping_tree(scratch)
            protected_mirror = write(shipping, MIRROR, BEFORE)
            entry, _ = patch_entry(shipping / "patches/approved/kit09", VENDOR)
            stack = {"files": entry["files"], "patches": [entry]}
            stack_path = write(shipping, "patches/approved/kit09/kit09-stack.json", json.dumps(stack).encode())
            catalog = json.dumps({
                "files": {VENDOR: digest(AFTER)},
                "cargo_anchors": {},
                "crate_prefixes": ["vendor/gpui-base-0.9.1"],
            }).encode()
            write(shipping, kit.APPROVED_CATALOG, catalog)

            fixture = scratch / "fixture"
            vendor = write(fixture, VENDOR, BEFORE)
            mirror = write(fixture, MIRROR, BEFORE)
            cargo = write(fixture, "crates/rustui-gpui-base/Cargo.toml", b"[package]\nname = 'fixture'\n")
            before_manifest = cargo.read_bytes()
            with mock.patch.multiple(
                kit, ROOT=shipping, STACK=stack_path, APPROVED_CATALOG_SHA256=digest(catalog)
            ):
                with self.assertRaisesRegex(ValueError, "explicit isolated"):
                    kit.operate("--apply")
                with self.assertRaisesRegex(ValueError, "refuses a repository checkout"):
                    kit.operate("--apply", fixture_root=shipping)
                with self.assertRaisesRegex(ValueError, "refuses a repository checkout"):
                    kit.refresh_mirrors(stack, shipping)

                kit.operate("--apply", fixture_root=fixture)
                self.assertEqual(vendor.read_bytes(), AFTER)
                self.assertEqual(mirror.read_bytes(), AFTER)
                kit.operate("--reverse", fixture_root=fixture)
                self.assertEqual(vendor.read_bytes(), BEFORE)
                self.assertEqual(mirror.read_bytes(), BEFORE)
                self.assertEqual(cargo.read_bytes(), before_manifest)
            self.assertEqual(production.read_bytes(), BEFORE)
            self.assertEqual(protected_mirror.read_bytes(), BEFORE)

    def test_reverse_refuses_owned_checkout_and_restores_isolated_fixture(self):
        with tempfile.TemporaryDirectory() as temporary:
            scratch = Path(temporary)
            shipping, production = shipping_tree(scratch)
            isolated = scratch / "fixture"
            copy = {
                "owned": "crates/rustui-gpui-fast",
                "vendor": "vendor/gpui-fast-0.1.14",
                "files": {"Cargo.toml": digest(BEFORE), "src/lib.rs": digest(BEFORE)},
            }
            write(isolated, f"{copy['vendor']}/Cargo.toml", BEFORE)
            vendor = write(isolated, f"{copy['vendor']}/src/lib.rs", BEFORE)
            source_map = write(scratch, "sources.json", json.dumps({"copies": [copy]}).encode())
            with mock.patch.object(refresh, "SOURCES", source_map), mock.patch.object(
                refresh, "manifest_wiring", return_value=[]
            ):
                with self.assertRaisesRegex(ValueError, "explicit isolated"):
                    refresh.operate("--reverse")
                with self.assertRaisesRegex(ValueError, "refuses a repository checkout"):
                    refresh.operate("--reverse", shipping)
                stack = scratch / "no-additional-stack.json"
                refresh.operate("--apply", isolated, stack)
                self.assertEqual((isolated / OWNED).read_bytes(), BEFORE)
                refresh.operate("--reverse", isolated, stack)
            self.assertFalse((isolated / copy["owned"]).exists())
            self.assertEqual(vendor.read_bytes(), BEFORE)
            self.assertEqual(production.read_bytes(), BEFORE)

    def test_release_archive_refuses_owned_source_and_materializes_isolated_fixture(self):
        with tempfile.TemporaryDirectory() as temporary:
            scratch = Path(temporary)
            shipping, production = shipping_tree(scratch)
            occupied = scratch / "occupied"
            marker = write(occupied, OWNED, BEFORE)
            archive_bytes = io.BytesIO()
            with tarfile.open(fileobj=archive_bytes, mode="w") as archive:
                member = tarfile.TarInfo(OWNED)
                member.size = len(AFTER)
                archive.addfile(member, io.BytesIO(AFTER))
            archive_bytes.seek(0)

            with mock.patch.object(release_source_fixture, "release_commit",
                                   return_value=release_source_fixture.RELEASE), mock.patch.object(
                release_source_fixture.subprocess, "Popen"
            ) as spawn:
                with self.assertRaisesRegex(ValueError, "refuses a repository checkout"):
                    release_source_fixture.materialize(production.parent, {OWNED})
                with self.assertRaisesRegex(ValueError, "requires an empty fixture"):
                    release_source_fixture.materialize(occupied, {OWNED})
                spawn.assert_not_called()

                fixture = scratch / "fixture"
                fixture.mkdir()
                process = spawn.return_value.__enter__.return_value
                process.stdout = archive_bytes
                process.wait.return_value = 0
                release_source_fixture.materialize(fixture, {OWNED})
                self.assertEqual((fixture / OWNED).read_bytes(), AFTER)
                spawn.assert_called_once()
            self.assertEqual(production.read_bytes(), BEFORE)
            self.assertEqual(marker.read_bytes(), BEFORE)


if __name__ == "__main__":
    unittest.main()
