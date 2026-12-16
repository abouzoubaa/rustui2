#!/usr/bin/env python3
"""Verify a Stage R receipt using GitHub GETs or an offline response directory."""

import argparse
from dataclasses import dataclass, field
from datetime import datetime, timezone
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
from urllib.parse import urlencode


REPO = "repos/abouzoubaa/rustui2"
WORKFLOW = ".github/workflows/ci.yml"
LABEL = "stage-r-phase-close"
SHA = r"[0-9a-f]{40}"
JOBS = ("source", "linux", "windows")
CHECKOUT = re.compile(r"Run actions/checkout@" + SHA)
MATERIALIZE = "Materialize the Windows-compatible paths from the exact revision"
TIMESTAMP = re.compile(r"^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z ")
ANSI = re.compile(r"\x1b\[[0-9;]*m")
GIT_LOG = re.compile(r"(?:\[command\])?\S*?\bgit log -1 --format=%H")
MERGE_REF = re.compile(r"(?<![\w-])pull/([0-9]+)/merge(?![\w./-])")
WINDOWS_SHA = re.compile(r"Materialized \d+ paths from (" + SHA + r")\.(?: .*)?")


class EvidenceError(Exception):
    """Missing, stale or contradictory evidence."""


class GitHub:
    def __init__(self, fixtures=None):
        self.fixtures = fixtures

    def get(self, endpoint, *, pages=False):
        if self.fixtures is not None:
            # Include the query in the key. Offline tests exercise the same API calls.
            key = sha256(endpoint.encode()).hexdigest()
            try:
                return (self.fixtures / key).read_text(encoding="utf-8-sig")
            except OSError as exc:
                raise EvidenceError(f"fixture unavailable for GET {endpoint}") from exc

        args = ["gh", "api", "--method", "GET"]
        if pages:
            args.extend(("--paginate", "--slurp"))
        args.append(f"{REPO}/{endpoint}")
        try:
            result = subprocess.run(args, check=True, capture_output=True, timeout=120)
        except (OSError, subprocess.SubprocessError) as exc:
            # Do not echo raw HTTP responses or authentication details.
            raise EvidenceError(f"GET {endpoint} unavailable") from exc
        return result.stdout.decode("utf-8-sig")

    def data(self, endpoint, *, pages=False):
        try:
            return json.loads(self.get(endpoint, pages=pages))
        except (ValueError, UnicodeError) as exc:
            raise EvidenceError(f"invalid JSON from GET {endpoint}") from exc


def lines(log):
    return [TIMESTAMP.sub("", ANSI.sub("", line)).strip()
            for line in log.lstrip("\ufeff").splitlines()]


def checkout_sha(name, log):
    records = lines(log)
    if name == "windows":
        matches = {m[1] for line in records if (m := WINDOWS_SHA.fullmatch(line))}
    else:
        matches = {following for line, following in zip(records, records[1:])
                   if GIT_LOG.fullmatch(line) and re.fullmatch(SHA, following)}
    if len(matches) != 1:
        raise EvidenceError(f"{name} checkout step has {len(matches)} distinct SHAs")
    return matches.pop()


def successful_step(job, matches):
    steps = [step for step in job.get("steps") or [] if matches(step.get("name", ""))]
    if len(steps) != 1 or steps[0].get("conclusion") != "success":
        raise EvidenceError(f"{job['name']} has no unique successful matching step")
    return steps[0]["number"]


def step_log(api, job, step):
    job_id, number = int(job["id"]), int(step)
    return api.get(f"actions/jobs/{job_id}/steps/{number}/logs")


def intentional_unrelated_label_skip(api, jobs, run):
    # A skipped router alone is insufficient. Require a successful completed run
    # and a successful cadence step whose event environment identifies the label.
    if run.get("status") != "completed" or run.get("conclusion") != "success":
        return False
    cadence = jobs.get("phase-cadence")
    if not cadence or cadence.get("conclusion") != "success":
        return False
    step = successful_step(cadence, lambda name: name == "Decide whether full validation is due")
    records = lines(step_log(api, cadence, step))
    actions = [line.partition(": ")[2] for line in records if line.startswith("PR_ACTION: ")]
    labels = [line.partition(": ")[2] for line in records if line.startswith("CHANGED_LABEL: ")]
    return (actions in (["labeled"], ["unlabeled"])
            and len(labels) == 1 and labels[0] not in ("", LABEL))


def current_pr(api, number):
    return api.data(f"pulls/{number}")


def pins(pr):
    head, base = pr["head"]["sha"], pr["base"]["sha"]
    if not re.fullmatch(SHA, head) or not re.fullmatch(SHA, base):
        raise EvidenceError("invalid live head or base SHA")
    return head, base


