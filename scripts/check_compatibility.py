#!/usr/bin/env python3
"""Offline assessment and semantic compatibility checks; never publishes."""

from __future__ import annotations

import argparse
from functools import partial
from pathlib import Path
import sys

from compatibility_corpus import corpus, retain, run_cases, select
from compatibility_support import (
    CheckError, GitObjects, Schemas, package_version, read_bytes, run_bounded, strict_json,
)

CORPUS = "tests/compatibility/corpus.json"
RECORDS = "changes/versioning"
POLICY = {"AGENTS.md", "docs/versioning.md", "docs/layer-compatibility.md"}


def relevant(path):
    return (
        path in POLICY or path in {"Cargo.toml", "Cargo.lock", "build.rs"}
        or path.startswith(("src/", "schemas/", "scripts/", "tests/compatibility/", ".github/workflows/tests.yml"))
    )


def records(paths, reader, schemas):
    if len(paths) > 512:
        raise CheckError("Assessment collection exceeds the 512-record review bound")
    result = {}
    for path in paths:
        if not path.endswith(".json"):
            raise CheckError(f"Unknown assessment asset: {path}")
        value = strict_json(reader(path))
        schemas.validate(value, "versioning-assessment")
        if path != f"{RECORDS}/{value['id']}.json":
            raise CheckError(f"Assessment filename/ID disagree: {path}")
        if value["id"] in result:
            raise CheckError(f"Duplicate assessment ID: {value['id']}")
        result[value["id"]] = value
    return result


def added_records(previous, current, *, protect=True):
    if protect:
        for identifier, value in previous.items():
            if current.get(identifier) != value:
                raise CheckError(f"Established assessment removed or altered: {identifier}")
    return [value for identifier, value in current.items() if identifier not in previous]


def require_assessment(changed, added):
    if any(relevant(path) for path in changed) and not added:
        raise CheckError("Relevant changes require a new changes/versioning/<id>.json assessment")


def impact_check(previous, target, changes):
    if target.compare(previous) <= 0:
        raise CheckError("Stable release target must advance beyond the previous stable version")
    if any(change["impact"] == "development" for change in changes):
        raise CheckError(
            "Stable-target history contains a development-only assessment; "
            "human decision required (no automatic correction mechanism)"
        )
    impacts = {"none": 0, "patch": 1, "minor": 2, "major": 3}
    strongest = max((impacts[change["impact"]] for change in changes), default=0)
    actual = (
        3 if target.core[0] != previous.core[0] else
        2 if target.core[1] != previous.core[1] else 1
    )
    if actual < strongest:
        raise CheckError("Release increment is weaker than accumulated assessment impact")
    if not changes:
        raise CheckError("Release has no new assessment records since the previous stable baseline")


def aggregate_history(head, baseline_commit, previous, current, schemas):
    """Conservative committed high-water impact, plus uncommitted candidate data.

    There is deliberately no correction/ignore mechanism. A deleted or lowered
    unreleased record remains in this evidence set at its strongest committed
    impact. Malformed historical data or changes to stable records require a
    human decision rather than silently reducing the release requirement.
    """
    rank = {"none": 0, "patch": 1, "minor": 2, "major": 3, "development": 4}
    high_water = {}
    observations = 0
    for commit in head.history_since(baseline_commit):
        snapshot = GitObjects(head.repo, commit)
        paths = snapshot.paths(RECORDS)
        observations += len(paths)
        if observations > 8192:
            raise CheckError("Stable history exceeds 8192 assessment observations; human decision required")
        snapshot_records = records(paths, snapshot.read, schemas)
        for record in added_records(previous, snapshot_records):
            old = high_water.get(record["id"])
            if old is None or rank[record["impact"]] > rank[old["impact"]]:
                high_water[record["id"]] = record
    for record in added_records(previous, current):
        old = high_water.get(record["id"])
        if old is None or rank[record["impact"]] > rank[old["impact"]]:
            high_water[record["id"]] = record
    return list(high_water.values())


