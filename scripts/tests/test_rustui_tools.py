import importlib.util
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
import rustui_ci
import rustui_native
import rustui_timing
from rustui_pixels import compare_manifest, png_manifest

TOOLS = runpy.run_path(str(SCRIPTS / "rustui-tools"))
sys.path.pop(0)


class WorkflowCacheTests(unittest.TestCase):
    def test_fixture_reuses_linked_sources_and_keys_manifest_changes(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ("apps/Lab", "crates", "vendor"):
                (root / name).mkdir(parents=True)
            paths = ("Cargo.toml", "Cargo.lock", "apps/Lab/Cargo.toml",
                     "apps/Lab/lib.rs", "scripts/rustui-tools", "scripts/rustui_cache.py",
                     "scripts/stage_work_budget_fixture.py", "scripts/check_work_budgets.py")
            for name in paths:
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(name)
            fixture = TOOLS["budget_fixture"]
            with patch.dict(fixture.__globals__, ROOT=root, CACHE=root / "target/rustui-tools"):
                first = fixture()
                (root / "scripts/rustui-tools").write_text("edited CLI help")
                self.assertEqual(fixture(), first)
                (root / "apps/Lab/lib.rs").write_text("edited source")
                self.assertEqual(fixture(), first)
                self.assertEqual((first / "apps/Lab/lib.rs").read_text(), "edited source")

                (root / "apps/Lab/Cargo.toml").write_text("edited manifest")
                second = fixture()
                self.assertNotEqual(first, second)
                self.assertEqual((second / "apps/Lab/Cargo.toml").read_text(), "edited manifest")
                (second / "apps/Lab/Cargo.toml").write_text("corrupt manifest")
                with self.assertRaisesRegex(ValueError, "fixture contents changed"):
                    fixture()

    def test_frozen_reference_rejects_changed_binary_and_inputs(self):
        with tempfile.TemporaryDirectory() as folder:
            bucket = Path(folder)
            build = bucket / "build"
            build.mkdir()
            for name in TOOLS["FROZEN"]:
                (build / name).write_text(name)
            inputs = {"revision": "example", "flags": ["--release", "--locked", "--offline"]}
            identity = {"inputs": inputs, "outputs": {
                name: TOOLS["digest"](build / name) for name in TOOLS["FROZEN"]
            }}
            (build / "identity.json").write_text(json.dumps(identity))
            frozen = build.rename(bucket / TOOLS["key"](identity))
            for path in frozen.iterdir():
                path.chmod(0o444)
            frozen.chmod(0o555)
            validate = TOOLS["validate_reference"]
            self.assertEqual(validate(bucket, inputs), frozen)
            with self.assertRaisesRegex(ValueError, "reference identity changed"):
                validate(bucket, dict(inputs, revision="different"))
            binary = frozen / "lab"
            binary.chmod(0o644)
            binary.write_text("changed binary")
            binary.chmod(0o444)
            try:
                with self.assertRaisesRegex(ValueError, "reference contents changed"):
                    validate(bucket, inputs)
            finally:
                frozen.chmod(0o755)

    def test_reference_publication_reuses_the_same_read_only_entry(self):
        with tempfile.TemporaryDirectory() as folder:
            freeze = TOOLS["freeze_reference"]
            calls = []

            def run(command, *args, **options):
                calls.append(command[0])
                if command[0] == "/bin/bash":
                    build = command[-1]
                    build.mkdir()
                    for name in TOOLS["FROZEN"]:
                        (build / name).write_text("example" if name == "revision" else name)
                    (build / "lab.build").write_text("raw build evidence")

            with patch.dict(freeze.__globals__, REFERENCES=Path(folder), run=run,
                            canonical_checkout=lambda source, destination, revision, env: destination.mkdir(),
                            reference_environment=lambda cache: {},
                            reference_inputs=lambda source, env: {"revision": "example"}):
                first = freeze(Path(folder) / "checkout-a")
                self.assertEqual(freeze(Path(folder) / "checkout-b"), first)
                self.assertEqual((first / "lab.build").read_text(), "raw build evidence")
                self.assertEqual(first.stat().st_mode & 0o777, 0o555)
                self.assertEqual((first / "identity.json").stat().st_mode & 0o777, 0o444)
                self.assertEqual(calls, ["/bin/bash", "shasum"])


class NativeWorkflowTests(unittest.TestCase):
    def test_screen_reports_exact_names_and_rejects_empty_or_partial_selection(self):
        parse = rustui_native.selected_tests
        names = ["some::group::alpha", "some::group::beta"]
        output = f"running 2 tests\ntest {names[0]} ... ok\ntest {names[1]} ... ignored, fixture\n"
        self.assertEqual(parse(output), names)
        for log in ("running 0 tests\n", "cargo output only", output.replace("2 tests", "3 tests")):
            with self.subTest(log=log), self.assertRaisesRegex(ValueError, "nonzero test selection"):
                parse(log)

    def test_exact_selection_rejects_ignored_or_substituted_test(self):
        with tempfile.TemporaryFile() as token:
            fd = token.fileno()
            for row in ("test beta ... ok", "test alpha ... ignored"):
                output = f"running 2 tests\ntest guard ... ok\n{row}"
                with self.subTest(row=row), self.assertRaisesRegex(ValueError, "expected"):
                    rustui_native.screen(fd, [sys.executable, "-c", "import sys;print(sys.argv[1])", output],
                                         cwd=SCRIPTS, env=os.environ, expected=["guard", "alpha"])

    def test_shared_lock_blocks_peer_and_reenters_through_shell(self):
        worker = (
            "import pathlib,sys; import rustui_native as lock; "
            "lock.NATIVE_LOCK=pathlib.Path(sys.argv[1]); "
            "print('waiting',flush=True); "
            "exec('with lock.native_lock(): print(\"entered\",flush=True)')"
        )
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "native.lock"
            env = dict(os.environ, PYTHONPATH=str(SCRIPTS))
            command = [sys.executable, "-c", worker, str(path)]
            with patch.object(rustui_native, "NATIVE_LOCK", path):
                with rustui_native.native_lock() as fd:
                    child = rustui_native.native_run(
                        fd, ["/bin/bash", "-c", 'exec "$@"', "worker", *command],
                        env=env, check=True, capture_output=True, text=True, timeout=5)
                    self.assertEqual(child.stdout.splitlines(), ["waiting", "entered"])
                    peer = subprocess.Popen(command, env=env, stdout=subprocess.PIPE, text=True)
                    self.addCleanup(peer.stdout.close)
                    self.addCleanup(peer.wait, 5)
                    self.assertEqual(peer.stdout.readline().strip(), "waiting")
                    with self.assertRaises(subprocess.TimeoutExpired):
                        peer.wait(timeout=0.25)
                self.assertEqual(peer.communicate(timeout=5)[0].strip(), "entered")


class TimingTests(unittest.TestCase):
    def test_overlapping_intervals_count_once(self):
        self.assertEqual(rustui_timing.covered([(4, 10), (1, 5), (2, 3), (12, 14)]), 11)

    def test_ci_span_preserves_failures_and_rejects_mixed_heads(self):
        def job(name, end):
            return dict(name=name, run_attempt=1, head_sha="a", status="completed", id=1,
                        run_id=2, started_at="2026-12-06T12:00:00Z",
                        completed_at=f"2026-12-06T12:00:{end}Z", conclusion="failure")
        jobs = [job("source", 30), job("linux", 10), job("windows", 20)]
        receipt = rustui_timing.ci_times(jobs, "a", 1)
        self.assertEqual(receipt["critical_span_s"], 30)
        self.assertEqual(receipt["jobs"]["source"]["conclusion"], "failure")
        jobs[0]["head_sha"] = "b"
        with self.assertRaisesRegex(ValueError, "mixed"):
            rustui_timing.ci_times(jobs, "a", 1)


class CiRegisterTests(unittest.TestCase):
    def test_actions_dispositions_preserve_pending_and_terminal_states(self):
        for status, conclusion, expected in (
            ("queued", None, "pending"), ("in_progress", None, "pending"),
            ("completed", None, "error"), ("completed", "cancelled", "cancelled"),
            ("completed", "skipped", "skipped"), ("completed", "success", "success"),
            ("completed", "failure", "failure"), ("completed", "timed_out", "timed_out"),
        ):
            with self.subTest(status=status, conclusion=conclusion):
                self.assertEqual(rustui_ci.disposition({"status": status, "conclusion": conclusion}), expected)

    def test_local_evidence_is_bound_to_the_exact_head(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "acceptance.json"
            path.write_text(json.dumps({"head_sha": "local-head", "exit": 0}))
            self.assertEqual(rustui_ci.local_receipt(path, "local-head")["exit"], 0)
            with self.assertRaisesRegex(ValueError, "requested head_sha"):
                rustui_ci.local_receipt(path, "other-head")

    def test_snapshot_selects_exact_pr_and_latest_workflow_attempt(self):
        head = "a" * 40
        base = {"ref": "r-tools-2", "sha": "b" * 40, "repo": {"id": 1}}
        branch = {"ref": "r-tools-3", "sha": head, "repo": {"id": 1}}
        pr = {"number": 23, "base": base, "head": branch, "html_url": "", "draft": True,
              "state": "open", "requested_reviewers": []}
        run = {"event": "pull_request", "head_sha": head, "head_branch": branch["ref"],
               "pull_requests": [{"number": 23, "base": base, "head": branch}],
               "workflow_id": 1, "path": rustui_ci.WORKFLOW, "id": 4, "html_url": "",
               "run_number": 4, "run_attempt": 2, "check_suite_id": 99,
               "status": "completed", "conclusion": "success"}
        unrelated = dict(run, id=5, pull_requests=[{"number": 22, "base": base, "head": branch}])
        job = {"id": 10, "name": "source", "head_sha": head, "run_attempt": 2,
               "status": "completed", "conclusion": "success", "html_url": ""}
        review = {"id": 8, "state": "COMMENTED", "commit_id": head, "submitted_at": "today",
                  "html_url": "", "user": {"login": "bot"}}

        def collect(endpoint, field=None, deadline=None):
            if field == "workflow_runs":
                return [run, unrelated, dict(run, id=3, run_number=3)]
            if field == "jobs":
                self.assertTrue(endpoint.endswith("/4/jobs?filter=all"))
                return [job, dict(job, id=11, run_attempt=1),
                        dict(job, id=12, name="linux", run_attempt=1)]
            return [review, dict(review, commit_id="old-head")] if endpoint.endswith("/reviews") else []

        report = {}
        with patch.object(rustui_ci, "gh", return_value=pr), patch.object(rustui_ci, "collect", collect), \
             patch.object(rustui_ci, "review_threads", return_value=[{"id": "t", "isResolved": False}]):
            rustui_ci.snapshot(report, 23, head)
        self.assertEqual(report["unmatched_run_ids"], [5])
        self.assertEqual([job["id"] for job in report["workflows"][0]["jobs"]], [10, 12])
        self.assertEqual(report["workflows"][0]["missing_jobs"],
                         sorted(set(rustui_ci.EXPECTED_JOBS) - {"source", "linux"}))
        self.assertIn("missing", report["ci_states"])
        self.assertEqual(report["review_state"], "threads_unresolved")
        self.assertEqual([row["id"] for row in report["exact_head_reviews"]], [8])


@unittest.skipUnless(importlib.util.find_spec("PIL"), "PNG validation requires Pillow")
class PixelManifestTests(unittest.TestCase):
    def test_encoded_hash_can_differ_for_identical_decoded_pixels_and_mismatches_remain(self):
        from PIL import Image

        with tempfile.TemporaryDirectory() as folder:
            directory = Path(folder)
            image = Image.new("RGBA", (12, 16), (2, 1, 32, 127))
            image.save(directory / "a.png", compress_level=0)
            image.save(directory / "b.png", compress_level=9)
            raw = (directory / "a.png").read_bytes()
            frames = png_manifest(directory, (12, 16))
            self.assertEqual(frames["a"]["rgba_sha256"], frames["b"]["rgba_sha256"])
            self.assertNotEqual(frames["a"]["png_sha256"], frames["b"]["png_sha256"])
            reference = directory / "reference.json"
            reference.write_text(json.dumps({"rgba_sha256": {"a": "different", "b": frames["b"]["rgba_sha256"]},
                                             "clock_source_sha256": "same-clock"}))
            capture = {"rgba_sha256": {name: frame["rgba_sha256"] for name, frame in frames.items()},
                       "clock_source_sha256": "same-clock"}
            self.assertEqual(compare_manifest(reference, capture)["different_frames"], ["a"])
            self.assertEqual((directory / "a.png").read_bytes(), raw)


if __name__ == "__main__":
    unittest.main()