def eligibility(pr):
    if pr["state"] != "open":
        raise EvidenceError("PR is not open")
    head_repo, base_repo = pr["head"].get("repo"), pr["base"].get("repo")
    if not head_repo or not base_repo or not head_repo.get("id") or head_repo["id"] != base_repo.get("id"):
        raise EvidenceError("PR is not same-repository")
    if LABEL not in {label["name"] for label in pr["labels"]}:
        raise EvidenceError(f"live PR lacks {LABEL}")


def commit_parents(api, tested, head, base):
    commit = api.data(f"commits/{tested}")
    parents = [item["sha"] for item in commit["parents"]]
    if head == base or commit["sha"] != tested or len(parents) != 2 or set(parents) != {head, base}:
        raise EvidenceError(f"{tested} parents {', '.join(parents)} do not match pinned base and head")
    return parents


def candidate_runs(api, head):
    query = urlencode({"event": "pull_request", "head_sha": head, "per_page": 100})
    pages = api.data(f"actions/runs?{query}", pages=True)
    candidates = [run for page in pages for run in page["workflow_runs"]
                  if run.get("path") == WORKFLOW and run.get("event") == "pull_request"
                  and run.get("head_sha") == head]
    return sorted(candidates, key=lambda run: (run["created_at"], run["id"]), reverse=True)


def association_route(run, number, head, head_ref):
    if run.get("head_branch") != head_ref:
        raise EvidenceError("run head_branch does not match the PR head ref")
    linked = run.get("pull_requests")
    if not isinstance(linked, list):
        raise EvidenceError("run pull_requests is missing or malformed")
    if not linked:
        return "CHECKOUT-PROOF"
    if any(pr.get("number") == number and (pr.get("head") or {}).get("sha") == head for pr in linked):
        return "LISTED"
    raise EvidenceError("run pull_requests contradict the requested PR or head")


def check_merge_ref(name, log, number):
    refs = {match for line in lines(log) for match in MERGE_REF.findall(line)}
    if refs != {str(number)}:
        found = ", ".join(f"pull/{ref}/merge" for ref in sorted(refs)) or "none"
        raise EvidenceError(f"{name} checkout expected only pull/{number}/merge, found {found}")


@dataclass
class Receipt:
    number: int
    head: str = "unknown"
    base: str = "unknown"
    tested: str = "unknown"
    run: str = "unknown"
    attempt: str = "unknown"
    association: str = ""
    association_proven: bool = False
    jobs: dict = field(default_factory=dict)
    checkouts: dict = field(default_factory=dict)
    owner: bool = False
    owner_required: bool = True
    owner_error: str = ""
    error: str = ""

    def print(self):
        print(f"PR {self.number}")
        print(f"Head {self.head}")
        print(f"Base {self.base}")
        print(f"Tested commit {self.tested}")
        print(f"Run {self.run} attempt {self.attempt}")
        proof = "PROVEN" if self.association_proven else "UNPROVEN"
        route = f" via {self.association}" if self.association else ""
        print(f"Run association {proof}{route}")
        for name in JOBS:
            job = self.jobs.get(name, {})
            print(f"{name}: {job.get('conclusion') or job.get('status') or 'missing'}"
                  f" | runner {job.get('runner_name') or 'unassigned'}"
                  f" | labels {', '.join(job.get('labels') or []) or 'none'}"
                  f" | checkout {self.checkouts.get(name, 'unverified')}")
        print(f"Evaluated UTC {datetime.now(timezone.utc).isoformat(timespec='seconds')}")
        print(f"CI VERDICT {'FAIL' if self.error else 'PASS'}")
        if self.error:
            print(self.error)
        found = "FOUND" if self.owner else "NOT FOUND"
        required = "required" if self.owner_required else "optional"
        print(f"OWNER REVIEW {found} ({required})")
        if self.owner_error:
            print(self.owner_error)


def owner_review(api, pr, receipt):
    number = receipt.number
    # Cross-check the file count so API truncation cannot hide a workflow edit.
    files = [item for page in api.data(f"pulls/{number}/files?per_page=100", pages=True)
             for item in page]
    if len(files) != pr["changed_files"]:
        raise EvidenceError("PR file list incomplete. Owner review requirement could not be established.")
    receipt.owner_required = any(item.get(key, "").startswith(".github/")
                                 for item in files for key in ("filename", "previous_filename"))
    expected = f"stage-r-owner-review: approved head {receipt.head} base {receipt.base}"
    comments = api.data(f"issues/{number}/comments?per_page=100", pages=True)
    receipt.owner = any((comment.get("user") or {}).get("login") == "abouzoubaa"
                        and comment.get("body") == expected
                        for page in comments for comment in page)


