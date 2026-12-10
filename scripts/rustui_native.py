"""Serialize native builds and measurements across checkouts of RustUI."""

from contextlib import contextmanager
import fcntl
import os
from pathlib import Path
import re
import socket
import stat
import subprocess
import sys
import tempfile
import time

SHARED_TARGET = Path.home() / ".cache/rustui-target"
LEGACY_NATIVE_LOCK = SHARED_TARGET / ".rustui-tools-native.lock"
HOST_NATIVE_LOCK = Path("/Users/Shared/rustui2/native.lock")
LOCK_FD = "RUSTUI_NATIVE_LOCK_FD"
LOCK_SOCKET = "RUSTUI_NATIVE_LOCK_SOCKET"
NATIVE_LOCK = (HOST_NATIVE_LOCK if sys.platform == "darwin"
               and (os.path.lexists(HOST_NATIVE_LOCK) or os.environ.get(LOCK_SOCKET))
               else LEGACY_NATIVE_LOCK)


def inherited_fd():
    try:
        fd = int(os.environ.get(LOCK_FD, ""))
        if fd < 3 or not os.path.samestat(os.fstat(fd), NATIVE_LOCK.stat()):
            return None
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        return fd
    except (OSError, ValueError, OverflowError):
        return None


def job_lock_fd():
    address = os.environ.get(LOCK_SOCKET)
    if NATIVE_LOCK != HOST_NATIVE_LOCK or not address:
        return None

    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as client:
        client.settimeout(5)
        client.connect(address)
        client.sendall(b"f")
        message, fds, flags, _ = socket.recv_fds(client, 1, 1)
    try:
        if message != b"1" or len(fds) != 1 or flags & socket.MSG_CTRUNC:
            raise RuntimeError("Source job did not provide its native lock")
        fd = fds[0]
        if not os.path.samestat(os.fstat(fd), HOST_NATIVE_LOCK.stat()):
            raise RuntimeError("Source job lock does not match the native validation inode")
        os.set_inheritable(fd, False)
        return fd
    except BaseException:
        for fd in fds:
            os.close(fd)
        raise


def open_native_lock():
    if NATIVE_LOCK != HOST_NATIVE_LOCK:
        NATIVE_LOCK.parent.mkdir(parents=True, exist_ok=True)
        if not NATIVE_LOCK.exists():
            NATIVE_LOCK.touch(exist_ok=True)
        return NATIVE_LOCK.open("rb")

    parent = HOST_NATIVE_LOCK.parent.lstat()
    if not stat.S_ISDIR(parent.st_mode) or parent.st_uid != 0 or parent.st_mode & 0o022:
        raise RuntimeError(f"native lock parent must be an administrator-owned directory: {HOST_NATIVE_LOCK.parent}")
    lock = os.fdopen(os.open(HOST_NATIVE_LOCK, os.O_RDONLY | os.O_NOFOLLOW), "rb")
    try:
        info = os.fstat(lock.fileno())
        if not stat.S_ISREG(info.st_mode) or info.st_mode & 0o022:
            raise RuntimeError(f"native lock must be a protected regular file: {HOST_NATIVE_LOCK}")
        if LEGACY_NATIVE_LOCK.exists() and not os.path.samestat(info, LEGACY_NATIVE_LOCK.stat()):
            raise RuntimeError("shared and legacy native validation locks have different inodes")
        return lock
    except BaseException:
        lock.close()
        raise


@contextmanager
def native_lock(*, timeout=None):
    fd = inherited_fd()
    if fd is not None:
        yield fd
        return

    fd = job_lock_fd()
    if fd is not None:
        try:
            yield fd
        finally:
            os.close(fd)
        return

    with open_native_lock() as lock:
        if timeout is None:
            fcntl.flock(lock, fcntl.LOCK_EX)
        else:
            deadline = time.monotonic() + timeout
            while True:
                try:
                    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    break
                except BlockingIOError:
                    remaining = deadline - time.monotonic()
                    if remaining <= 0:
                        raise TimeoutError(f"native validation lock still busy after {timeout:g}s: {NATIVE_LOCK}")
                    time.sleep(min(0.25, remaining))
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
        if inherited_fd() is not None:
            sys.exit(0)
        fd = job_lock_fd()
        if fd is None:
            sys.exit(1)
        os.close(fd)
        sys.exit(0)
    if len(sys.argv) < 3 or sys.argv[1] != "--":
        sys.exit("usage: rustui_native.py -- COMMAND [ARG ...]")
    with native_lock() as fd:
        result = native_run(fd, sys.argv[2:])
    sys.exit(result.returncode if result.returncode >= 0 else 128 - result.returncode)


if __name__ == "__main__":
    main()
