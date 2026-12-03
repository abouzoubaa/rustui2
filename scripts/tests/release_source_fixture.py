"""Versioned input for tests that replay the v0.6.0 patch stack."""
from functools import lru_cache
from pathlib import Path
import subprocess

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
    """Copy only the named release paths, with Git file modes."""
    import tarfile
    with subprocess.Popen(["git", "-C", ROOT, "archive", release_commit(), "--", *sorted(set(paths))],
                          stdout=subprocess.PIPE) as process:
        with tarfile.open(fileobj=process.stdout, mode="r|") as archive:
            archive.extractall(destination, filter="data")
        if process.wait():
            raise ValueError("could not read the release fixture")