def verify_ci(api, pr, receipt, pinned):
    # A closed PR can show historical association evidence in ordinary mode.
    # It still fails eligibility below. Pre-merge mode checks eligibility first.
    if pinned or pr["state"] != "closed":
        eligibility(pr)
    head, base = receipt.head, receipt.base
    if pinned and tuple(pinned) != (head, base):
        raise EvidenceError("pre-merge head or base drift")
    for run in candidate_runs(api, head):
        run_id, attempt = int(run["id"]), int(run["run_attempt"])
        receipt.run, receipt.attempt = run_id, attempt
        receipt.association = association_route(run, receipt.number, head, pr["head"]["ref"])
        receipt.association_proven = receipt.association == "LISTED"
        pages = api.data(f"actions/runs/{run_id}/attempts/{attempt}/jobs?per_page=100", pages=True)
        jobs = {}
        for page in pages:
            for job in page["jobs"]:
                name = job["name"]
                if name not in (*JOBS, "source-routing", "phase-cadence"):
                    continue
                if name in jobs or job.get("run_attempt") != attempt or job.get("run_id") != run_id:
                    raise EvidenceError(f"ambiguous or mismatched attempt for {name}")
                jobs[name] = job
        receipt.jobs = jobs
        route = jobs.get("source-routing", {})
        if route.get("conclusion") == "skipped" and intentional_unrelated_label_skip(api, jobs, run):
            receipt.association = ""
            receipt.association_proven = False
            continue
        if (run.get("status") != "completed" or run.get("conclusion") != "success"
                or route.get("status") != "completed" or route.get("conclusion") != "success"):
            raise EvidenceError("newest eligible run or source-routing did not succeed")
        tested_shas = set()
        for name in JOBS:
            job = jobs.get(name, {})
            if job.get("status") != "completed" or job.get("conclusion") != "success":
                raise EvidenceError(f"{name} did not complete successfully")
            matcher = CHECKOUT.fullmatch if name != "windows" else lambda step: step == MATERIALIZE
            log = step_log(api, job, successful_step(job, matcher))
            if receipt.association == "CHECKOUT-PROOF" and name != "windows":
                check_merge_ref(name, log, receipt.number)
            checkout = checkout_sha(name, log)
            receipt.checkouts[name] = checkout
            tested_shas.add(checkout)
        if len(tested_shas) != 1:
            raise EvidenceError("jobs checked out different commits")
        receipt.tested = tested_shas.pop()
        commit_parents(api, receipt.tested, head, base)
        receipt.association_proven = True
        eligibility(pr)
        live = current_pr(api, receipt.number)
        eligibility(live)
        if pins(live) != (head, base) or live["head"]["ref"] != pr["head"]["ref"]:
            raise EvidenceError("live PR pins moved during verification")
        return
    raise EvidenceError("no matching full PR run")


DATA_ERRORS = (EvidenceError, KeyError, TypeError, ValueError, AttributeError)


def evaluate(api, number, pinned=None):
    receipt = Receipt(number)
    try:
        pr = current_pr(api, number)
        receipt.head, receipt.base = pins(pr)
    except DATA_ERRORS as exc:
        receipt.error = f"PR evidence error: {exc}"
        return receipt
    try:
        owner_review(api, pr, receipt)
    except DATA_ERRORS as exc:
        receipt.owner_error = f"Owner review evidence error: {exc}"
    try:
        verify_ci(api, pr, receipt, pinned)
    except DATA_ERRORS as exc:
        receipt.error = f"CI evidence error: {exc}"
    return receipt


def sha_arg(value):
    if not re.fullmatch(SHA, value):
        raise argparse.ArgumentTypeError("expected a lowercase 40-character Git SHA")
    return value


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pr", type=int, nargs="?")
    parser.add_argument("--fixtures", type=Path)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--pre-merge", nargs=2, type=sha_arg, metavar=("HEAD", "BASE"))
    mode.add_argument("--post-merge", nargs=3, type=sha_arg, metavar=("MERGE", "HEAD", "BASE"))
    args = parser.parse_args()
    api = GitHub(args.fixtures)
    if args.post_merge:
        if args.pr is not None:
            parser.error("--post-merge takes only the three commit SHAs")
        tested, head, base = args.post_merge
        print(f"Evaluated UTC {datetime.now(timezone.utc).isoformat(timespec='seconds')}")
        try:
            parents = commit_parents(api, tested, head, base)
        except DATA_ERRORS as exc:
            print(f"POST-MERGE FAIL | {tested} | {exc}")
            return 1
        print(f"POST-MERGE PASS | {tested} | parents {', '.join(parents)}")
        return 0
    if args.pr is None or args.pr < 1:
        parser.error("a positive PR number is required")
    receipt = evaluate(api, args.pr, args.pre_merge)
    receipt.print()
    return int(bool(receipt.error or (receipt.owner_required and not receipt.owner)))


if __name__ == "__main__":
    raise SystemExit(main())
