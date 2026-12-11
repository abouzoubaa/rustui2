"""Versioned input for tests that replay the v0.6.0 patch stack."""
from functools import lru_cache
from pathlib import Path
import subprocess
import tempfile

from scripts.patch_replay_fixture import isolated_fixture_root

ROOT = Path(__file__).resolve().parents[2]
RELEASE = "b9a7a5040188eb7ff44677c3e7476fdb8022e594"


@lru_cache(maxsize=1)
def release_commit():
    commit = subprocess.check_output(
        ["git", "-C", ROOT, "rev-parse", "v0.6.0^{commit}"], text=True
    ).strip()
    if commit != RELEASE:
        raise ValueError(f"incorrect v0.6.0 tag: {commit}")
    return commit


def release_bytes(path):
    return subprocess.check_output(["git", "-C", ROOT, "show", f"{release_commit()}:{path}"])


def materialize(destination, paths):
    """Materialize the selected release paths into an explicit, empty fixture."""
    import tarfile

    destination = isolated_fixture_root(destination, ROOT)
    if destination.exists() and any(destination.iterdir()):
        raise ValueError(f"release archive requires an empty fixture: {destination}")
    with tempfile.TemporaryDirectory(prefix="release-archive-", dir=destination.parent) as temporary:
        staged = Path(temporary) / "source"
        staged.mkdir(mode=0o700)
        with subprocess.Popen(
            ["git", "-C", ROOT, "archive", release_commit(), "--", *sorted(set(paths))],
            stdout=subprocess.PIPE,
        ) as process:
            with tarfile.open(fileobj=process.stdout, mode="r|") as archive:
                archive.extractall(staged, filter="data")
            if process.wait():
                raise ValueError("could not read the release fixture")
        destination = isolated_fixture_root(destination, ROOT)
        if destination.exists():
            destination.rmdir()
        staged.rename(destination)
