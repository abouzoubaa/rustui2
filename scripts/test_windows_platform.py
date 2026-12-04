#!/usr/bin/env python3
"""Exercise Fast's Windows unit tests with their missing test-only dependency."""
import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib

from materialize_windows_ci_checkout import git, materialize


def prepare(root, version):
    source = root / f"vendor/gpui-fast-windows-{version}"
    package = Path("test-only-gpui-fast-windows")
    shutil.copytree(source, root / package)
    upstream_manifest = root / package / "Cargo.toml"
    text = upstream_manifest.read_text()
    if "serde_json" in tomllib.loads(text).get("dev-dependencies", {}):
        raise ValueError("Fast declares serde_json already; run its tests without the packaging workaround")

    lockfile = root / "Cargo.lock"
    lock = lockfile.read_text()
    locked = tomllib.loads(lock)["package"]
    serde_json, = [item["version"] for item in locked if item["name"] == "serde_json"]
    # Cargo ignores dev-dependencies on a non-member. This dependency is
    # normal only in the temporary Windows test copy, never in the vendor tree.
    upstream_manifest.write_text(
        text + f'\n[target.\'cfg(target_os = "windows")\'.dependencies.serde_json]\nversion = "={serde_json}"\n'
    )

    root_manifest = root / "Cargo.toml"
    text = root_manifest.read_text()
    if text.count("[patch.crates-io]\n") != 1:
        raise ValueError("unexpected workspace manifest structure")
    text = text.replace("[patch.crates-io]\n", f'[patch.crates-io]\ngpui-fast-windows = {{ path = "{package}" }}\n', 1)
    root_manifest.write_text(text)

    # Replace the registry entry with the identical test source and add its
    # serde edge. Cargo --locked validates every other dependency as recorded.
    pattern = r'(\[\[package\]\]\nname = "gpui-fast-windows"\nversion = "' + re.escape(version) + (
        r'"\n)source = "[^"\n]+"\nchecksum = "[a-f0-9]+"\n(dependencies = \[\n)([^\]]+)(\])'
    )

    def test_entry(match):
        dependencies = sorted(match[3].splitlines() + [' "serde_json",'])
        return match[1] + match[2] + "\n".join(dependencies) + "\n" + match[4]

    changed, count = re.subn(pattern, test_entry, lock)
    if count != 1:
        raise ValueError(f"expected exactly one gpui-fast-windows {version} lock entry")
    lockfile.write_text(changed)


def run(repo, revision, version, temporary):
    with tempfile.TemporaryDirectory(prefix="rustui-windows-controls-", dir=temporary) as directory:
        worktree = Path(directory) / "source"
        git(repo, "worktree", "add", "--no-checkout", "--detach", worktree, revision)
        try:
            materialize(worktree, revision)
            git(worktree, "lfs", "checkout")
            prepare(worktree, version)
            env = dict(os.environ, CARGO_TARGET_DIR=str(Path(temporary) / f"fast-windows-{version}"))
            subprocess.run(
                ["cargo", "test", "-p", "gpui-fast-windows", "--lib", "--locked", "--offline"],
                cwd=worktree, env=env, check=True,
            )
        finally:
            git(repo, "worktree", "remove", "--force", worktree)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("revision")
    parser.add_argument("version", choices=("0.1.14", "0.1.20"))
    args = parser.parse_args()
    run(Path.cwd(), args.revision, args.version, Path(os.environ["RUNNER_TEMP"]))
