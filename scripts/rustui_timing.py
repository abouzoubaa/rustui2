"""Reconstruct observed ticket intervals from Codex events and same-attempt CI jobs."""
from collections import defaultdict
from datetime import datetime
import hashlib
import json


def covered(intervals):
    total = 0
    end = 0
    for start, stop in sorted(intervals):
        if stop < start:
            raise ValueError("reversed timing interval")
        total += max(0, stop - max(start, end))
        end = max(end, stop)
    return total


def timeline(path):
    intervals = defaultdict(list)
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for line in stream:
            digest.update(line)
            event = json.loads(line)
            row = event.get("payload", {})
            if event["type"] != "event_msg" or row.get("type") != "item_completed":
                continue
            start, end = row.get("started_at_ms"), row.get("completed_at_ms")
            if start is None or end is None:
                continue
            item = row["item"]
            intervals[item["type"]].append((start, end))
    all_times = [pair for pairs in intervals.values() for pair in pairs]
    if not all_times:
        raise ValueError("no completed event intervals")
    span = max(end for _, end in all_times) - min(start for start, _ in all_times)
    return {"path": str(path), "sha256": digest.hexdigest(), "span_ms": span,
            "unattributed_ms": span - covered(all_times),
            "observed_ms_by_kind": {kind: covered(pairs) for kind, pairs in intervals.items()}}


def ci_times(jobs, head, attempt):
    chosen = {}
    runs = set()
    for job in jobs:
        name = job["name"]
        if name not in ("source", "linux", "windows") or job["run_attempt"] != attempt:
            continue
        if job["head_sha"] != head or name in chosen or job["status"] != "completed":
            raise ValueError(f"mixed, duplicate or incomplete CI job: {name}")
        runs.add(job["run_id"])
        chosen[name] = job
    if len(chosen) != 3 or len(runs) != 1:
        raise ValueError("expected three completed platform jobs from one run")
    starts = [datetime.fromisoformat(j["started_at"]) for j in chosen.values()]
    ends = [datetime.fromisoformat(j["completed_at"]) for j in chosen.values()]
    return {"run_id": runs.pop(), "attempt": attempt, "head": head,
            "critical_span_s": (max(ends) - min(starts)).total_seconds(),
            "jobs": {name: {"id": j["id"], "conclusion": j["conclusion"],
                            "wall_s": (datetime.fromisoformat(j["completed_at"]) -
                                       datetime.fromisoformat(j["started_at"])).total_seconds()}
                     for name, j in chosen.items()}}


def receipt(args):
    result = {"schema": 1, "ci": ci_times(json.loads(args.jobs.read_bytes())["jobs"],
                                           args.head, args.attempt),
              "sessions": [timeline(path) for path in args.session]}
    with args.output.open("x") as target:
        json.dump(result, target, indent=2)
        target.write("\n")
