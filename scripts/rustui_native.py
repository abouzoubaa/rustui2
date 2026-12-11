"""Serialize native builds and measurements across checkouts of RustUI."""

from contextlib import contextmanager
import fcntl
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

SHARED_TARGET = Path.home() / ".cache/rustui-target"
NATIVE_LOCK = SHARED_TARGET / ".rustui-tools-native.lock"
LOCK_FD = "RUSTUI_NATIVE_LOCK_FD"


def inherited_fd():
    try:
        fd = int(os.environ.get(LOCK_FD, ""))
        if fd < 3 or not os.path.samestat(os.fstat(fd), NATIVE_LOCK.stat()):
            return None
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        return fd
    except (OSError, ValueError, OverflowError):
        return None


@contextmanager
def native_lock():
    fd = inherited_fd()
    if fd is not None:
        yield fd
        return

    NATIVE_LOCK.parent.mkdir(parents=True, exist_ok=True)
    if not NATIVE_LOCK.exists():
        NATIVE_LOCK.touch(exist_ok=True)
    with NATIVE_LOCK.open("rb") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        yield lock.fileno()


def native_run(fd, command, *, env=None, **options):
    env = dict(os.environ if env is None else env)
    env[LOCK_FD] = str(fd)
    return subprocess.run(command, env=env, pass_fds=(fd,), **options)


def selected_tests(log):
    tests = re.findall(r"^test (\S+) \.\.\. (ok|FAILED|ignored(?:,.*)?)$", log, re.M)
    counts = re.findall(r"^running (\d+) tests?$", log, re.M)
    names = [name for name, _ in tests]
    if (len(counts) != 1 or int(counts[0]) != len(names)
            or not any(status in ("ok", "FAILED") for _, status in tests)):
        raise ValueError(f"could not verify nonzero test selection (counts={counts}, names={names})")
    return names


def screen(fd, command, *, cwd, env, expected=None):
    # Preserve all Cargo diagnostics and the original exit status. Spooled file
    # is only used for checking libtest's selection after the command completes.
    with tempfile.TemporaryFile() as log:
        result = native_run(fd, command, cwd=cwd, env=env, stdout=log, stderr=subprocess.STDOUT)
        log.seek(0)
        raw = log.read().decode(errors="replace")
    print(raw, end="", flush=True)
    result.check_returncode()
    names = selected_tests(raw)
    if expected is not None:
        passed = re.findall(r"^test (\S+) \.\.\. ok$", raw, re.M)
        if sorted(passed) != sorted(expected) or len(names) != len(expected):
            raise ValueError(f"expected {sorted(expected)} to pass, observed {passed}")
    print(f"Selected {len(names)} tests:")
    print("\n".join(names))


def main():
    if sys.argv[1:] == ["--held"]:
        sys.exit(0 if inherited_fd() is not None else 1)
    if len(sys.argv) < 3 or sys.argv[1] != "--":
        sys.exit("usage: rustui_native.py -- COMMAND [ARG ...]")
    with native_lock() as fd:
        result = native_run(fd, sys.argv[2:])
    sys.exit(result.returncode if result.returncode >= 0 else 128 - result.returncode)


if __name__ == "__main__":
    main()
