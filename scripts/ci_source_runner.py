"""Provision the isolated self-hosted Source job and record its receipt."""

import json
import os
from pathlib import Path
import platform
import pwd
import re
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time
from urllib.request import urlopen

import rustui_native


def runner_paths(run_root):
    if sys.platform != "darwin" or pwd.getpwuid(os.getuid()).pw_name != "rustui2-ci":
        raise RuntimeError("self-hosted Source requires the dedicated rustui2-ci macOS account")
    temp = Path(os.environ["RUNNER_TEMP"]).resolve(strict=True)
    repo = os.environ["GITHUB_REPOSITORY"].split("/")[1]
    workspace = temp.parent / repo / repo
    if (workspace.resolve(strict=True) != workspace
            or Path(os.environ["GITHUB_WORKSPACE"]).resolve(strict=True) != workspace
            or any(path.stat().st_uid != os.getuid() for path in (temp, temp.parent, workspace))):
        raise RuntimeError("refusing to clean a workspace outside the dedicated runner work directory")
    root = run_root.resolve(strict=True)
    if (root != run_root or root.parent != temp or not root.name.startswith("rustui-source.")
            or root.stat().st_uid != os.getuid() or root.stat().st_mode & 0o077):
        raise RuntimeError("Source job scratch directory is outside the private runner temp area")
    return root, workspace, temp


def remove(path):
    if path.is_symlink() or path.is_file():
        path.unlink()
    elif path.is_dir():
        shutil.rmtree(path)


def clean_checkout(workspace, temp):
    for child in workspace.iterdir():
        remove(child)
    for name in ("rustui-v060", "gpui-kit-0.9.1-fixture"):
        remove(temp / name)


def hold(address):
    def terminate(_signum, _frame):
        raise SystemExit(0)

    signal.signal(signal.SIGTERM, terminate)
    rustui_native.NATIVE_LOCK = rustui_native.HOST_NATIVE_LOCK
    try:
        with rustui_native.native_lock(timeout=600) as fd, socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as server:
            server.bind(str(address))
            server.listen()
            print("ready", flush=True)
            deadline = time.monotonic() + 100 * 60
            while (remaining := deadline - time.monotonic()) > 0:
                server.settimeout(remaining)
                try:
                    client, _ = server.accept()
                except TimeoutError:
                    break
                with client:
                    client.settimeout(5)
                    try:
                        command = client.recv(1)
                        if command == b"x":
                            return
                        if command == b"f":
                            socket.send_fds(client, [b"1"], [fd])
                    except OSError:
                        # A client that disconnects does not release the job lock.
                        continue
    finally:
        address.unlink(missing_ok=True)
        address.parent.rmdir()


def stop(address):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as client:
        client.settimeout(5)
        client.connect(str(address))
        client.sendall(b"x")
        if client.recv(1) != b"":
            raise RuntimeError("native lock holder did not acknowledge release")


def start(run_root):
    root, workspace, temp = runner_paths(run_root)
    # Darwin Unix socket paths are limited to 103 bytes. The socket is private
    # to this job and the build/cache directories stay under RUNNER_TEMP.
    socket_dir = Path(tempfile.mkdtemp(prefix="rustui-source-", dir="/private/tmp"))
    address = socket_dir / "s"
    state = root / "native-lock.log"
    env = os.environ.copy()
    env.pop(rustui_native.LOCK_SOCKET, None)
    env.pop(rustui_native.LOCK_FD, None)
    try:
        with state.open("w") as log:
            holder = subprocess.Popen(
                [sys.executable, __file__, "hold", str(address)],
                env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=log,
                text=True, start_new_session=True,
            )
        with holder.stdout:
            if holder.stdout.readline().strip() != "ready":
                holder.wait()
                raise RuntimeError(state.read_text().strip() or "Source native lock holder failed")
        clean_checkout(workspace, temp)
        paths = {
            "HOME": root / "home",
            "CARGO_HOME": root / "cargo",
            "RUSTUP_HOME": root / "rustup",
            "CARGO_TARGET_DIR": root / "target",
            "TMPDIR": root / "tmp",
            "XDG_CACHE_HOME": root / "xdg-cache",
            "XDG_CONFIG_HOME": root / "xdg-config",
            "XDG_DATA_HOME": root / "xdg-data",
            "XDG_STATE_HOME": root / "xdg-state",
        }
        for directory in paths.values():
            directory.mkdir(mode=0o700)
        paths.update(SOURCE_RUN_ROOT=root, RUSTUI_NATIVE_LOCK_SOCKET=address)
        with Path(os.environ["GITHUB_ENV"]).open("a") as github_env:
            for key, value in paths.items():
                github_env.write(f"{key}={value}\n")
    except BaseException:
        if address.exists():
            stop(address)
        elif socket_dir.exists():
            socket_dir.rmdir()
        raise
    print(f"Acquired native validation lock for Source: {rustui_native.HOST_NATIVE_LOCK}")


