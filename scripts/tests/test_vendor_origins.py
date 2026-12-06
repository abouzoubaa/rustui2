import io
import json
from pathlib import Path
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import check_vendor_origins as audit


class VendorOriginTests(unittest.TestCase):
    def test_file_inventory_includes_hidden_ignored_and_empty_files_and_rejects_links(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / ".hidden").mkdir()
            (root / ".hidden" / "empty").touch()
            (root / ".gitignore").write_bytes(b"*.rs")
            (root / "ignored.rs").write_bytes(b"payload")
            expected = {".gitignore": audit.digest(b"*.rs"), ".hidden/empty": audit.digest(b""),
                        "ignored.rs": audit.digest(b"payload")}
            self.assertEqual(audit.file_tree(root), expected)
            (root / "dangling").symlink_to("absent")
            with self.assertRaisesRegex(ValueError, "unexpected symlink"):
                audit.file_tree(root)

    def test_cache_hit_reauthenticates_archive_bytes(self):
        with tempfile.TemporaryDirectory() as temp:
            cache = Path(temp)
            pin = dict(name="proof", version="1.0.0", crates_io_sha256=audit.digest(b"good"))
            archive = cache / "proof-1.0.0.crate"
            with patch.dict("os.environ", CARGO_HOME=str(cache / "empty")):
                archive.write_bytes(b"good")
                self.assertEqual(audit.get_archive(pin, cache), archive)
                archive.write_bytes(b"changed")
                with self.assertRaisesRegex(ValueError, "differs from registry checksum"):
                    audit.get_archive(pin, cache)

    def test_matching_local_catalog_cannot_authorize_a_missing_source_file(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            folder = root / "vendor/proof-1.0.0"
            folder.mkdir(parents=True)
            files = {"Cargo.toml": b'[package]\nname="proof"\nversion="1.0.0"\n',
                     "src/lib.rs": b"pub fn run() {}"}
            archive = root / "proof-1.0.0.crate"
            with tarfile.open(archive, "w:gz") as tar:
                for name, data in files.items():
                    member = tarfile.TarInfo(f"proof-1.0.0/{name}")
                    member.size = len(data)
                    tar.addfile(member, io.BytesIO(data))
                    path = folder / name
                    path.parent.mkdir(exist_ok=True)
                    path.write_bytes(data)
            catalog = {"files": {name: audit.digest(data) for name, data in files.items()},
                       "package": audit.digest(archive.read_bytes())}
            manifest = folder / ".cargo-checksum.json"
            manifest.write_text(json.dumps(catalog))
            pin = dict(name="proof", version="1.0.0", vendored_path="vendor/proof-1.0.0",
                       crates_io_sha256=catalog["package"], vendored_catalog_sha256=audit.digest(manifest.read_bytes()))
            with patch.object(audit, "ROOT", root):
                self.assertEqual(audit.check_package(pin, [], root), [])
                (folder / "src/lib.rs").unlink()
                del catalog["files"]["src/lib.rs"]
                manifest.write_text(json.dumps(catalog))
                errors = audit.check_package(pin, [], root)
                self.assertIn("vendored catalog hash mismatch", errors)
                self.assertTrue(any(e.startswith("file src/lib.rs:") for e in errors))
                self.assertTrue(any(e.startswith("catalog entry src/lib.rs") for e in errors))
                with self.assertRaisesRegex(ValueError, "invalid Cargo VCS metadata omission"):
                    audit.check_package(dict(pin, cargo_vcs_omissions="src/lib.rs"), [], root)
