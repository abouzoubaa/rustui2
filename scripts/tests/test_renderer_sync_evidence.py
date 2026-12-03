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
