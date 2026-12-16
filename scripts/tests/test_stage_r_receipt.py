from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


HERE = Path(__file__).resolve().parent
SCRIPT = HERE.parent / "stage-r-receipt.py"
EXCERPTS = HERE / "fixtures" / "stage-r-receipt"
PR = 41
HEAD = "90f59fe07df172d3d82104dd8326e46db3c3a95e"
BASE = "c38467b0603545a82cb789d5886ab1fa296906c6"
TESTED = "cdf10e3e6652b10124c4fbe527654a43df882689"
OTHER = "a" * 40
MERGE = "b" * 40
LABEL = "stage-r-phase-close"
OWNER = f"stage-r-owner-review: approved head {HEAD} base {BASE}"
WORKFLOW = ".github/workflows/ci.yml"
RUNS = f"actions/runs?event=pull_request&head_sha={HEAD}&per_page=100"
WINDOWS_STEP = "Materialize the Windows-compatible paths from the exact revision"
CHECKOUT_STEP = "Run actions/checkout@" + "c" * 40
CADENCE_STEP = "Decide whether full validation is due"
JOBS = ("source", "linux", "windows")


class Scenario:
    def __init__(self, *, historical=False, number=PR, run_id=30):
        self.number = number
        self.pr = {
            "state": "open",
            "head": {"sha": HEAD, "ref": "ledger3-pilot", "repo": {"id": 1}},
            "base": {"sha": BASE, "repo": {"id": 1}},
            "labels": [{"name": LABEL}],
            "changed_files": 1,
        }
        self.files = [{"filename": ".github/workflows/ci.yml"}]
        self.comments = [{"user": {"login": "abouzoubaa"}, "body": OWNER}]
        self.runs = []
        self.jobs = {}
        self.logs = {}
        self.commits = {sha: {"sha": sha, "parents": [{"sha": BASE}, {"sha": HEAD}]}
                        for sha in (TESTED, MERGE)}
        self.add_run(run_id, historical=historical)

    def add_run(self, run_id, *, attempt=1, conclusion="success", route="success", historical=False):
        run = {
            "path": WORKFLOW, "event": "pull_request", "head_sha": HEAD,
            "head_branch": "ledger3-pilot",
            "id": run_id, "created_at": f"2026-12-15T00:00:{run_id % 60:02d}Z",
            "run_attempt": attempt, "status": "completed" if conclusion else "in_progress",
            "conclusion": conclusion, "pull_requests": [{"number": PR, "head": {"sha": HEAD}}],
        }
        self.runs.insert(0, run)
        jobs = [
            self.job(run_id, attempt, 1, "source-routing", route),
            self.job(run_id, attempt, 2, "phase-cadence", "success", CADENCE_STEP),
        ]
        self.logs[(jobs[1]["id"], 1)] = "env:\n  PR_ACTION: labeled\n  CHANGED_LABEL: housekeeping\n"
        for i, name in enumerate(JOBS, 3):
            step = WINDOWS_STEP if name == "windows" else CHECKOUT_STEP
            job = self.job(run_id, attempt, i, name, "success", step)
            jobs.append(job)
            if historical:
                log = (EXCERPTS / f"{name}-checkout.txt").read_text()
            elif name == "windows":
                log = f"Materialized 9 paths from {TESTED}.\n"
            else:
                log = f"[command]git log -1 --format=%H\n{TESTED}\n"
            self.logs[job["id"], 1] = log
        self.jobs[run_id, attempt] = jobs
        return run, jobs

    @staticmethod
    def job(run, attempt, index, name, conclusion, step=None):
        return {
            "id": run * 100 + attempt * 10 + index,
            "name": name, "run_id": run, "run_attempt": attempt,
            "status": "completed" if conclusion else "queued", "conclusion": conclusion,
            "runner_name": "fixture runner", "labels": ["fixture"],
            "steps": [{"number": 1, "name": step, "conclusion": "success"}] if step else [],
        }

    def write(self, path, *, post_only=False):
        def put(endpoint, value, raw=False):
            data = value if raw else json.dumps(value)
            (path / sha256(endpoint.encode()).hexdigest()).write_text(data)

        for sha, commit in self.commits.items():
            put(f"commits/{sha}", commit)
        if post_only:
            return
        put(f"pulls/{self.number}", self.pr)
        put(f"pulls/{self.number}/files?per_page=100", [self.files])
        put(f"issues/{self.number}/comments?per_page=100", [self.comments])
        put(RUNS, [{"workflow_runs": self.runs}])
        for (run, attempt), jobs in self.jobs.items():
            put(f"actions/runs/{run}/attempts/{attempt}/jobs?per_page=100", [{"jobs": jobs}])
        for (job, step), value in self.logs.items():
            put(f"actions/jobs/{job}/steps/{step}/logs", value, raw=True)


def run_cli(scenario, args, *, post_only=False):
    with tempfile.TemporaryDirectory() as directory:
        scenario.write(Path(directory), post_only=post_only)
        return subprocess.run([sys.executable, str(SCRIPT), "--fixtures", directory, *args],
                              capture_output=True, text=True, timeout=10)