def stable_evidence(version, target, mode, current_cases, current_records, baseline, schemas, runner, binary, *, history_changes=None):
    """Pure policy seam: tests may inject runner, production always runs binary."""
    if not target.stable:
        if mode == "release" and target.pre:
            raise CheckError("Release readiness requires a final version; use impact for prerelease planning")
        return "development checks (no historical development preservation)"
    final_package = schemas.version(".".join(version.core), True)
    if mode != "pr" and any(schemas.version(case["introduced"], True).compare(final_package) > 0 for case in current_cases):
        raise CheckError("Proposed stable corpus claims a contract introduced after the final package version")
    if baseline is None:
        if target.core != ("1", "0", "0"):
            raise CheckError("Stable context missing: supply --baseline-repo and --baseline-commit for the previous stable release")
        if mode == "impact":
            if not current_cases:
                raise CheckError("First-stable assessment requires a nonempty corpus")
            if not any(record["impact"] in ("none", "patch", "minor", "major") for record in current_records.values()):
                raise CheckError("First stable needs a stable contract assessment")
            return "first-stable impact planning only; final artifact not ready"
        if not any(record["impact"] in ("none", "patch", "minor", "major") for record in current_records.values()):
            raise CheckError("First stable needs a stable contract assessment")
        runner(select(current_cases, schemas, target), binary)
        return "first-stable contract checks"
    previous, previous_cases, previous_records = baseline
    if not previous.stable:
        raise CheckError("Previous stable baseline package must be a final version from 1.0.0")
    if not previous_cases:
        raise CheckError("Previous stable corpus is empty")
    if not previous_records:
        raise CheckError("Previous stable assessment directory is missing or empty")
    if any(schemas.version(case["introduced"], True).compare(previous) > 0 for case in previous_cases):
        raise CheckError("Previous stable corpus claims a contract introduced after its package version")
    changes = added_records(previous_records, current_records) if history_changes is None else history_changes
    if mode != "pr":
        impact_check(previous, target, changes)
    elif target.compare(previous) < 0:
        raise CheckError("Candidate version predates the supplied stable baseline")
    if target.core[0] == previous.core[0]:
        retain(previous_cases, current_cases)
    else:
        if not any(change["impact"] == "major" for change in changes):
            raise CheckError("Major transition requires an explicit major assessment")
        # Broader support claims are retained and tested, not discarded merely
        # because a major changed.
        applicable = [
            case for case in previous_cases
            if schemas.requirement(case["support"]).matches(target)
        ]
        retain(applicable, current_cases)
    if mode == "impact":
        select(current_cases, schemas, target)
        return "stable target impact planning only; final artifact not ready"
    selected = select(previous_cases, schemas, target) if target.core[0] == previous.core[0] else [
        case for case in previous_cases if schemas.requirement(case["support"]).matches(target)
    ]
    if selected:
        runner(selected, binary)
    runner(select(current_cases, schemas, target), binary)
    return "stable preservation checks"


def evaluate(args):
    root = Path(args.candidate_root).resolve()
    binary = Path(args.binary).resolve()
    schemas = Schemas(root)
    version = schemas.version(package_version(read_bytes(root / "Cargo.toml")))
    status, output, error = run_bounded([binary, "--version"], cwd=root)
    if status or output != f"{version.text}\n".encode("utf-8") or error:
        raise CheckError("Candidate package/executable identity mismatch (--version must match package.version exactly)")
    target = schemas.version(args.target_version, True) if args.target_version else version
    if args.mode != "impact" and target.text != version.text:
        raise CheckError("Full checks require the actual package/binary version, not a target override")
    if args.mode == "impact":
        if not args.target_version or not version.pre or version.core != target.core:
            raise CheckError("Impact mode requires a prerelease package/binary and its matching final --target-version")
    comparison = GitObjects(root, args.comparison_base, candidate_root=root)
    paths = sorted(path.relative_to(root).as_posix() for path in (root / RECORDS).rglob("*") if not path.is_dir())
    current = records(paths, lambda path: read_bytes(root / path), schemas)
    old = records(comparison.paths(RECORDS), comparison.read, schemas)
    # A PR comparison is not a stable promise: edits to unreleased records are
    # permitted, but cannot masquerade as a newly added assessment.
    added = added_records(old, current, protect=False)
    changed = comparison.git(
        "diff", "--no-ext-diff", "--no-textconv", "--ignore-submodules=all",
        "--name-only", "-z", args.comparison_base, "--",
    ).split(b"\0")
    changed += comparison.git("ls-files", "--others", "--exclude-standard", "-z").split(b"\0")
    require_assessment([path.decode() for path in changed if path], added)
    cases = corpus(read_bytes(root / CORPUS), schemas)
    # Current contracts always execute even during prerelease impact planning.
    runner = partial(run_cases, version=version)
    runner(select(cases, schemas, version), binary)
    if bool(args.baseline_repo) != bool(args.baseline_commit):
        raise CheckError("Supply both --baseline-repo and --baseline-commit")
    baseline = None
    history_changes = None
    if args.baseline_commit:
        evidence = GitObjects(args.baseline_repo, args.baseline_commit)
        baseline = (
            schemas.version(package_version(evidence.read("Cargo.toml"))),
            corpus(evidence.read(CORPUS), schemas),
            records(evidence.paths(RECORDS), evidence.read, schemas),
        )
        if not baseline[2]:
            raise CheckError("Previous stable assessment directory is missing or empty")
        # Baseline objects may be read from a separate supplied repository, but
        # release history must also be available locally and ancestral to HEAD.
        head_commit = comparison.git("rev-parse", "--verify", "HEAD").decode().strip()
        head = GitObjects(root, head_commit, candidate_root=root)
        history_changes = aggregate_history(head, args.baseline_commit, baseline[2], current, schemas)
    result = stable_evidence(
        version, target, args.mode, cases, current, baseline, schemas, runner, binary,
        history_changes=history_changes,
    )
    return f"Compatibility: {result}; candidate corpus and assessment checks passed. Publication is not gated by this check."


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mode", choices=("pr", "release", "impact"), default="pr")
    parser.add_argument("--candidate-root", default=".")
    parser.add_argument("--binary", required=True)
    parser.add_argument("--comparison-base", required=True, help="Trusted PR base SHA, push before SHA, or explicit manual comparison SHA")
    parser.add_argument("--baseline-repo", help="Repository containing independently supplied stable evidence objects")
    parser.add_argument("--baseline-commit", help="Full immutable previous-stable commit SHA, separate from comparison base")
    parser.add_argument("--target-version", help="Final version for prerelease impact planning, never a runtime override")
    try:
        print(evaluate(parser.parse_args()))
    except (CheckError, OSError, ValueError) as error:
        print(f"Compatibility check failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