def finish(run_root):
    root, workspace, temp = runner_paths(run_root)
    address = Path(os.environ[rustui_native.LOCK_SOCKET])
    try:
        clean_checkout(workspace, temp)
        remove(root)
    finally:
        stop(address)


def output(*command):
    try:
        return subprocess.check_output(command, stderr=subprocess.DEVNULL, text=True).strip()
    except (OSError, subprocess.CalledProcessError):
        return "unavailable"


def reported_labels():
    repo = os.environ["GITHUB_REPOSITORY"]
    run = os.environ["GITHUB_RUN_ID"]
    attempt = os.environ["GITHUB_RUN_ATTEMPT"]
    url = f"https://api.github.com/repos/{repo}/actions/runs/{run}/attempts/{attempt}/jobs"
    try:
        with urlopen(url, timeout=5) as response:
            jobs = json.load(response)["jobs"]
        return next(
            ", ".join(job["labels"]) for job in jobs
            if job["name"] == "source" and job["runner_name"] == os.environ.get("RUNNER_NAME")
        )
    except (OSError, ValueError, KeyError, StopIteration):
        return None


def summarize():
    log = Path(os.environ["RUNNER_TEMP"]) / "rustui-source-check.log"
    lines = ["## Source runner", "", f"- Runner name: {os.environ.get('RUNNER_NAME', 'unavailable')}"]
    actual_labels = reported_labels()
    labels = actual_labels or os.environ["SOURCE_REQUESTED_LABELS"]
    label_kind = "Runner labels" if actual_labels else "Requested runner labels"
    lines.extend([
        f"- {label_kind}: {labels}",
        f"- macOS: {output('sw_vers', '-productVersion')} ({output('sw_vers', '-buildVersion')})",
        f"- Architecture: {platform.machine()}",
        f"- Checkout SHA: {output('git', 'rev-parse', 'HEAD')}",
        f"- PR head or event SHA: {os.environ['SOURCE_REQUESTED_SHA']}",
    ])
    toolchain = Path("rust-toolchain.toml")
    if toolchain.is_file():
        channel = re.search(r'^\s*channel\s*=\s*"([^"]+)"', toolchain.read_text(), re.M)
        if channel:
            lines.extend([
                f"- Pinned toolchain: {channel[1]}",
                f"- Rust: {output('rustup', 'run', channel[1], 'rustc', '--version')}",
                f"- Cargo: {output('rustup', 'run', channel[1], 'cargo', '--version')}",
            ])
    groups = re.findall(
        r"^test result: (?:ok|FAILED|ignored)\. (\d+) passed; (\d+) failed; (\d+) ignored;",
        log.read_text(errors="replace") if log.is_file() else "", re.M,
    )
    if groups:
        passed, failed, ignored = (sum(map(int, values)) for values in zip(*groups))
        lines.append(f"- Observed check.sh tests: {passed} passed, {failed} failed, {ignored} ignored, {len(groups)} groups")
    else:
        lines.append("- Observed check.sh tests: unavailable")
    with Path(os.environ["GITHUB_STEP_SUMMARY"]).open("a") as receipt:
        receipt.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    if sys.argv[1:] == ["summary"]:
        summarize()
    else:
        action, path = sys.argv[1:]
        {"start": start, "hold": hold, "finish": finish}[action](Path(path))