def cases():
    yield "labelled green with PR #41 excerpts", Scenario(historical=True), True
    for key, value, title in [
        ("pull_requests", [{"number": 99, "head": {"sha": HEAD}}], "other PR on same head"),
        ("pull_requests", [], "empty pull_requests"),
        ("pull_requests", [{"number": PR, "head": {"sha": OTHER}}], "associated PR head differs"),
        ("head_sha", OTHER, "run head differs"),
        ("event", "push", "push run"),
        ("path", ".github/workflows/other.yml", "other workflow"),
    ]:
        s = Scenario()
        s.runs[0][key] = value
        yield title, s, False

    s = Scenario()
    s.pr["labels"] = []
    yield "label removed after green", s, False
    s = Scenario()
    s.pr["labels"] = []
    s.runs[0].update(status="in_progress", conclusion=None)
    yield "label removed mid-run", s, False

    for conclusion in ("failure", None, "cancelled"):
        s = Scenario()
        s.add_run(31, conclusion=conclusion, route=conclusion)
        yield f"newer full run {conclusion or 'pending'}", s, False
        s = Scenario()
        older = s.runs.pop()
        latest, _ = s.add_run(30, attempt=2, conclusion=conclusion, route=conclusion)
        assert older["run_attempt"] == 1 and latest["run_attempt"] == 2
        yield f"latest attempt {conclusion or 'pending'}", s, False

    s = Scenario()
    s.add_run(31, route="skipped")
    yield "unrelated-label run after green", s, True
    s = Scenario()
    _, jobs = s.add_run(31, route="skipped")
    s.logs[jobs[1]["id"], 1] = "env:\n  PR_ACTION: unlabeled\n  CHANGED_LABEL: stage-r-phase-close\n"
    yield "skipped router without unrelated-label proof", s, False

    s = Scenario()
    s.pr["base"]["sha"] = OTHER
    yield "base moved", s, False
    for title, replace in [
        ("different checkout commits", f"Materialized 9 paths from {OTHER}.\n"),
        ("no SHA match", "complete\n"),
        ("several distinct SHAs", f"Materialized 9 paths from {TESTED}.\nMaterialized 10 paths from {OTHER}.\n"),
        ("SHA only outside checkout", "complete\n"),
    ]:
        s = Scenario()
        job = s.jobs[30, 1][-1]
        s.logs[job["id"], 1] = replace
        if title == "SHA only outside checkout":
            job["steps"].append({"number": 2, "name": "Build", "conclusion": "success"})
            s.logs[job["id"], 2] = f"Materialized 9 paths from {TESTED}.\n"
        yield title, s, False

    s = Scenario()
    s.jobs[30, 1][-1]["steps"][0]["conclusion"] = "failure"
    yield "checkout step not successful", s, False
    s = Scenario()
    del s.logs[s.jobs[30, 1][-1]["id"], 1]
    yield "checkout log missing", s, False
    for conclusion in ("skipped", "cancelled", "failure"):
        s = Scenario()
        s.jobs[30, 1][-1]["conclusion"] = conclusion
        yield f"job {conclusion}", s, False
    s = Scenario()
    s.pr["head"]["repo"]["id"] = 2
    yield "fork", s, False
    s = Scenario()
    s.pr["state"] = "closed"
    yield "closed PR", s, False


