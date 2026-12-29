"""Synthetic histories test stable enforcement now, without freezing 0.x."""

from __future__ import annotations

import argparse
import copy
import json
import os
from pathlib import Path
import subprocess
import selectors
import signal
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))

from check_compatibility import (  # noqa: E402
    added_records, evaluate, impact_check, records, relevant, require_assessment, stable_evidence,
)
from compatibility_corpus import corpus, execute_case, retain, run_cases, select  # noqa: E402
from compatibility_support import (  # noqa: E402
    CheckError, GitObjects, Schemas, increment, read_bytes, run_bounded, strict_json,
)


def assessment(identifier="change", impact="patch"):
    return {"id": identifier, "impact": impact, "rationale": "Reviewed effect", "contracts": ["init"], "evidence": ["tests/compatibility/"]}


class Checks(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schemas = Schemas(ROOT)
        cls.current = corpus(read_bytes(ROOT / "tests/compatibility/corpus.json"), cls.schemas)

    def version(self, text):
        return self.schemas.version(text)

    def case(self, identifier="original", introduced="1.0.0", support=">=1.0.0 <2.0.0"):
        value = copy.deepcopy(self.current[0])
        value.update(id=identifier, introduced=introduced, support=support)
        return value

    def policy(self, version, *, mode="release", target=None, cases=None, previous=None, changes=None):
        calls = []
        current_records = dict(previous[2]) if previous else {}
        current_records.update(changes if changes is not None else {"change": assessment()})
        result = stable_evidence(
            self.version(version), self.version(target or version), mode,
            cases if cases is not None else [self.case()],
            current_records,
            previous, self.schemas, lambda cases, binary: calls.extend(case["id"] for case in cases), "candidate",
        )
        return result, calls

    def baseline(self, version="1.0.0", cases=None, records=None):
        return (
            self.version(version), cases if cases is not None else [self.case()],
            records if records is not None else {"initial": assessment("initial", "minor")},
        )

    def test_schema_versions_and_requirements(self):
        for text in ["0.1.0", "1.0.0-rc.1+build.2", "2.10.0"]:
            self.version(text)
        for text in ["1", "v1.0.0", "01.0.0", "1.0.0\n", "1.0.0-01"]:
            with self.subTest(text=text), self.assertRaises(CheckError):
                self.version(text)
        for text in ["*", "^1.0.0", "1.0.0", ">=1.0.0\t<2.0.0", ">=1.0.0 <2.0.0 ", ">=1.0.0-rc.1 <2.0.0"]:
            with self.subTest(text=text), self.assertRaises(CheckError):
                self.schemas.requirement(text)
        for text in [">=2.0.0 <1.0.0", ">=1.0.0 <1.0.0"]:
            with self.assertRaises(CheckError):
                self.schemas.requirement(text)
        self.assertTrue(self.schemas.requirement(">=1.0.0   <2.0.0").matches(self.version("1.8.0")))

    def test_unbounded_numeric_components(self):
        huge = "9" * 5000
        left, right = self.version(f"{huge}.0.0"), self.version(f"1{('0' * 5000)}.0.0")
        self.assertLess(left.compare(right), 0)
        self.assertIn(increment(huge) + ".0.0", left.init_default())
        self.assertLess(self.version("1.0.0-rc.9").compare(self.version("1.0.0-rc.10")), 0)
        self.assertLess(self.version(f"1.0.0-{huge}").compare(self.version("1.0.0-a")), 0)

    def test_prerelease_matching_and_build_semantics(self):
        bounded = self.schemas.requirement(">=1.0.0 <2.0.0")
        self.assertFalse(bounded.matches(self.version("1.1.0-rc.1")))
        self.assertTrue(self.schemas.requirement("=1.0.0-rc.1+one").matches(self.version("1.0.0-rc.1+two")))
        self.assertFalse(self.schemas.requirement("=1.0.0-rc.1").matches(self.version("1.0.0")))
        prerelease_case = self.case("prerelease", "1.1.0", "=1.1.0-rc.1")
        self.assertEqual(select([prerelease_case, self.case()], self.schemas, self.version("1.1.0-rc.1")), [prerelease_case])

    def test_development_freedom_and_exact_activation(self):
        for version in ["0.99.0", "1.0.0-rc.1"]:
            mode = "pr" if "-" in version else "release"
            result, calls = self.policy(version, mode=mode, cases=[])
            self.assertIn("development", result)
            self.assertEqual(calls, [])
        self.assertIn("first-stable", self.policy("1.0.0")[0])
        with self.assertRaises(CheckError):
            self.policy("1.0.0", cases=[])
        with self.assertRaises(CheckError):
            self.policy("1.0.0", changes={"dev": assessment("dev", "development")})
        with self.assertRaises(CheckError):
            self.policy("1.0.1")

    def test_same_major_preserves_later_minor_features(self):
        cases = [self.case(), self.case("later", "1.4.0")]
        result, calls = self.policy("1.7.0", cases=cases, previous=self.baseline("1.4.0", cases))
        self.assertIn("stable preservation", result)
        self.assertEqual(calls, ["original", "later", "original", "later"])

    def test_tampered_expected_outcome_and_missing_cases(self):
        baseline = self.baseline()
        edited = self.case()
        edited["expect"]["documents"]["layer.json"]["name"] = "regression"
        for cases in [[], [edited]]:
            with self.subTest(cases=cases), self.assertRaises(CheckError):
                self.policy("1.0.1", cases=cases, previous=baseline)
        boolean = self.case()
        boolean["expect"]["documents"]["layer.json"]["extra"] = False
        integer = copy.deepcopy(boolean)
        integer["expect"]["documents"]["layer.json"]["extra"] = 0
        with self.assertRaises(CheckError):
            retain([boolean], [integer])

    def test_three_release_deletion_does_not_erase_protection(self):
        first = [self.case(), self.case("still-present")]
        second = [self.case("still-present")]
        # Release 1.1 still executes correctly, but deleting the original is
        # rejected before it can become the next trusted baseline.
        with self.assertRaisesRegex(CheckError, "removed or altered"):
            self.policy("1.1.0", cases=second, previous=self.baseline(cases=first))
        # A later 1.2 cannot erase that protection by editing its own copy.
        with self.assertRaisesRegex(CheckError, "removed or altered"):
            self.policy("1.2.0", cases=second, previous=self.baseline("1.1.0", first))

    def test_insufficient_aggregate_increment(self):
        prior = self.version("1.3.0")
        changes = [assessment("minor", "minor"), assessment("patch", "patch")]
        with self.assertRaisesRegex(CheckError, "weaker"):
            impact_check(prior, self.version("1.3.1"), changes)
        impact_check(prior, self.version("1.4.0"), changes)
        with self.assertRaises(CheckError):
            impact_check(prior, self.version("1.4.0"), [assessment("dev", "development")])
        with self.assertRaises(CheckError):
            impact_check(prior, self.version("1.4.0"), [])

    def test_major_transition_requires_review_and_nonempty_new_corpus(self):
        new = self.case("new", "2.0.0", ">=2.0.0 <3.0.0")
        self.policy("2.0.0", cases=[new], previous=self.baseline(), changes={"major": assessment("major", "major")})
        with self.assertRaises(CheckError):
            self.policy("2.0.0", cases=[new], previous=self.baseline())
        with self.assertRaises(CheckError):
            self.policy("2.0.0", cases=[], previous=self.baseline(), changes={"major": assessment("major", "major")})

    def test_major_retains_applicable_broader_claims(self):
        broad = self.case("broad", support=">=1.0.0 <3.0.0")
        with self.assertRaisesRegex(CheckError, "removed or altered"):
            self.policy("2.0.0", cases=[self.case("new", "2.0.0", ">=2.0.0 <3.0.0")], previous=self.baseline(cases=[broad]), changes={"major": assessment("major", "major")})

    def test_impact_mode_is_not_final_artifact_readiness(self):
        result, calls = self.policy("1.1.0-rc.1", mode="impact", target="1.1.0", previous=self.baseline())
        self.assertIn("not ready", result)
        self.assertEqual(calls, [])
        with self.assertRaises(CheckError):
            self.policy("1.0.1-rc.1", mode="impact", target="1.0.1", previous=self.baseline(), changes={"minor": assessment("minor", "minor")})
        with self.assertRaises(CheckError):
            self.policy("1.1.0-rc.1")

    def test_pr_does_not_require_version_bump(self):
        self.policy("1.0.0", mode="pr", previous=self.baseline())
        require_assessment(["src/lib.rs"], [assessment("no-contract", "none")])

    def test_empty_malformed_duplicate_and_unknown_corpus_fail(self):
        for data in [
            {"format": 1, "cases": [self.case(), self.case()]},
            {"format": 2, "cases": []},
            {"format": 1, "cases": [{**self.case(), "unexpected": "unknown"}]},
        ]:
            with self.subTest(data=data), self.assertRaises(CheckError):
                corpus(json.dumps(data).encode(), self.schemas)
        unknown = self.case()
        unknown["command"] = {"operation": "shell", "script": "true"}
        with self.assertRaises(CheckError):
            corpus(json.dumps({"format": 1, "cases": [unknown]}).encode(), self.schemas)
        with self.assertRaises(CheckError):
            select([], self.schemas, self.version("1.0.0"))
        with self.assertRaises(CheckError):
            run_cases([], "unused")
        with self.assertRaises(CheckError):
            strict_json('{"format":1,"format":1}')

    def test_metadata_paths_and_external_references_refused(self):
        for path in ["../escape", "/escape", "a/../b", ".git/config"]:
            case = self.case()
            case["files"] = {path: ""}
            with self.subTest(path=path), self.assertRaises(CheckError):
                corpus(json.dumps({"format": 1, "cases": [case]}).encode(), self.schemas)
        with self.assertRaises(CheckError):
            self.schemas.validate({"id": "x", "impact": "mystery"}, "versioning-assessment")
        with self.assertRaises(CheckError):
            self.schemas.validate("https://example.invalid/schema", "unknownDefinition")

    def test_assessment_discovery_and_relevant_policy(self):
        for path in ["src/lib.rs", "schemas/a.json", "scripts/helper.py", "tests/compatibility/corpus.json", "docs/versioning.md", "AGENTS.md"]:
            self.assertTrue(relevant(path))
            with self.assertRaises(CheckError):
                require_assessment([path], [])
        require_assessment(["docs/tutorial.md", "README.md"], [])
        require_assessment(["src/lib.rs"], [assessment(impact="none")])
        require_assessment(["src/lib.rs"], [assessment(impact="development")])
        with self.assertRaises(CheckError):
            added_records({"old": assessment("old")}, {"old": assessment("old", "none")})
        self.assertEqual(added_records({}, {"new": assessment("new")}), [assessment("new")])
        self.assertEqual(added_records({"old": assessment("old")}, {"old": assessment("old", "minor")}, protect=False), [])
        with self.assertRaises(CheckError):
            records(["changes/versioning/wrong.json"], lambda _: json.dumps(assessment()).encode(), self.schemas)

    def test_committed_bytes_ignore_dirty_baseline_and_never_run_helpers(self):
        with tempfile.TemporaryDirectory() as temporary:
            repo = Path(temporary)
            self.git(repo, "init", "-q")
            (repo / "Cargo.toml").write_text('[package]\nversion="1.0.0"\n')
            (repo / "helper.py").write_text("raise RuntimeError('must never execute')\n")
            self.git(repo, "add", ".")
            self.git(repo, "-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "-qm", "baseline")
            commit = self.git(repo, "rev-parse", "HEAD").strip()
            (repo / "Cargo.toml").write_text('[package]\nversion="9.0.0"\n')
            evidence = GitObjects(repo, commit)
            self.assertIn(b'1.0.0', evidence.read("Cargo.toml"))
            self.assertIn(b'must never execute', evidence.read("helper.py"))
            with self.assertRaises(CheckError):
                GitObjects(repo, "HEAD")
            with self.assertRaises(CheckError):
                GitObjects(repo, "0" * 40)

    def test_bounded_subprocess_and_state_assertions(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            with self.assertRaisesRegex(CheckError, "Timed out"):
                run_bounded([sys.executable, "-c", "while True: pass"], cwd=root, timeout=0.05)
            binary = root / "fake"
            binary.write_text(f"#!{sys.executable}\nimport json\nfrom pathlib import Path\nPath('layer.json').write_text(json.dumps({{'name':'example','hydragen':'=0.1.0'}}))\n")
            binary.chmod(0o755)
            case = copy.deepcopy(self.current[0])
            execute_case(case, binary, self.version("0.1.0"))
            with self.assertRaisesRegex(CheckError, "executable version"):
                execute_case(case, binary, self.version("0.2.0"))
            binary.write_text(f"#!{sys.executable}\nimport sys\nfrom pathlib import Path\nPath('.leftover-stage').write_text('unexpected')\nprint('Refused', file=sys.stderr)\nraise SystemExit(1)\n")
            with self.assertRaisesRegex(CheckError, "unexpected file"):
                execute_case(self.current[2], binary, self.version("0.1.0"))

    def test_generated_hydragen_extraction_is_root_only_without_former_key_fallback(self):
        with tempfile.TemporaryDirectory() as temporary:
            binary = Path(temporary) / "fake-init"
            case = copy.deepcopy(self.current[0])
            extras = {
                "compatibility": {"arbitrary": False},
                "literal": {"hydragen": "nested data", "compatibility": [0, False]},
            }
            case["expect"]["documents"]["layer.json"].update(extras)
            document = {"name": "example", "hydragen": "=0.1.0", **extras}
            binary.write_text(
                f"#!{sys.executable}\nfrom pathlib import Path\n"
                f"Path('layer.json').write_text({json.dumps(document)!r})\n"
            )
            binary.chmod(0o755)
            execute_case(case, binary, self.version("0.1.0"))
            for declaration in [None, "^0.1.0"]:
                invalid = {"name": "example", "compatibility": "=0.1.0"}
                if declaration is not None:
                    invalid["hydragen"] = declaration
                binary.write_text(
                    f"#!{sys.executable}\nfrom pathlib import Path\n"
                    f"Path('layer.json').write_text({json.dumps(invalid)!r})\n"
                )
                with self.assertRaisesRegex(CheckError, "executable version"):
                    execute_case(case, binary, self.version("0.1.0"))

    def test_subprocess_output_and_owned_descendants_are_bounded(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            with self.assertRaisesRegex(CheckError, "output exceeds"):
                run_bounded([sys.executable, "-c", "import sys\nwhile True: sys.stdout.write('x'*65536)"], cwd=root)
            script = (
                "import subprocess,sys\nfrom pathlib import Path\n"
                "child=subprocess.Popen([sys.executable,'-c','while True: pass'])\n"
                "Path('child.pid').write_text(str(child.pid))\nwhile True: pass\n"
            )
            with self.assertRaisesRegex(CheckError, "Timed out"):
                run_bounded([sys.executable, "-c", script], cwd=root, timeout=0.3)
            pid = (root / "child.pid").read_text()
            child = subprocess.run(["ps", "-o", "state=", "-p", pid], capture_output=True, text=True, timeout=2)
            # An already-dead orphan may briefly await the OS reaper.
            self.assertTrue(not child.stdout.strip() or child.stdout.strip().startswith("Z"), child.stdout)

    def test_normal_completion_signals_group_before_reaping(self):
        events = []
        original_wait = subprocess.Popen.wait
        original_signal = os.killpg
        def reap(process, *args, **kwargs):
            events.append("reap")
            return original_wait(process, *args, **kwargs)
        def signal_group(*args, **kwargs):
            events.append("signal")
            return original_signal(*args, **kwargs)
        with tempfile.TemporaryDirectory() as temporary:
            with patch("compatibility_support.subprocess.Popen.wait", new=reap), patch("compatibility_support.os.killpg", new=signal_group):
                status, _, _ = run_bounded([sys.executable, "-c", "pass"], cwd=temporary)
        self.assertEqual(status, 0)
        self.assertEqual(events, ["signal", "reap"])

    def test_early_exit_leader_cannot_leave_a_surviving_child(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            script = (
                "import subprocess,sys\nfrom pathlib import Path\n"
                "child=subprocess.Popen([sys.executable,'-c','while True: pass'])\n"
                "Path('child.pid').write_text(str(child.pid))\n"
            )
            self.assertEqual(run_bounded([sys.executable, "-c", script], cwd=root)[0], 0)
            pid = (root / "child.pid").read_text()
            child = subprocess.run(["ps", "-o", "state=", "-p", pid], capture_output=True, text=True, timeout=2)
            self.assertTrue(not child.stdout.strip() or child.stdout.strip().startswith("Z"), child.stdout)

    def test_supervisor_stops_group_on_control_pipe_loss(self):
        with tempfile.TemporaryDirectory() as temporary:
            status_read, status_write = os.pipe()
            control_read, control_write = os.pipe()
            supervisor = subprocess.Popen(
                [
                    sys.executable, "-I", str(ROOT / "scripts/compatibility_process.py"),
                    str(control_read), str(status_write), sys.executable, "-c",
                    "import os,signal\nprint(os.getpid(),flush=True)\nsignal.pause()\n",
                ], cwd=temporary, start_new_session=True,
                pass_fds=(control_read, status_write), stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            )
            os.close(control_read)
            os.close(status_write)
            reaped = False
            try:
                with selectors.DefaultSelector() as ready:
                    ready.register(supervisor.stdout, selectors.EVENT_READ)
                    self.assertTrue(ready.select(timeout=2), "candidate did not become ready")
                pid = supervisor.stdout.readline().decode().strip()
                self.assertTrue(pid.isdigit())
                os.close(control_write)
                control_write = None
                self.assertEqual(supervisor.wait(timeout=2), -signal.SIGKILL)
                reaped = True
                child = subprocess.run(["ps", "-o", "state=", "-p", pid], capture_output=True, text=True, timeout=2)
                self.assertTrue(not child.stdout.strip() or child.stdout.strip().startswith("Z"), child.stdout)
            finally:
                if not reaped:
                    # The test controller follows the same ordering invariant.
                    try:
                        os.killpg(supervisor.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    supervisor.wait(timeout=2)
                os.close(status_read)
                if control_write is not None:
                    os.close(control_write)
                supervisor.stdout.close()
                supervisor.stderr.close()

    def test_question_only_failure_does_not_prove_compatibility_refusal(self):
        with tempfile.TemporaryDirectory() as temporary:
            binary = Path(temporary) / "question-only"
            binary.write_text(f"#!{sys.executable}\nimport sys\nprint('Invalid question schema', file=sys.stderr)\nraise SystemExit(1)\n")
            binary.chmod(0o755)
            unsupported = next(
                case for case in self.current
                if case["id"] == "add-unsupported-source-refusal"
            )
            with self.assertRaisesRegex(CheckError, "required diagnostic fragment"):
                execute_case(unsupported, binary, self.version("0.1.0"))

    def test_candidate_identity_fails_before_semantic_execution(self):
        with tempfile.TemporaryDirectory() as temporary:
            binary = Path(temporary) / "candidate"
            binary.write_text(f"#!{sys.executable}\nprint('9.0.0')\n")
            binary.chmod(0o755)
            args = argparse.Namespace(candidate_root=ROOT, binary=binary, mode="pr", comparison_base="0" * 40, target_version=None, baseline_repo=None, baseline_commit=None)
            with self.assertRaisesRegex(CheckError, "identity mismatch"):
                evaluate(args)

    def synthetic_repository(self, root, version="1.0.0"):
        (root / "schemas").mkdir()
        for name in ("layer-manifest", "versioning-assessment", "compatibility-corpus"):
            (root / f"schemas/{name}.schema.json").write_bytes(read_bytes(ROOT / f"schemas/{name}.schema.json"))
        (root / "tests/compatibility").mkdir(parents=True)
        (root / "tests/compatibility/corpus.json").write_text(json.dumps({"format": 1, "cases": [self.case()]}))
        (root / "changes/versioning").mkdir(parents=True)
        (root / "changes/versioning/initial.json").write_text(json.dumps(assessment("initial", "minor")))
        (root / "Cargo.toml").write_text(f'[package]\nversion="{version}"\n')
        binary = root / "candidate"
        binary.write_text(
            f"#!{sys.executable}\nimport tomllib\nfrom pathlib import Path\n"
            "print(tomllib.loads((Path(__file__).parent/'Cargo.toml').read_text())['package']['version'])\n"
        )
        binary.chmod(0o755)
        self.git(root, "init", "-q")
        return binary, self.commit(root)

    def commit(self, root):
        self.git(root, "add", ".")
        self.git(root, "-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "-qm", "history")
        return self.git(root, "rev-parse", "HEAD").strip()

    def arguments(self, root, binary, comparison, stable=None, mode="pr", target=None):
        return argparse.Namespace(
            candidate_root=root, binary=binary, mode=mode, comparison_base=comparison,
            baseline_repo=root if stable else None, baseline_commit=stable,
            target_version=target,
        )

    def test_full_evaluator_uses_distinct_committed_bases_and_aggregate(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            binary, stable = self.synthetic_repository(root)
            (root / "changes/versioning/feature.json").write_text(json.dumps(assessment("feature", "minor")))
            comparison = self.commit(root)
            (root / "Cargo.toml").write_text('[package]\nversion="1.0.1"\n')
            (root / "changes/versioning/fix.json").write_text(json.dumps(assessment("fix", "patch")))
            args = self.arguments(root, binary, comparison, stable, mode="release")
            with patch("check_compatibility.run_cases") as runner:
                with self.assertRaisesRegex(CheckError, "weaker"):
                    evaluate(args)
                self.assertTrue(runner.called)
            # Raising to a minor meets aggregate impact, while the same PR
            # comparison still contains the earlier feature assessment.
            (root / "Cargo.toml").write_text('[package]\nversion="1.1.0"\n')
            with patch("check_compatibility.run_cases"):
                self.assertIn("stable preservation", evaluate(args))
            # Dirty baseline files cannot replace the committed expectation.
            (root / "tests/compatibility/corpus.json").write_text(json.dumps({"format": 1, "cases": []}))
            with patch("check_compatibility.run_cases"), self.assertRaises(CheckError):
                evaluate(args)

    def test_committed_minor_deletion_and_downgrade_cannot_lower_release_impact(self):
        for edit in ("delete", "downgrade"):
            with self.subTest(edit=edit), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                binary, stable = self.synthetic_repository(root)
                feature = root / "changes/versioning/feature.json"
                feature.write_text(json.dumps(assessment("feature", "minor")))
                self.commit(root)
                if edit == "delete":
                    feature.unlink()
                else:
                    feature.write_text(json.dumps(assessment("feature", "patch")))
                comparison = self.commit(root)
                (root / "Cargo.toml").write_text('[package]\nversion="1.0.1"\n')
                (root / "changes/versioning/fix.json").write_text(json.dumps(assessment("fix", "patch")))
                args = self.arguments(root, binary, comparison, stable, mode="release")
                with patch("check_compatibility.run_cases"), self.assertRaisesRegex(CheckError, "weaker"):
                    evaluate(args)
                (root / "Cargo.toml").write_text('[package]\nversion="1.1.0"\n')
                with patch("check_compatibility.run_cases"):
                    self.assertIn("stable preservation", evaluate(args))

    def test_committed_development_correction_requires_human_decision(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            binary, stable = self.synthetic_repository(root)
            feature = root / "changes/versioning/feature.json"
            feature.write_text(json.dumps(assessment("feature", "development")))
            self.commit(root)
            feature.write_text(json.dumps(assessment("feature", "minor")))
            comparison = self.commit(root)
            (root / "Cargo.toml").write_text('[package]\nversion="1.1.0"\n')
            (root / "changes/versioning/fix.json").write_text(json.dumps(assessment("fix", "patch")))
            with patch("check_compatibility.run_cases"), self.assertRaisesRegex(CheckError, "human decision"):
                evaluate(self.arguments(root, binary, comparison, stable, mode="release"))

    def test_stable_baseline_requires_local_ancestry_and_complete_history(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            _, stable = self.synthetic_repository(root)
            unrelated = self.git(root, "-c", "user.name=Test", "-c", "user.email=test@example.com", "commit-tree", "HEAD^{tree}", "-m", "unrelated").strip()
            evidence = GitObjects(root, stable, candidate_root=root)
            with self.assertRaisesRegex(CheckError, "ancestor"):
                evidence.history_since(unrelated)
            (root / ".git/shallow").write_text(stable + "\n")
            with self.assertRaisesRegex(CheckError, "shallow"):
                evidence.history_since(stable)

    def test_git_routing_isolation_and_linked_worktree(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary) / "candidate"
            other = Path(temporary) / "other"
            root.mkdir()
            other.mkdir()
            _, stable = self.synthetic_repository(root)
            self.git(other, "init", "-q")
            routing = {
                "GIT_DIR": str(other / ".git"), "GIT_WORK_TREE": str(other),
                "GIT_INDEX_FILE": str(other / "index"),
                "GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "core.worktree",
                "GIT_CONFIG_VALUE_0": str(other), "GIT_NO_LAZY_FETCH": "0",
            }
            with patch.dict(os.environ, routing):
                evidence = GitObjects(root, stable, candidate_root=root)
                self.assertIn(b'1.0.0', evidence.read("Cargo.toml"))
                self.assertEqual(evidence.env["GIT_NO_LAZY_FETCH"], "1")
            linked = Path(temporary) / "linked"
            self.git(root, "worktree", "add", "-qb", "linked", str(linked), stable)
            self.assertIn(b'1.0.0', GitObjects(linked, stable, candidate_root=linked).read("Cargo.toml"))
            self.git(root, "config", "core.worktree", str(other))
            with self.assertRaisesRegex(CheckError, "working-tree root differs"):
                GitObjects(root, stable, candidate_root=root)

    def test_configured_git_helpers_are_not_executed(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            _, stable = self.synthetic_repository(root)
            marker = root / "executed-helper"
            helper = root / "configured-helper"
            helper.write_text(f"#!{sys.executable}\nfrom pathlib import Path\nPath({str(marker)!r}).write_text('executed')\n")
            helper.chmod(0o755)
            self.git(root, "config", "core.fsmonitor", str(helper))
            self.git(root, "config", "diff.external", str(helper))
            (root / "Cargo.toml").write_text('[package]\nversion="1.0.1"\n')
            evidence = GitObjects(root, stable, candidate_root=root)
            evidence.git("diff", "--no-ext-diff", "--no-textconv", "--ignore-submodules=all", "--name-only", stable, "--")
            evidence.git("ls-files", "--others", "--exclude-standard")
            evidence.read("Cargo.toml")
            self.assertFalse(marker.exists())

    def test_missing_promised_blob_fails_without_transport(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            _, stable = self.synthetic_repository(root)
            blob = self.git(root, "rev-parse", f"{stable}:Cargo.toml").strip()
            (root / ".git/objects" / blob[:2] / blob[2:]).unlink()
            self.git(root, "config", "extensions.partialClone", "origin")
            self.git(root, "config", "remote.origin.promisor", "true")
            self.git(root, "config", "remote.origin.partialclonefilter", "blob:none")
            self.git(root, "config", "remote.origin.url", "probe::not-a-network-address")
            self.git(root, "config", "protocol.probe.allow", "always")
            marker = root / "transport-executed"
            helpers = root / "bin"
            helpers.mkdir()
            helper = helpers / "git-remote-probe"
            helper.write_text(f"#!{sys.executable}\nfrom pathlib import Path\nPath({str(marker)!r}).write_text('transport')\nraise SystemExit(1)\n")
            helper.chmod(0o755)
            with patch.dict(os.environ, {"PATH": str(helpers) + os.pathsep + os.environ["PATH"]}):
                evidence = GitObjects(root, stable, candidate_root=root)
                with self.assertRaises(CheckError):
                    evidence.read("Cargo.toml")
            self.assertFalse(marker.exists())

    def test_full_evaluator_missing_stable_context_and_final_identity(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            binary, comparison = self.synthetic_repository(root, "1.1.0")
            args = self.arguments(root, binary, comparison)
            with patch("check_compatibility.run_cases"), self.assertRaisesRegex(CheckError, "Stable context missing"):
                evaluate(args)
            (root / "Cargo.toml").write_text('[package]\nversion="1.1.0-rc.1"\n')
            args.mode, args.target_version = "release", "1.1.0"
            with self.assertRaisesRegex(CheckError, "actual package/binary"):
                evaluate(args)
            args.mode = "impact"
            (root / "changes/versioning/prerelease.json").write_text(json.dumps(assessment("prerelease", "minor")))
            # No target injection may make range-only candidate contracts
            # applicable to a prerelease executable.
            with self.assertRaisesRegex(CheckError, "Empty applicable"):
                evaluate(args)

    def test_baseline_future_contract_is_contradictory(self):
        future = self.case("future", "1.4.0")
        with self.assertRaisesRegex(CheckError, "introduced after"):
            self.policy("1.7.0", cases=[future], previous=self.baseline(cases=[future]))

    def test_all_proposed_stable_cases_and_nonempty_historical_assessments(self):
        self.policy("1.0.0", mode="pr", cases=[self.case(), self.case("future", "1.1.0")])
        with self.assertRaisesRegex(CheckError, "Proposed stable corpus"):
            self.policy("1.0.0", cases=[self.case(), self.case("future", "1.1.0")])
        with self.assertRaisesRegex(CheckError, "assessment directory is missing or empty"):
            self.policy("1.0.1", previous=self.baseline(records={}))
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            binary, _ = self.synthetic_repository(root)
            (root / "changes/versioning/initial.json").unlink()
            stable = self.commit(root)
            (root / "Cargo.toml").write_text('[package]\nversion="1.0.1"\n')
            (root / "changes/versioning/fix.json").write_text(json.dumps(assessment("fix", "patch")))
            with patch("check_compatibility.run_cases"), self.assertRaisesRegex(CheckError, "assessment directory is missing or empty"):
                evaluate(self.arguments(root, binary, stable, stable))

    def test_workflow_has_explicit_separate_event_context(self):
        text = (ROOT / ".github/workflows/tests.yml").read_text()
        for required in [
            "github.event.pull_request.base.sha", "github.event.before",
            "inputs.comparison_base", "inputs.stable_baseline_commit",
            "--comparison-base", "--baseline-commit", "persist-credentials: false",
            "contents: read", "requirements-compatibility.txt",
            'run: "$RUNNER_TEMP/compatibility-venv/bin/python scripts/run_compatibility_tests.py"',
        ]:
            self.assertIn(required, text)
        self.assertNotIn("-m unittest discover -s tests/compatibility", text)

    @staticmethod
    def git(repo, *args):
        return subprocess.check_output(["git", *args], cwd=repo, text=True, stderr=subprocess.DEVNULL)


if __name__ == "__main__":
    unittest.main()
