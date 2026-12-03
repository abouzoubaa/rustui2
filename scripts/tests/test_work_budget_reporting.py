import contextlib
import io
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import check_work_budgets as budgets


class WorkBudgetReportingTests(unittest.TestCase):
    def test_failed_sample_does_not_hide_another_workload_or_its_negative_control(self):
        errors = io.StringIO()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "perf").mkdir()
            (root / "perf/budgets.toml").write_text("[first]\nframes = 1\n[second]\nframes = 1\n")
            samples = [RuntimeError("first assertion"), {"frames": 2}, {"frames": 3}, {"frames": 1}]
            with (
                patch.object(budgets, "ROOT", root),
                patch.object(budgets, "WORKLOADS", {"first": (1, "frames"), "second": (1, "frames")}),
                patch.object(budgets, "capture", side_effect=samples) as capture,
                patch.object(sys, "argv", ["check_work_budgets.py", "unused-test-binary"]),
                contextlib.redirect_stdout(io.StringIO()),
                contextlib.redirect_stderr(errors),
            ):
                self.assertEqual(budgets.main(), 1)
        self.assertEqual([(call.args[1], call.kwargs["extra"]) for call in capture.call_args_list],
                         [("first", False), ("first", True), ("second", False), ("second", True)])
        self.assertIn("first workload failed: first assertion", errors.getvalue())
        self.assertIn("second: frames, budget 1, measured 3", errors.getvalue())
        self.assertIn("second: an additional scripted operation bypassed the work budget", errors.getvalue())