class ReceiptTests(unittest.TestCase):
    def test_ci_cases(self):
        for title, scenario, ok in cases():
            with self.subTest(title=title):
                result = run_cli(scenario, [str(PR)])
                verdict = "PASS" if ok else "FAIL"
                self.assertIn(f"CI VERDICT {verdict}", result.stdout, result.stderr + result.stdout)
                self.assertEqual(result.returncode, 0 if ok else 1)
                if ok:
                    self.assertIn("Run association PROVEN via LISTED", result.stdout)
                    self.assertIn(f"Tested commit {TESTED}", result.stdout)
                    self.assertIn("Run 30 attempt 1", result.stdout)
                print(f"{title} | {verdict} | {verdict}")

    def test_checkout_proof(self):
        real_id = 49657718326
        metadata = json.loads((EXCERPTS / "run-49657718326.json").read_text())
        self.assertEqual(metadata["pull_requests"], [])

        def historical(number=PR, *, closed=False):
            s = Scenario(historical=True, number=number, run_id=real_id)
            s.runs[0].update(metadata)
            if closed:
                s.pr.update(state="closed", labels=[])
            return s

        examples = [
            ("PR #41 historical empty list", historical(closed=True), False, "CHECKOUT-PROOF",
             "PR is not open", True),
            ("same evidence for PR #40", historical(40), False, "CHECKOUT-PROOF",
             "expected only pull/40/merge", False),
            ("open matching PR with empty list", historical(), True, "CHECKOUT-PROOF",
             "", True),
        ]
        for name in ("source", "linux"):
            for variant, ref, reason in [
                ("missing ref", "", "found none"),
                ("wrong ref", "refs/remotes/pull/99/merge", "found pull/99/merge"),
                ("mixed refs", "refs/remotes/pull/41/merge refs/remotes/pull/99/merge",
                 "found pull/41/merge, pull/99/merge"),
            ]:
                s = historical()
                job = next(job for job in s.jobs[real_id, 1] if job["name"] == name)
                s.logs[job["id"], 1] = f"{ref}\n[command]git log -1 --format=%H\n{TESTED}\n"
                examples.append((f"{name} {variant}", s, False, "CHECKOUT-PROOF", reason, False))
        s = historical()
        job = next(job for job in s.jobs[real_id, 1] if job["name"] == "windows")
        s.logs[job["id"], 1] = f"Materialized 9 paths from {OTHER}.\n"
        examples.append(("Windows SHA differs", s, False, "CHECKOUT-PROOF",
                         "different commits", False))
        s = historical()
        s.commits[TESTED]["parents"][0]["sha"] = OTHER
        examples.append(("wrong parents", s, False, "CHECKOUT-PROOF", "parents", False))
        s = historical()
        s.runs[0]["head_branch"] = "wrong-branch"
        examples.append(("wrong head_branch", s, False, "", "head_branch", False))
        for title, number, head in [
            ("listed other PR", 40, HEAD), ("listed right PR with wrong head", PR, OTHER),
        ]:
            s = historical()
            s.runs[0]["pull_requests"] = [{"number": number, "head": {"sha": head}}]
            examples.append((title, s, False, "", "contradict", False))

        for title, scenario, ok, route, reason, proven in examples:
            with self.subTest(title=title):
                result = run_cli(scenario, [str(scenario.number)])
                expected = f"{'PASS' if ok else 'FAIL'}, {'PROVEN' if proven else 'UNPROVEN'}"
                verdict = next(line.removeprefix("CI VERDICT ") for line in result.stdout.splitlines()
                               if line.startswith("CI VERDICT "))
                association = next(line.removeprefix("Run association ") for line in result.stdout.splitlines()
                                   if line.startswith("Run association "))
                self.assertEqual(result.returncode, int(not ok), result.stdout)
                self.assertEqual(f"{verdict}, {association.split()[0]}", expected, result.stdout)
                self.assertEqual(association.partition(" via ")[2], route)
                self.assertIn(reason, result.stdout)
                print(f"{title} | {expected} | {verdict}, {association}")

    def test_owner_review_cases(self):
        for title, comments, file, found, rc in [
            ("missing owner comment", [], ".github/workflows/ci.yml", False, 1),
            ("wrong owner SHA", [{"user": {"login": "abouzoubaa"}, "body": OWNER.replace(HEAD, OTHER)}],
             ".github/workflows/ci.yml", False, 1),
            ("wrong author", [{"user": {"login": "other"}, "body": OWNER}], ".github/x", False, 1),
            ("extra text", [{"user": {"login": "abouzoubaa"}, "body": OWNER + "\napproved"}],
             ".github/x", False, 1),
            ("owner optional", [], "docs/plan.md", False, 0),
            ("valid owner", [{"user": {"login": "abouzoubaa"}, "body": OWNER}], ".github/x", True, 0),
        ]:
            with self.subTest(title=title):
                s = Scenario()
                s.comments, s.files = comments, [{"filename": file}]
                result = run_cli(s, [str(PR)])
                self.assertIn("CI VERDICT PASS", result.stdout)
                expected = "FOUND" if found else "NOT FOUND"
                self.assertIn("OWNER REVIEW " + expected, result.stdout)
                self.assertEqual(result.returncode, rc)
                print(f"{title} | CI PASS, {expected}, exit {rc} | CI PASS, {expected}, exit {rc}")

    def test_pre_merge_and_post_merge(self):
        for title, change, expected in [
            ("pre-merge pins hold", {}, 0),
            ("pre-merge label drift", {"labels": []}, 1),
            ("pre-merge base drift", {"base": {"sha": OTHER, "repo": {"id": 1}}}, 1),
        ]:
            s = Scenario()
            s.pr.update(change)
            result = run_cli(s, [str(PR), "--pre-merge", HEAD, BASE])
            self.assertEqual(result.returncode, expected, result.stdout)
            print(f"{title} | exit {expected} | exit {result.returncode}")
        for mismatch in (False, True):
            s = Scenario()
            if mismatch:
                s.commits[MERGE]["parents"][0]["sha"] = OTHER
            # There is deliberately no PR data in the fixtures for this mode.
            result = run_cli(s, ["--post-merge", MERGE, HEAD, BASE], post_only=True)
            verdict = "FAIL" if mismatch else "PASS"
            self.assertIn(f"POST-MERGE {verdict}", result.stdout)
            self.assertEqual(result.returncode, int(mismatch))
            print(f"post-merge parents | {verdict} | {verdict}")


if __name__ == "__main__":
    unittest.main()
