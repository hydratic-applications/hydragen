"""The maintained test entry point must never turn missing discovery into green."""

from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
RUNNER = ROOT / "scripts/run_compatibility_tests.py"


class CheckedDiscovery(unittest.TestCase):
    def run_local_suite(self, source=None):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            if source is not None:
                (directory / "test_local.py").write_text(source, encoding="utf-8")
            return subprocess.run(
                [sys.executable, str(RUNNER), "--start-directory", str(directory)],
                cwd=ROOT, capture_output=True, text=True, timeout=10,
            )

    def test_empty_directory_is_an_error(self):
        result = self.run_local_suite()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("discovery found no tests", result.stderr)

    def test_ordinary_passing_test_succeeds_without_fixed_count(self):
        result = self.run_local_suite(
            "import unittest\nclass Local(unittest.TestCase):\n"
            "    def test_pass(self): self.assertEqual(1, 1)\n"
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("OK", result.stderr)

    def test_ordinary_failing_test_remains_an_error(self):
        result = self.run_local_suite(
            "import unittest\nclass Local(unittest.TestCase):\n"
            "    def test_fail(self): self.assertEqual(1, 2)\n"
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("FAILED (failures=1)", result.stderr)

    def test_import_failure_remains_an_error(self):
        result = self.run_local_suite("raise RuntimeError('local import failure')\n")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("local import failure", result.stderr)


if __name__ == "__main__":
    unittest.main()
