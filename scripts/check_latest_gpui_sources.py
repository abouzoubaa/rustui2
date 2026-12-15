#!/usr/bin/env python3
"""Authenticate the pristine package parents of the ordinary GPUI source imports."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tomllib

from check_vendor_origins import get_archive
from verify_owned_gpui_sources import OWNED_VENDOR_COPIES, compare_trees

ROOT = Path(__file__).resolve().parents[1]
PINS = ROOT / "scripts/data/latest-owned-imports.json"
VERSIONS = {**{f"gpui-fast{suffix}": "0.1.20" for suffix in
               ("", "-platform", "-macos", "-apple", "-macros")},
            **{name: "0.12.0" for name in ("gpui-base", "gpui-component", "gpui-kit-assets")}}
RETIRED_MIRRORS = {
    f"crates/rustui-gpui{suffix}" for suffix in ("", "-linux", "-web", "-wgpu", "-windows")
}
BASELINE = "b9a7a5040188eb7ff44677c3e7476fdb8022e594"


def git(*args):
    return subprocess.check_output(["git", "-C", ROOT, *args])


def imports():
    rows = json.loads(PINS.read_bytes())
    if len(rows) != len(VERSIONS) or {r["name"]: r["version"] for r in rows} != VERSIONS:
        raise ValueError("wrong or duplicate GPUI import")
    return rows


def archive_entries(path, prefix):
    entries = {}
    with tarfile.open(path) as archive:
        for item in archive:
            if item.isdir():
                continue
            relative = item.name.removeprefix(prefix)
            if (not item.name.startswith(prefix) or not relative or Path(relative).is_absolute()
                    or ".." in Path(relative).parts or relative in entries):
                raise ValueError(f"invalid package path: {item.name}")
            if item.issym():
                mode, data = "120000", item.linkname.encode()
            elif item.isfile():
                mode = "100755" if item.mode & 0o111 else "100644"
                data = archive.extractfile(item).read()
            else:
                raise ValueError(f"unsupported archive member: {item.name}")
            blob = hashlib.sha1(f"blob {len(data)}\0".encode() + data).hexdigest()
            entries[relative] = (mode, blob)
    return entries


def check_import(row, cache: Path | None):
    name, version, path = row["name"], row["version"], row["path"]
    commit, parent, tree = row["import"], row["parent"], row["tree"]
    if path != f"crates/rustui-{name}":
        raise ValueError(f"{name}: incorrect RustUI source path")
    package = tomllib.loads((ROOT / path / "Cargo.toml").read_text())["package"]
    if (package["name"], package["version"]) != (name, version):
        raise ValueError(f"{name}: current manifest differs from release pin")
    parents = git("show", "-s", "--format=%P", commit).decode().split()
    if len(parents) != 2 or parents[1] != parent:
        raise ValueError(f"{name}: import must have its vendor package as second parent")
    git("merge-base", "--is-ancestor", commit, "HEAD")
    if git("rev-parse", f"{commit}:{path}", f"{parent}^{{tree}}").decode().split() != [tree, tree]:
        raise ValueError(f"{name}: imported subtree differs from recorded parent tree")
    git("diff", "--exit-code", "--quiet", parents[0], commit, "--", ".", f":(exclude){path}")
    digest = row["archive_sha256"]
    if git("show", "-s", "--format=%B", parent).decode().rstrip() != f"{name} {version}\ncrates.io sha256 {digest}":
        raise ValueError(f"{name}: vendor parent identity or archive digest differs")
    if cache is not None:
        archive = get_archive(dict(name=name, version=version, crates_io_sha256=digest), cache)
    actual = {}
    for entry in git("ls-tree", "-rz", parent).split(b"\0"):
        if entry:
            descriptor, file = entry.split(b"\t", 1)
            mode, kind, blob = descriptor.decode().split()
            if kind != "blob":
                raise ValueError(f"{name}: expected a blob at {file!r}")
            actual[file.decode()] = (mode, blob)
    if cache is not None:
        if len(actual) != row["files"] or actual != archive_entries(archive, f"{name}-{version}/"):
            raise ValueError(f"{name}: published crate and import differ in file content or modes")
        print(f"{name} {version}: verified ancestry, archive and {len(actual)} imported files", flush=True)
    else:
        if len(actual) != row["files"]:
            raise ValueError(f"{name}: recorded import file count differs from the local Git tree")
        print(f"{name} {version}: verified local ancestry and pinned tree for {len(actual)} imported files",
              file=sys.stderr, flush=True)


def archive_path(path):
    archived = f"archive/pre-fast/{path}"
    if (ROOT / path).exists():
        raise ValueError(f"{path}: retired GPUI mirror still exists in crates/")
    original = git("rev-parse", f"{BASELINE}:{path}")
    indexed = git("write-tree", f"--prefix={archived}/")
    if original != indexed:
        raise ValueError(f"{archived}: file names, bytes or modes differ from v0.6.0")
    git("diff", "--quiet", "--", archived)
    if git("ls-files", "--others", "--", archived):
        raise ValueError(f"{archived}: unexpected untracked files")
    return archived


def main(local_only=False):
    rows = imports()
    cache = None
    if not local_only:
        # The origin audit shares this cache. get_archive checks the release pin
        # before opening an archive.
        cache = ROOT / "target/headstart/registry-proof-cache"
        cache.mkdir(parents=True, exist_ok=True)
    for row in rows:
        check_import(row, cache)
    migrated = {r["path"] for r in rows}
    for path, vendor in OWNED_VENDOR_COPIES.items():
        if path in migrated:
            continue
        mirror = archive_path(path) if path in RETIRED_MIRRORS else path
        mismatches, count = compare_trees(ROOT / mirror, ROOT / vendor)
        if mismatches:
            raise ValueError(f"{mirror}: unchanged mirror differs from {vendor}: {mismatches}")
        print(f"{mirror}: {count} files match {vendor}")
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--local-only", action="store_true",
                        help="verify pinned Git imports and mirrors from this checkout without registry archives")
    options = parser.parse_args()
    if options.local_only:
        # Partial clones must fail on missing Git history instead of fetching it.
        os.environ["GIT_NO_LAZY_FETCH"] = "1"
        os.environ["GIT_ALLOW_PROTOCOL"] = ""
        print("Owned GPUI verification: local-only (pinned Git imports and mirrors)", file=sys.stderr)
        try:
            raise SystemExit(main(local_only=True))
        except (OSError, ValueError, subprocess.CalledProcessError) as error:
            sys.exit(f"Local-only GPUI verification failed: {error}. "
                     "The complete pinned import history and source mirrors must be available locally.")
    print("Owned GPUI verification: full registry archive mode", file=sys.stderr)
    raise SystemExit(main())
