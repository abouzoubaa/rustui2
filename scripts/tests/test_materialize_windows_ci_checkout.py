from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from materialize_windows_ci_checkout import git, materialize


@unittest.skipIf(sys.platform == "win32", "the fixture contains a Unix-only filename")
class WindowsCheckoutTests(unittest.TestCase):
    def test_keeps_all_inputs_except_the_nonportable_hig_image(self):
        with tempfile.TemporaryDirectory() as tmp:
            origin = Path(tmp) / "origin"
            origin.mkdir()
            git(origin, "init", "-q")
            source = origin / "hig"
            source.mkdir()
            (source / "keep.png").write_bytes(b"compatible image")
            (source / "legacy:sample.png").write_bytes(b"nonportable image")
            (origin / "Cargo.lock").write_bytes(b"lock")
            git(origin, "add", "--", "hig", "Cargo.lock")
            git(origin, "-c", "user.name=fixture", "-c", "user.email=fixture@example.invalid",
                "-c", "commit.gpgsign=false", "commit", "-qm", "fixture")
            checkout = Path(tmp) / "checkout"
            subprocess.run(["git", "clone", "-q", "--no-checkout", origin, checkout], check=True)
            commit = git(checkout, "rev-parse", "HEAD").strip().decode("ascii")
            materialize(checkout, commit)
            self.assertEqual((checkout / "hig/keep.png").read_bytes(), b"compatible image")
            self.assertEqual((checkout / "Cargo.lock").read_bytes(), b"lock")
            self.assertFalse((checkout / "hig/legacy:sample.png").exists())
            self.assertEqual(git(checkout, "diff", "--cached", "--name-only").strip(),
                             b"hig/legacy:sample.png")
            with self.assertRaisesRegex(ValueError, "empty index"):
                materialize(checkout, commit)
