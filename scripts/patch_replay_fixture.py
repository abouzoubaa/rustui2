"""Keep legacy patch writes within explicitly selected temporary fixtures."""

from __future__ import annotations

import os
from pathlib import Path
import tempfile


def isolated_fixture_root(root: Path | None, repository: Path) -> Path:
    """Validate an explicit, caller-owned scratch root, including a missing child."""
    if root is None:
        raise ValueError("patch replay requires an explicit isolated temporary fixture")

    supplied = Path(os.path.abspath(root))
    temp_alias = Path(tempfile.gettempdir())
    temp_root = temp_alias.resolve()
    if supplied.is_relative_to(temp_alias):
        supplied = temp_root / supplied.relative_to(temp_alias)
    if supplied == temp_root or not supplied.is_relative_to(temp_root):
        raise ValueError(f"patch replay fixture must be below the temporary directory: {root}")
    if supplied != supplied.resolve():
        raise ValueError(f"patch replay fixture must not use a symlink path: {root}")
    if supplied.is_relative_to(repository.resolve()) or any(
        os.path.lexists(parent / ".git") for parent in (supplied, *supplied.parents)
    ):
        raise ValueError(f"patch replay refuses a repository checkout: {root}")
    if supplied.exists() and not supplied.is_dir():
        raise ValueError(f"patch replay fixture must be a directory: {root}")
    if not supplied.exists() and not supplied.parent.is_dir():
        raise ValueError(f"patch replay fixture must have an existing parent: {root}")

    if os.name == "posix":
        for parent in (supplied, *supplied.parents):
            if parent == temp_root:
                break
            if parent.is_dir():
                info = parent.stat()
                if info.st_uid == os.getuid() and info.st_mode & 0o077 == 0:
                    return supplied
        raise ValueError(f"patch replay requires a private temporary directory: {root}")
    return supplied


def fixture_target(root: Path, relative: str | Path) -> Path:
    """Reject targets that alias other paths or select a nested checkout."""
    name = Path(relative)
    if name.anchor or not name.parts or ".." in name.parts or ".git" in name.parts:
        raise ValueError(f"unsafe target: {relative}")
    path = root / name
    if path != path.resolve():
        raise ValueError(f"non-regular target: {path}")
    for location in (path, *path.parents):
        if location == root:
            break
        if os.path.lexists(location / ".git"):
            raise ValueError(f"patch replay refuses a nested repository checkout: {location}")
    if path.is_file() and path.stat().st_nlink != 1:
        raise ValueError(f"patch replay refuses a linked file: {path}")
    return path


def check_fixture_tree(path: Path) -> None:
    """Refuse to recursively remove a tree containing another checkout."""
    for directory, dirs, files in os.walk(path, followlinks=False):
        if ".git" in dirs or ".git" in files:
            raise ValueError(f"patch replay refuses a nested repository checkout: {directory}")


def fixture_git_environment() -> dict[str, str]:
    """Keep Git repository discovery local to the selected fixture."""
    env = os.environ.copy()
    for name in (
        "GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR", "GIT_INDEX_FILE", "GIT_PREFIX",
    ):
        env.pop(name, None)
    return env
