"""Mirror test for the local cadence change. GitHub evaluation needs live proof."""

import os
from pathlib import Path
import re
import subprocess
import tempfile
import textwrap
import unittest


WORKFLOW = Path(__file__).resolve().parents[2] / ".github/workflows/ci.yml"
FOUNDATION = "r-latest-foundation"
LABEL = "stage-r-phase-close"
CHECK = "validation"
ISOLATED = "12345"
# name, event, target, source, same repo, action, changed label, has label, full, group suffix
CASES = (
    ("foundation push", "push", "", FOUNDATION, True, "", "", False, True, CHECK),
    ("main push", "push", "", "main", True, "", "", False, True, CHECK),
    ("manual qualification", "workflow_dispatch", "", FOUNDATION, True, "", "", False, True, CHECK),
    ("unlabelled foundation open", "pull_request", FOUNDATION, "topic", True, "opened", "", False, False, CHECK),
    ("labelled foundation open", "pull_request", FOUNDATION, "topic", True, "opened", "", True, True, CHECK),
    ("labelled foundation synchronize", "pull_request", FOUNDATION, "topic", True, "synchronize", "", True, True, CHECK),
    ("unlabelled foundation synchronize", "pull_request", FOUNDATION, "topic", True, "synchronize", "", False, False, CHECK),
    ("labelled foundation reopen", "pull_request", FOUNDATION, "topic", True, "reopened", "", True, True, CHECK),
    ("phase label added", "pull_request", FOUNDATION, "topic", True, "labeled", LABEL, True, True, CHECK),
    ("phase label removed", "pull_request", FOUNDATION, "topic", True, "unlabeled", LABEL, False, False, CHECK),
    ("unrelated label added", "pull_request", FOUNDATION, "topic", True, "labeled", "other", True, False, ISOLATED),
    ("unrelated label removed", "pull_request", FOUNDATION, "topic", True, "unlabeled", "other", True, False, ISOLATED),
    ("labelled foundation fork", "pull_request", FOUNDATION, "topic", False, "opened", "", True, False, CHECK),
    ("rolling main PR unlabelled", "pull_request", "main", FOUNDATION, True, "opened", "", False, False, CHECK),
    ("rolling main PR opts in", "pull_request", "main", FOUNDATION, True, "labeled", LABEL, True, True, CHECK),
)

# Deliberately literal. If the workflow expression changes, revisit the mirror and the table.
GROUP = """
rustui-${{ github.workflow }}-${{ github.ref }}-${{
  (github.event.action == 'labeled' || github.event.action == 'unlabeled') &&
  (github.event.label.name != 'stage-r-phase-close' ||
    (github.base_ref != 'r-latest-foundation' &&
      !(github.base_ref == 'main' && github.head_ref == 'r-latest-foundation' &&
        github.event.pull_request.head.repo.id == github.event.repository.id))) &&
  github.run_id || 'validation' }}
"""


def mirror_group(target, source, same_repo, action, changed):
    stage_r = target == FOUNDATION or (target == "main" and source == FOUNDATION and same_repo)
    if action in ("labeled", "unlabeled") and (changed != LABEL or not stage_r):
        return ISOLATED
    return CHECK


class CadenceTests(unittest.TestCase):
    def test_shared_routing_and_group_cases(self):
        workflow = WORKFLOW.read_text()
        group = re.search(r"^  group: >-\n((?:    .*\n)+)", workflow, re.M)[1]
        self.assertEqual(group.split(), GROUP.split())
        self.assertIn("  cancel-in-progress: true", workflow)
        cadence = workflow.split("  phase-cadence:\n", 1)[1].split("  source-routing:\n", 1)[0]
        body = textwrap.dedent(cadence.split("        run: |\n", 1)[1])
        for name, event, base, head, same_repo, action, changed, labelled, full, suffix in CASES:
            with self.subTest(name=name), tempfile.TemporaryDirectory() as directory:
                result_path = Path(directory) / "output"
                subprocess.run(["bash", "-e", "-c", body], check=True, capture_output=True,
                               env={**os.environ, "GITHUB_EVENT_NAME": event, "GITHUB_BASE_REF": base,
                                    "GITHUB_HEAD_REF": head, "GITHUB_REPOSITORY_ID": "1",
                                    "PR_HEAD_REPO_ID": "1" if same_repo else "2", "PR_ACTION": action,
                                    "CHANGED_LABEL": changed, "PHASE_CLOSE_LABEL": str(labelled).lower(),
                                    "GITHUB_OUTPUT": str(result_path)})
                actual = result_path.read_text().strip()
                expected = f"full={str(full).lower()}"
                group_suffix = mirror_group(base, head, same_repo, action, changed)
                sample_ref = "refs/pull/41/merge" if event == "pull_request" else f"refs/heads/{head}"
                prefix = f"rustui-RustUI checks-{sample_ref}-"
                self.assertEqual(actual, expected)
                self.assertEqual(prefix + group_suffix, prefix + suffix)
                print(f"{name} | {expected}, {suffix} | {actual}, {group_suffix}")


if __name__ == "__main__":
    unittest.main()
