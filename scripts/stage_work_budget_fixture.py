#!/usr/bin/env python3
"""Stage the instrumented Lab workspace and the checksum-verified allocator sources."""
import argparse
from pathlib import Path
import shutil

from check_work_budgets import prepare_allocator_sources

ROOT = Path(__file__).resolve().parents[1]


def stage(root, destination):
    # Real package directories keep relative Cargo path dependencies in the fixture.
    packages = {path.parent.relative_to(root)
                for group in ("apps", "crates")
                for path in (root / group).glob("*/Cargo.toml")}
    copies = {path / "Cargo.toml" for path in packages} | {Path("Cargo.toml"), Path("Cargo.lock")}
    directories = {parent for path in copies for parent in path.parents}
    for directory in sorted(directories, key=lambda p: len(p.parts)):
        dest = destination / directory
        dest.mkdir(exist_ok=True)
        for entry in (root / directory).iterdir():
            name = entry.relative_to(root)
            if name in directories or name.parts[0] in {"target", ".git"}:
                continue
            if name in copies:
                shutil.copy2(entry, dest / entry.name)
            elif not name.parts[0].startswith(".") or name.parts[0] == ".cargo":
                (dest / entry.name).symlink_to(entry, target_is_directory=entry.is_dir())
    prepare_allocator_sources(destination / "budget-vendor", destination / "vendor")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    dest = parser.parse_args().destination.resolve()
    if not dest.is_dir() or any(dest.iterdir()):
        parser.error("destination must be a new empty directory")
    stage(ROOT, dest)
