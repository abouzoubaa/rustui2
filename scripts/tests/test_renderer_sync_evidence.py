import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "perf"))
from renderer_sync_evidence import qualify


class RendererSyncTests(unittest.TestCase):
    def evaluate(self, sync=1, sync_at_display=1, callback=1, presentation=1.0084, last_refresh=1.025):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            log = root / "app.log"
            events = [dict(event="start", scene="scroll", width=1200, height=800, scale=2),
                      dict(event="end", scene="scroll", valid=True)]
            log.write_text("".join("RUSTUI_G0_LOG " + json.dumps(e) + "\n" for e in events))
            probe = root / "probe"
            probe.write_text(
                "display 1 1 4 2\ntimebase 1 1\n"
                "boundary 1000000000 1000000010 0 100 100 100\n"
                "boundary 1020000000 1020000010 0 200 200 200\n"
                f"refresh 0.999\nrefresh 1.0083\nrefresh 1.0166\nrefresh {last_refresh}\n"
                f"frame 1003000000 1 {sync} {sync_at_display} {callback} {presentation} 1 1.004 1.005\n"
                "frame 1011000000 2 1 1 1 1.0166 1 1.013 1.014\n")
            return qualify(probe, log, 1)

    def test_requires_live_sync_and_independent_display_frames(self):
        self.assertTrue(self.evaluate()["proven"])
        self.assertFalse(self.evaluate(sync=0)["proven"])
        self.assertFalse(self.evaluate(sync_at_display=0)["proven"])
        self.assertFalse(self.evaluate(callback=0)["proven"])
        self.assertFalse(self.evaluate(presentation=1.0124)["proven"])
        self.assertFalse(self.evaluate(last_refresh=1.019)["proven"])
        self.assertFalse(self.evaluate(presentation=0)["proven"])

    def gap_capture(self, shown, off_phase=False, disabled=False, off_phase_in_gap=False):
        # Omit one independent refresh at tick 10. All drawables are still delivered.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            times = [i / 120 for i in range(1, shown + 5) if i != 10]
            rows = [f"display 1 1 {len(times)} {shown}", "timebase 1 1",
                    f"boundary {int(1e9/120)} 0 0 0 0 0",
                    f"boundary {int(1e9*(shown+2)/120)} 0 0 0 0 0"]
            rows.extend(f"refresh {t:.9f}" for t in times)
            for i in range(2, shown + 2):
                t = i / 120
                stamp = t + (0.003 if off_phase and i == 20 else 0)
                if off_phase_in_gap and i == 10:
                    stamp += 0.003
                sync = int(not (disabled and i == 10))
                rows.append(f"frame {int(t*1e9)} {i} {sync} 1 1 {stamp:.9f} 1 1.0 1.1")
            (root / "probe").write_text("\n".join(rows))
            (root / "log").write_text('RUSTUI_G0_LOG {"event":"start","scene":"scroll","width":1200,"height":800,"scale":2}\n'
                                      'RUSTUI_G0_LOG {"event":"end","scene":"scroll","valid":true}\n')
            return qualify(root / "probe", root / "log", 1)

    def test_exactly_half_percent_observer_gap_passes(self):
        result = self.gap_capture(200)
        self.assertEqual((result["matched"], result["unobserved"], result["proven"]), (199, 1, True))

    def test_observed_violation_fails_even_with_small_gap(self):
        result = self.gap_capture(201, off_phase=True)
        self.assertEqual((result["observed_violations"], result["proven"]), (1, False))

    def test_disabled_sync_inside_gap_always_fails(self):
        self.assertFalse(self.gap_capture(201, disabled=True)["proven"])

    def test_more_than_half_percent_unobserved_fails(self):
        self.assertFalse(self.gap_capture(199)["proven"])


    def test_gap_does_not_excuse_off_phase_presentation(self):
        result = self.gap_capture(201, off_phase_in_gap=True)
        self.assertEqual((result["unobserved"], result["observed_violations"], result["proven"]),
                         (0, 1, False))
