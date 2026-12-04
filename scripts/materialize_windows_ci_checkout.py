#!/usr/bin/env python3
"""Check out a Windows CI tree without unpacking nonportable historical images."""
import argparse
from pathlib import Path
import subprocess


def git(root, *arguments, data=None):
    return subprocess.run(
        ["git", "-C", root, *arguments], input=data, stdout=subprocess.PIPE, check=True,
    ).stdout


def materialize(root, commit):
    actual = git(root, "rev-parse", "HEAD").strip().decode("ascii")
    if actual != commit or git(root, "ls-files", "-z"):
        raise ValueError("the Windows CI checkout must start at the expected commit with an empty index")
    included = []
    omitted = []
    for entry in git(root, "ls-tree", "-rz", commit).split(b"\0"):
        if not entry:
            continue
        _, path = entry.split(b"\t", 1)
        if path.startswith(b"hig/") and path.endswith(b".png") and b":" in path:
            omitted.append(path)
        else:
            included.append(entry + b"\0")
    # Limit the workaround to the HIG assets. Git still validates the path of
    # every indexed file before checkout, including its native NTFS protections.
    git(root, "update-index", "-z", "--index-info", data=b"".join(included))
    git(root, "checkout-index", "--all")
    expected = set(omitted)
    actual = {entry for entry in git(root, "diff", "--cached", "--name-only", "-z").split(b"\0") if entry}
    if actual != expected:
        raise ValueError("the staged checkout differs from HEAD outside the historical HIG images")
    print(f"Materialized {len(included)} paths from {commit}. Omitted {len(omitted)} nonportable HIG images.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("commit")
    args = parser.parse_args()
    materialize(args.root, args.commit)
