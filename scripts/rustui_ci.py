"""Read-only, exact-head GitHub Actions and review snapshots for RustUI2."""

from datetime import datetime, timezone
import json
import re
import subprocess
import time

REPO = "abouzoubaa/rustui2"
WORKFLOW = ".github/workflows/ci.yml"
EXPECTED_JOBS = ("source", "linux", "windows", "macos-and-web-builds", "native-mvp-smoke")


def disposition(record):
    status, conclusion = record["status"], record["conclusion"]
    if status in ("queued", "in_progress", "requested", "waiting", "pending"):
        return "pending" if conclusion is None else "error"
    if status != "completed" or conclusion is None:
        return "error"
    return {
        "success": "success", "skipped": "skipped", "cancelled": "cancelled",
        "failure": "failure", "timed_out": "timed_out", "action_required": "action_required",
        "neutral": "neutral", "stale": "stale", "startup_failure": "error",
    }.get(conclusion, "error")


def gh(*args, deadline=None):
    remaining = 30 if deadline is None else min(30, deadline - time.monotonic())
    if remaining <= 0:
        raise TimeoutError("CI watch deadline reached")
    response = subprocess.check_output(["gh", "api", *args], text=True, timeout=remaining)
    return json.loads(response)


def collect(endpoint, field=None, deadline=None):
    separator = "&" if "?" in endpoint else "?"
    pages = gh(f"{endpoint}{separator}per_page=100", "--paginate", "--slurp", deadline=deadline)
    return [record for page in pages for record in (page[field] if field else page)]


def exact_run(run, pr):
    return (
        run["event"] == "pull_request"
        and run["head_sha"] == pr["head"]["sha"]
        and run["head_branch"] == pr["head"]["ref"]
        and any(
            link["number"] == pr["number"]
            and link["base"]["ref"] == pr["base"]["ref"]
            and link["base"]["repo"]["id"] == pr["base"]["repo"]["id"]
            and link["head"]["ref"] == pr["head"]["ref"]
            and link["head"]["repo"]["id"] == pr["head"]["repo"]["id"]
            and link["head"]["sha"] == pr["head"]["sha"]
            for link in run["pull_requests"]
        )
    )


def project(record, fields):
    return {field: record[field] for field in fields.split()}


def review_threads(number, deadline):
    query = """
        query($owner:String!, $repository:String!, $number:Int!, $cursor:String) {
          repository(owner:$owner, name:$repository) {
            pullRequest(number:$number) {
              reviewThreads(first:100, after:$cursor) {
                nodes { id isResolved isOutdated }
                pageInfo { hasNextPage endCursor }
              }
            }
          }
        }
    """
    owner, repo = REPO.split("/")
    cursor = []
    threads = []
    while True:
        response = gh("graphql", "-f", f"query={query}", "-F", f"number={number}",
                      "-f", f"owner={owner}", "-f", f"repository={repo}", *cursor,
                      deadline=deadline)
        page = response["data"]["repository"]["pullRequest"]["reviewThreads"]
        threads.extend(page["nodes"])
        if not page["pageInfo"]["hasNextPage"]:
            return threads
        cursor = ["-f", f"cursor={page['pageInfo']['endCursor']}"]


