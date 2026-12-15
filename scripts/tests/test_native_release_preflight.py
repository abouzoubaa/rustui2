from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import check_native_release as native


class NativeReleasePreflightTests(unittest.TestCase):
    def test_rejects_stale_verifier_even_when_the_script_still_exists(self):
        recipe = (ROOT / "scripts/verify-release.sh").read_text()
        anchor = "python3 scripts/check_native_release.py --verify"
        old = "scripts/apply_gpui_tree_accessibility_series.py"
        self.assertTrue((ROOT / old).is_file())
        with self.assertRaisesRegex(ValueError, "unexpected.*apply_gpui_tree_accessibility_series"):
            native.validate_recipe(recipe.replace(anchor, anchor + f"\n    python3 {old} --verify"), ROOT)

    def test_ci_and_native_run_catalog_rejection(self):
        workflow = (ROOT / ".github/workflows/ci.yml").read_text()
        self.assertIn("run: python3 scripts/check_native_release.py --verify", workflow)
        self.assertIn(("scripts/check_cosmic_bidi_source.py",), native.CHECKS)
        self.assertIn(("scripts/check_vendor_origins.py",), native.CHECKS)
        self.assertIn(("scripts/check_latest_gpui_sources.py",), native.CHECKS)

    def test_same_package_name_requires_the_approved_version_source_and_directory(self):
        name, pin, directory = "gpui-component", "0.12.0", "crates/rustui-gpui-component"
        pkg = dict(name=name, version=pin, source=None, manifest_path=str(ROOT / directory / "Cargo.toml"))
        native.check_identity([pkg], ROOT, name, pin, None, directory)
        for changes in [dict(version="0.7.3"), dict(source="registry+https://github.com/rust-lang/crates.io-index"),
                        dict(manifest_path=str(ROOT / "vendor/gpui-component-0.9.1/Cargo.toml"))]:
            with self.subTest(changes=changes), self.assertRaisesRegex(ValueError, "expected.*resolved"):
                native.check_identity([{**pkg, **changes}], ROOT, name, pin, None, directory)

    def test_unreachable_and_development_packages_cannot_satisfy_product_identity(self):
        graph = {"resolve": {"nodes": [
            {"id": "lab", "deps": [{"pkg": "kit", "dep_kinds": [{"kind": None}]},
                                   {"pkg": "old", "dep_kinds": [{"kind": "dev"}]}]},
            {"id": "kit", "deps": []}, {"id": "old", "deps": []}]},
            "packages": [{"id": name} for name in ["lab", "kit", "old", "unused"]]}
        self.assertEqual({p["id"] for p in native.dependencies(graph, "lab")}, {"lab", "kit"})
        self.assertEqual({p["id"] for p in native.dependencies(graph, "lab", include_dev=True)},
                         {"lab", "kit", "old"})

    def test_import_must_keep_the_verified_vendor_parent_and_tree(self):
        from tempfile import TemporaryDirectory
        from check_latest_gpui_sources import check_import, imports

        row = next(r for r in imports() if r["name"] == "gpui-base")
        with TemporaryDirectory() as cache:
            for key, value, reason in [("parent", row["import"], "second parent"),
                                       ("tree", "0" * 40, "subtree")]:
                with self.subTest(key=key), self.assertRaisesRegex(ValueError, reason):
                    check_import({**row, key: value}, Path(cache))

    def test_local_import_verifies_recorded_git_tree_without_accessing_archive(self):
        from unittest.mock import patch
        from check_latest_gpui_sources import check_import, imports

        row = next(r for r in imports() if r["name"] == "gpui-base")
        with patch("check_latest_gpui_sources.get_archive") as download:
            check_import(row, None)
            with self.assertRaisesRegex(ValueError, "subtree"):
                check_import({**row, "tree": "0" * 40}, None)
            download.assert_not_called()

    def test_full_import_still_authenticates_and_compares_the_registry_archive(self):
        from tempfile import TemporaryDirectory
        from unittest.mock import patch
        from check_latest_gpui_sources import check_import, imports

        row = next(r for r in imports() if r["name"] == "gpui-base")
        with TemporaryDirectory() as directory:
            cache = Path(directory)
            archive = cache / "gpui-base.crate"
            with patch("check_latest_gpui_sources.get_archive", return_value=archive) as download:
                with patch("check_latest_gpui_sources.archive_entries", return_value={}) as entries:
                    with self.assertRaisesRegex(ValueError, "published crate and import differ"):
                        check_import(row, cache)
                entries.assert_called_once_with(archive, "gpui-base-0.12.0/")
            download.assert_called_once_with(
                {"name": "gpui-base", "version": "0.12.0", "crates_io_sha256": row["archive_sha256"]},
                cache,
            )
