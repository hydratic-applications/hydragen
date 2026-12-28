#!/usr/bin/env python3
"""Run local compatibility helper tests, refusing empty discovery."""

import argparse
from pathlib import Path
import sys
import unittest


ROOT = Path(__file__).resolve().parents[1]


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--start-directory", type=Path, default=ROOT / "tests/compatibility",
        help="trusted local unittest directory (default: repository compatibility tests)",
    )
    args = parser.parse_args(argv)
    try:
        suite = unittest.TestLoader().discover(str(args.start_directory))
    except (ImportError, OSError) as error:
        print(f"Compatibility helper discovery failed: {error}", file=sys.stderr)
        return 1
    if suite.countTestCases() == 0:
        print(
            f"Compatibility helper discovery found no tests in {args.start_directory}.",
            file=sys.stderr,
        )
        return 1
    return 0 if unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())
