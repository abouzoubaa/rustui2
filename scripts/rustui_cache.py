"""Validated Stage R fixture staging and cache primitives."""
from contextlib import contextmanager
import fcntl
import hashlib
import json
import os
from pathlib import Path
import tempfile

from stage_work_budget_fixture import stage

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / "target/rustui-tools"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def key(data):
    return hashlib.sha256(json.dumps(data, sort_keys=True).encode()).hexdigest()


@contextmanager
def lock(path):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a") as file:
        fcntl.flock(file, fcntl.LOCK_EX)
        yield


def fixture_inputs(root):
    manifests = [root / "Cargo.toml", root / "Cargo.lock"]
    for group in ("apps", "crates"):
        manifests.extend((root / group).glob("*/Cargo.toml"))
    files = manifests + list((root / "perf/allocator-fixtures").glob("*/Cargo.lock"))
    files.extend(root / name for name in (
        "scripts/rustui_cache.py", "scripts/stage_work_budget_fixture.py",
        "scripts/check_work_budgets.py",
    ))
    # Rust files and the Cargo config stay linked to the worktree. Cargo checks
    # their fingerprints on every invocation. Key the copied files and link layout.
    directories = {root}
    for manifest in manifests:
        directories.update(p for p in manifest.parents if p.is_relative_to(root))
    layout = sorted(
        (str(entry.relative_to(root)), entry.is_dir(), os.readlink(entry) if entry.is_symlink() else None)
        for parent in directories for entry in parent.iterdir()
        if entry.name not in ("target", ".git")
        and (not entry.name.startswith(".") or entry.name == ".cargo")
    )
    vendor = sorted(
        (str(entry.relative_to(root)), digest(entry / ".cargo-checksum.json"))
        for entry in (root / "vendor").iterdir()
        if (entry / ".cargo-checksum.json").is_file()
    )
    allocator_layout = {
        entry.parent.name: sorted(path.name for path in (root / "vendor" / entry.parent.name).iterdir())
        for entry in files if entry.is_relative_to(root / "perf/allocator-fixtures")
    }
    return {
        "root": str(root), "layout": layout, "vendor": vendor, "allocator_layout": allocator_layout,
        "files": {str(path.relative_to(root)): digest(path) for path in files},
    }


def fixture_contents(fixture):
    contents = {}
    for directory, subdirs, files in os.walk(fixture):
        for name in [*subdirs, *files]:
            path = Path(directory) / name
            if path == fixture / ".identity.json":
                continue
            contents[str(path.relative_to(fixture))] = (
                ["link", os.readlink(path)] if path.is_symlink()
                else ["directory"] if path.is_dir()
                else ["file", digest(path)]
            )
    return contents


def budget_fixture():
    inputs = fixture_inputs(ROOT)
    cache = CACHE / "fixtures"
    destination = cache / key(inputs)
    with lock(cache / ".lock"):
        if destination.exists():
            receipt = json.loads((destination / ".identity.json").read_text())
            if receipt["key"] != destination.name or receipt["contents"] != fixture_contents(destination):
                raise ValueError(f"cached fixture contents changed: {destination}")
        else:
            with tempfile.TemporaryDirectory(dir=cache) as pending:
                fixture = Path(pending)
                stage(ROOT, fixture)
                if fixture_inputs(ROOT) != inputs:
                    raise ValueError("fixture inputs changed during staging")
                receipt = {"key": destination.name, "contents": fixture_contents(fixture)}
                (fixture / ".identity.json").write_text(json.dumps(receipt, sort_keys=True) + "\n")
                fixture.rename(destination)
    return destination
