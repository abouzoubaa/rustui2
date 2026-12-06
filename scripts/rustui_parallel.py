"""Validate a coordinator's file assignments and run qualified CPU-only screens."""
import argparse
from contextlib import ExitStack, contextmanager
import fcntl
import json
import os
from pathlib import Path
import subprocess
import sys
import unicodedata

from rustui_native import NATIVE_LOCK, SHARED_TARGET

PACKAGES = ("rustui-core", "rustui-macros")
POOL = SHARED_TARGET / "parallel-screens"


def overlaps(left, right):
    return left == right or left in right.parents or right in left.parents


def git(checkout, *args):
    return subprocess.check_output(["git", "-C", checkout, *args], text=True).strip()


def worktree(path, repository):
    checkout = Path(path)
    if not checkout.is_absolute():
        raise ValueError("expected an absolute checkout path")
    checkout = checkout.resolve(strict=True)
    top = Path(git(checkout, "rev-parse", "--show-toplevel")).resolve()
    if not checkout.samefile(top):
        raise ValueError("expected a worktree root")
    common = git(checkout, "rev-parse", "--path-format=absolute", "--git-common-dir")
    if not Path(common).samefile(repository):
        raise ValueError("checkout belongs to another repository")
    return top


def identity(checkout):
    info = checkout.stat()
    return f"{info.st_dev}-{info.st_ino}"


def validate(rows, root=Path(__file__).resolve().parents[1]):
    repository = git(root, "rev-parse", "--path-format=absolute", "--git-common-dir")
    owners = {}
    resources = {}
    roots = {}
    deps = {}
    for row in rows:
        name = row["name"]
        if not name or name in deps:
            raise ValueError(f"duplicate or empty agent name: {name}")
        deps[name] = set(row["after"])
        checkout = worktree(row["checkout"], repository)
        if row["writes"] and not git(checkout, "branch", "--show-current"):
            raise ValueError("writer requires a branch")
        roots[name] = checkout
        key = identity(checkout)
        if row["writes"] or row.get("package"):
            if key in resources:
                raise ValueError(f"checkout collision: {checkout}")
            resources[key] = name
        if row.get("package") and row["package"] not in PACKAGES:
            raise ValueError("unqualified package")
        for entry in row["writes"]:
            path = (checkout / entry).resolve().relative_to(checkout)
            if Path(entry).is_absolute() or ".." in Path(entry).parts or path == Path("."):
                raise ValueError(f"invalid ownership path: {entry}")
            path = Path(unicodedata.normalize("NFD", str(path)).casefold())
            for old, owner in owners.items():
                if overlaps(path, old):
                    raise ValueError(f"overlapping ownership: {name}:{path}, {owner}:{old}")
            owners[path] = name
    for owner in resources.values():
        for name, checkout in roots.items():
            if name != owner and overlaps(roots[owner], checkout):
                raise ValueError(f"checkout collision: {roots[owner]}, {checkout}")
    pending = dict(deps)
    finished = set()
    while pending:
        ready = [name for name, after in pending.items() if after <= finished]
        if not ready:
            raise ValueError(f"unknown or cyclic dependencies: {pending}")
        for name in ready:
            del pending[name]
        finished.update(ready)


def acquire(stack, path, mode):
    handle = stack.enter_context(path.open("a+b"))
    try:
        fcntl.flock(handle, mode | fcntl.LOCK_NB)
    except BlockingIOError as exc:
        raise ValueError(f"busy: {path}") from exc
    return handle.fileno()


@contextmanager
def build_locks(native, pool, key, package):
    with ExitStack() as stack:
        # All native tools, including older checkouts, take this inode exclusively.
        fds = [acquire(stack, native, fcntl.LOCK_SH),
               acquire(stack, pool / (package + ".lock"), fcntl.LOCK_EX),
               acquire(stack, pool / (key + ".lock"), fcntl.LOCK_EX)]
        yield fds


def screen(checkout, package):
    if package not in PACKAGES or sys.platform != "darwin":
        raise ValueError("unqualified build")
    requirements = {"hw.model": "MacBookPro18,2", "machdep.cpu.brand_string": "Apple M1 Max",
                    "hw.ncpu": "10", "hw.memsize": "68719476736"}
    for key, expected in requirements.items():
        if subprocess.check_output(["sysctl", "-n", key], text=True).strip() != expected:
            raise ValueError(f"unqualified host: {key}")
    checkout = checkout.resolve(strict=True)
    key = identity(checkout)
    target = POOL / "targets" / key
    POOL.mkdir(parents=True, exist_ok=True)
    if target.resolve() != target:
        raise ValueError("aliased target")
    with build_locks(NATIVE_LOCK, POOL, key, package) as fds:
        env = {key: os.environ[key] for key in ("HOME", "USER", "LOGNAME", "TMPDIR", "PATH",
                                                "RUSTUP_HOME") if key in os.environ}
        env.update(CARGO_TARGET_DIR=str(target), repo_root=str(checkout))
        command = ["/bin/bash", "-ec", '. scripts/pinned-toolchain.sh; test "$RUSTUP_TOOLCHAIN" = 1.100.1; '
                   'pinned_cargo test '
                   '--locked --offline -j 2 --lib -p "$1" -- --test-threads=1', "parallel", package]
        print(f"{checkout} {package} target={target}", flush=True)
        return subprocess.run(command, cwd=checkout, env=env, pass_fds=fds).returncode


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("plan", "screen"))
    parser.add_argument("plan", type=Path)
    parser.add_argument("agent", nargs="?")
    args = parser.parse_args()
    rows = json.loads(args.plan.read_text())
    validate(rows)
    if args.action == "plan":
        return 0
    row = next((r for r in rows if r["name"] == args.agent), None)
    if not row or not row.get("package"):
        raise ValueError("select an assigned build")
    return screen(Path(row["checkout"]), row["package"])


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