def snapshot(report, number, head, deadline=None):
    root = f"repos/{REPO}"
    endpoint = f"{root}/pulls/{number}"
    pr = gh(endpoint, deadline=deadline)
    report["pull_request"] = {
        **project(pr, "number html_url draft state"),
        "base": project(pr["base"], "ref sha"), "head": project(pr["head"], "ref sha"),
    }
    if pr["head"]["sha"] != head:
        report.update(ci_state="head_changed", review_state="unverified")
        return

    runs = collect(f"{root}/actions/runs?event=pull_request&head_sha={head}",
                   "workflow_runs", deadline)
    matched = [run for run in runs if exact_run(run, pr)]
    report["unmatched_run_ids"] = [run["id"] for run in runs if run not in matched]
    latest = {}
    for run in sorted(matched, key=lambda run: run["run_number"]):
        latest[run["workflow_id"]] = run
    report["workflow_history"] = [
        project(run, "id workflow_id path run_number run_attempt status conclusion check_suite_id html_url")
        for run in matched
    ]
    report["workflows"] = workflows = []
    for run in latest.values():
        workflow = project(run, "id workflow_id path run_attempt status conclusion check_suite_id html_url")
        workflow["state"] = disposition(run)
        workflow["base_at_registration"] = [
            link["base"]["sha"] for link in run["pull_requests"] if link["number"] == number
        ]
        run_path = f"{root}/actions/runs/{run['id']}"
        endpoint_jobs = (f"{run_path}/attempts/1/jobs" if run["run_attempt"] == 1
                         else f"{run_path}/jobs?filter=all")
        history = collect(endpoint_jobs, "jobs", deadline)
        jobs = [job for job in history if job["head_sha"] == head
                and 1 <= job["run_attempt"] <= run["run_attempt"]]
        last_attempt = {}
        for job in jobs:
            last_attempt[job["name"]] = max(last_attempt.get(job["name"], 0), job["run_attempt"])
        workflow["jobs"] = [
            {**project(job, "id name head_sha run_attempt status conclusion html_url"),
             "state": disposition(job)}
            for job in jobs if job["run_attempt"] == last_attempt[job["name"]]
        ]
        if run["path"] == WORKFLOW:
            workflow["missing_jobs"] = sorted(set(EXPECTED_JOBS) - {job["name"] for job in workflow["jobs"]})
        workflows.append(workflow)

    suites = {workflow["check_suite_id"] for workflow in workflows}
    checks = collect(f"{root}/commits/{head}/check-runs?filter=latest", "check_runs", deadline)
    report["other_head_checks"] = [
        {**project(check, "id name head_sha status conclusion html_url"), "state": disposition(check)}
        for check in checks if check["head_sha"] == head and check["check_suite"]["id"] not in suites
    ]
    states = {workflow["state"] for workflow in workflows}
    states.update(job["state"] for workflow in workflows for job in workflow["jobs"])
    states.update(check["state"] for check in report["other_head_checks"])
    if not any(workflow["path"] == WORKFLOW for workflow in workflows):
        states.add("missing")
    for workflow in workflows:
        if workflow.get("missing_jobs") and workflow["state"] != "pending":
            states.add("missing")
        if pr["base"]["sha"] not in workflow["base_at_registration"]:
            states.add("base_changed")
    report["ci_states"] = sorted(states)
    if states == {"success"}:
        report["ci_state"] = "success"
    elif "pending" in states:
        report["ci_state"] = "pending"
    elif states == {"missing"}:
        report["ci_state"] = "missing"
    else:
        report["ci_state"] = "blocked"

    try:
        reviews = collect(f"{endpoint}/reviews", deadline=deadline)
        report["exact_head_reviews"] = [
            project(review, "id state commit_id submitted_at html_url") | {"login": review["user"]["login"]}
            for review in reviews if review["commit_id"] == head
        ]
        report["requested_reviewers"] = [reviewer["login"] for reviewer in pr["requested_reviewers"]]
        report["review_threads"] = review_threads(number, deadline)
        report["review_state"] = (
            "threads_unresolved" if any(not thread["isResolved"] for thread in report["review_threads"])
            else "exact_head_review_recorded" if report["exact_head_reviews"] else "missing_exact_head_review"
        )
    except (subprocess.SubprocessError, TimeoutError, OSError, ValueError, KeyError, TypeError) as error:
        report.update(review_state="error", review_error=str(error))
    current = gh(endpoint, deadline=deadline)
    if any(current[side]["sha"] != pr[side]["sha"] for side in ("head", "base")):
        report.update(ci_state="refs_changed", review_state="unverified")


def watch(report, deadline):
    pending = [run for run in report["workflows"] if run["state"] == "pending"]
    while pending:
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError("CI watch deadline reached")
        time.sleep(min(30, remaining))
        active = []
        for run in pending:
            current = gh(f"repos/{REPO}/actions/runs/{run['id']}", deadline=deadline)
            if disposition(current) == "pending":
                active.append(run)
        pending = active


def local_receipt(path, head):
    if path is None:
        return None
    receipt = json.loads(path.read_text())
    if not isinstance(receipt, dict) or receipt.get("head_sha") != head:
        raise ValueError(f"local evidence must name the requested head_sha: {path}")
    return receipt


def register(args):
    if not re.fullmatch(r"[0-9a-f]{40}", args.head):
        raise ValueError("--head must be the full lowercase PR head SHA")
    deadline = None
    if args.command == "ci-wait":
        if not args.merge_dependent or not 1 <= args.timeout <= 600:
            raise ValueError("ci-wait requires --merge-dependent and a timeout of 1 to 600 seconds")
        deadline = time.monotonic() + args.timeout
    report = {
        "repository": REPO, "requested_head": args.head, "requested_pr": args.pr,
        "captured_utc": datetime.now(timezone.utc).isoformat(),
        "local_acceptance": local_receipt(args.local_acceptance, args.head),
        "local_performance": local_receipt(args.local_performance, args.head),
    }
    try:
        snapshot(report, args.pr, args.head, deadline)
        if (deadline is not None and report["ci_state"] == "pending"
                and not report["pull_request"]["draft"]
                and any(run["state"] == "pending" for run in report["workflows"])):
            watch(report, deadline)
            snapshot(report, args.pr, args.head, deadline)
    except (subprocess.SubprocessError, TimeoutError, OSError, ValueError, KeyError, TypeError) as error:
        report["snapshot_error"] = str(error)
        report["ci_state"] = "watch_expired" if deadline and time.monotonic() >= deadline else "error"
    receipt = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        with args.output.open("x") as stream:
            stream.write(receipt)
    print(receipt, end="")
    if (report["ci_state"] in ("error", "head_changed", "refs_changed", "watch_expired")
            or report.get("review_state") == "error"):
        return 1
    return 1 if deadline is not None and report["ci_state"] != "success" else 0
