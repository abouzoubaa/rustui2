from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from check_platform_dependency_graphs import ZED_ENGINES, check_graph


class PlatformDependencyGraphTests(unittest.TestCase):
    def setUp(self):
        self.fast = f"gpui-fast v0.1.20 ({ROOT / 'crates/rustui-gpui-fast'})"

    def test_allows_fast_and_shared_helpers(self):
        output = f"{self.fast}\n\n{self.fast} (*)\ngpui-pre-http-client v0.3.15\ngpui-pre-derive-refineable v0.3.15"
        self.assertEqual(check_graph(output, ROOT), (3, []))

    def test_rejects_original_engine_and_its_platform_crates(self):
        for engine in ZED_ENGINES:
            with self.subTest(engine=engine):
                _, errors = check_graph(f"{self.fast}\n{engine} v0.3.15", ROOT)
                self.assertEqual(errors, [f"Zed engine is reachable: {engine} v0.3.15"])

    def test_rejects_a_second_fast_version_and_an_archived_source(self):
        archived = ROOT / "archive/fake"
        _, errors = check_graph(f"{self.fast}\ngpui-fast v0.1.14\nfake v1.0.0 ({archived})", ROOT)
        self.assertEqual(len(errors), 2)
        self.assertIn("archived crate is reachable", errors[0])
        self.assertIn("expected the single owned gpui-fast", errors[1])
