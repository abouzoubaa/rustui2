#!/usr/bin/env python3
"""Verify the approved initial-span postimage in owned cosmic-text source."""

import argparse
import hashlib
import json
from pathlib import Path
import tomllib


ROOT = Path(__file__).resolve().parents[1]
PACKAGE = Path("crates/cosmic-text")
HISTORICAL_PACKAGE = Path("vendor/cosmic-text-0.19.0")
PATCH = Path("patches/approved/cosmic-text-initial-bidi-span-v1.patch")
PATCH_SHA256 = "25e91c7a89f5963c4e93b8203bdf4a20025248e6d40f2858f9695599eb7e07ce"
POSTIMAGE_SHA256 = "6d183b0243467f7033d32ae61d7bba44c34da9fa4b3cecf514962e5207dc681b"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(root: Path) -> str:
    package = root / PACKAGE
    metadata = tomllib.loads((package / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    if (metadata["name"], metadata["version"]) != ("cosmic-text", "0.19.0"):
        raise ValueError("expected owned cosmic-text 0.19.0")

    manifest = json.loads((root / PATCH.with_suffix(".json")).read_bytes())
    if manifest["patch_sha256"] != PATCH_SHA256 or sha256(root / PATCH) != PATCH_SHA256:
        raise ValueError("approved patch SHA-256 mismatch")
    catalog = manifest["cargo_catalog"]
    catalog_name = ".cargo-checksum.json"
    if (catalog["path"] != (HISTORICAL_PACKAGE / catalog_name).as_posix()
            or sha256(package / catalog_name) != catalog["sha256"]):
        raise ValueError("pristine upstream checksum metadata changed")

    relative_source = Path("src/shape.rs")
    expected = manifest["files"][(HISTORICAL_PACKAGE / relative_source).as_posix()]["post_sha256"]
    if expected != POSTIMAGE_SHA256:
        raise ValueError("approved postimage SHA-256 mismatch")
    actual = sha256(package / relative_source)
    if actual != expected:
        raise ValueError(f"owned source SHA-256 mismatch: expected {expected}, found {actual}")
    return actual


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args()
    try:
        print(f"verified owned cosmic-text source: {verify(args.root)}")
    except (OSError, ValueError, KeyError) as error:
        raise SystemExit(f"error: {error}") from error


if __name__ == "__main__":
    main()
