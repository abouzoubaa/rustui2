from contextlib import ExitStack
import fcntl
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import rustui_parallel as workflow
sys.path.pop(0)


class ParallelAdmissionTests(unittest.TestCase):
    def test_assignment_controls(self):
        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory)
            repo = base / "repo"
            subprocess.run(["git", "init", "-q", repo], check=True)
            subprocess.run(["git", "-C", repo, "-c", "user.name=Test", "-c",
                            "user.email=test@example.invalid", "commit", "-qm", "base",
                            "--allow-empty"], check=True)
            rows = []
            for name in ("core", "macros"):
                checkout = base / name
                subprocess.run(["git", "-C", repo, "worktree", "add", "-qb", name, checkout],
                               check=True)
                rows.append(dict(name=name, checkout=str(checkout), writes=[name],
                                 after=[], package="rustui-" + name))
            workflow.validate(rows, repo)
            nested = Path(rows[0]["checkout"]) / "src"
            nested.mkdir()
            linked = nested / "linked"
            subprocess.run(["git", "-C", repo, "worktree", "add", "-qb", "linked", linked],
                           check=True)
            for changes, reason in [
                (dict(checkout=str(linked)), "checkout collision"),
                (dict(checkout=str(nested)), "worktree root"),
                (dict(writes=["CORE/src"]), "overlapping ownership"),
                (dict(checkout=rows[0]["checkout"]), "checkout collision"),
                (dict(package="rustui-lab"), "unqualified package"),
                (dict(after=["macros"]), "cyclic dependencies"),
            ]:
                with self.subTest(reason=reason), self.assertRaisesRegex(ValueError, reason):
                    workflow.validate([rows[0], dict(rows[1], **changes)], repo)

    def test_two_independent_slots_and_target_collision(self):
        with tempfile.TemporaryDirectory() as directory:
            pool = Path(directory)
            native = pool / "native"
            with workflow.build_locks(native, pool, "a", "rustui-core"):
                with self.assertRaisesRegex(ValueError, "busy"):
                    with workflow.build_locks(native, pool, "a", "rustui-macros"):
                        self.fail("target collision admitted")
                with self.assertRaisesRegex(ValueError, "busy"):
                    with workflow.build_locks(native, pool, "b", "rustui-core"):
                        self.fail("duplicate package admitted")
                with workflow.build_locks(native, pool, "b", "rustui-macros"):
                    with ExitStack() as stack, self.assertRaisesRegex(ValueError, "busy"):
                        workflow.acquire(stack, native, fcntl.LOCK_EX)

    def test_measurement_exclusion_in_both_directions(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "native"
            for first, second in [(fcntl.LOCK_EX, fcntl.LOCK_SH),
                                  (fcntl.LOCK_SH, fcntl.LOCK_EX),
                                  (fcntl.LOCK_EX, fcntl.LOCK_EX)]:
                with self.subTest(first=first, second=second), ExitStack() as stack:
                    workflow.acquire(stack, path, first)
                    with self.assertRaisesRegex(ValueError, "busy"):
                        workflow.acquire(stack, path, second)
