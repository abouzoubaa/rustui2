"""Check owned Cosmic source identity without modifying the checkout."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/check_cosmic_bidi_source.py"
FILES = (
    "crates/cosmic-text/Cargo.toml",
    "crates/cosmic-text/.cargo-checksum.json",
    "crates/cosmic-text/src/shape.rs",
    "patches/approved/cosmic-text-initial-bidi-span-v1.patch",
    "patches/approved/cosmic-text-initial-bidi-span-v1.json",
)


class CosmicBidiPatchTests(unittest.TestCase):
    def test_postimage_verification_is_repeatable_and_read_only(self):
        with tempfile.TemporaryDirectory(prefix="rustui-cosmic-bidi-") as directory:
            root = Path(directory)
            for relative in FILES:
                target = root / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(ROOT / relative, target)

            def run(*args):
                return subprocess.run(
                    [sys.executable, str(SCRIPT), "--root", str(root), *args],
                    capture_output=True, text=True, check=False,
                )

            originals = {relative: (root / relative).read_bytes() for relative in FILES}
            for _ in range(2):
                result = run()
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            for action in ("--apply", "--reverse"):
                self.assertEqual(run(action).returncode, 2)
            self.assertEqual(
                {relative: (root / relative).read_bytes() for relative in FILES}, originals
            )
            self.assertEqual(
                {path.relative_to(root).as_posix() for path in root.rglob("*") if path.is_file()},
                set(FILES),
            )
            manifest = root / FILES[4]
            manifest.write_bytes(originals[FILES[4]].replace(
                b"6d183b0243467f7033d32ae61d7bba44c34da9fa4b3cecf514962e5207dc681b", b"0" * 64
            ))
            result = run()
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn("approved postimage SHA-256 mismatch", result.stderr)
            manifest.write_bytes(originals[FILES[4]])

            for relative, error in (
                (FILES[1], "pristine upstream checksum metadata changed"),
                (FILES[2], "owned source SHA-256 mismatch"),
                (FILES[3], "approved patch SHA-256 mismatch"),
            ):
                with self.subTest(relative=relative):
                    path = root / relative
                    altered = originals[relative] + b"\n"
                    path.write_bytes(altered)
                    result = run()
                    self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                    self.assertIn(error, result.stderr)
                    self.assertEqual(path.read_bytes(), altered)
                    path.write_bytes(originals[relative])


if __name__ == "__main__":
    unittest.main()
