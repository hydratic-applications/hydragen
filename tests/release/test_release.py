"""Release policy tests use only mocked transport/Git and temporary local files."""

import contextlib
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock, patch


SPEC = importlib.util.spec_from_file_location(
    "hydragen_release", Path(__file__).resolve().parents[2] / "scripts/release.py")
release = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(release)
SHA = "a" * 40
COMMON = ["--version", "0.0.1", "--sha", SHA, "--repository", "owner/repo",
          "--run-id", "12", "--attempt", "1"]


class ReleaseTests(unittest.TestCase):
    def args(self, command="prepare", *extra):
        return release.parser().parse_args([command, *COMMON, *extra])

    def test_prepare_preflight_has_no_artifact_requirement(self):
        args = self.args()
        self.assertIsNone(args.archive)
        self.assertIsNone(args.evidence)
        with patch.object(release, "trusted"), patch.object(release, "metadata"), \
                patch.object(release, "GitHub"), patch.object(release, "protected"), \
                patch.object(release, "ci"), patch.object(release, "tag_state"):
            release.execute(args)

    def test_prepare_requires_archive_and_evidence_together(self):
        with patch.object(release, "trusted"), patch.object(release, "metadata"), \
                patch.object(release, "GitHub"):
            with self.assertRaises(release.ReleaseError):
                release.execute(self.args("prepare", "--archive", "archive"))

    def test_trusted_original_run_and_clean_checkout(self):
        args = self.args()
        env = {
            "GITHUB_EVENT_NAME": "workflow_dispatch", "GITHUB_REF": release.REF,
            "GITHUB_SHA": SHA, "GITHUB_REPOSITORY": "owner/repo",
            "GITHUB_RUN_ID": "12", "GITHUB_RUN_ATTEMPT": "1",
            "GITHUB_WORKFLOW_REF": "owner/repo/.github/workflows/release.yml@" + release.REF,
            "GITHUB_WORKFLOW_SHA": SHA,
        }
        with patch.dict(os.environ, env, clear=True), \
                patch.object(release, "git", side_effect=[SHA, ""]):
            release.trusted(args)
        for key in env:
            with self.subTest(key=key), patch.dict(os.environ, env | {key: "wrong"}, clear=True):
                with self.assertRaises(release.ReleaseError):
                    release.trusted(args)
        with patch.dict(os.environ, env, clear=True), \
                patch.object(release, "git", side_effect=[SHA, " M Cargo.toml"]):
            with self.assertRaises(release.ReleaseError):
                release.trusted(args)

    def test_metadata_policy_and_recipe(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            recipe = root / ".github/workflows/hydragen-badge-check.yml"
            recipe.parent.mkdir(parents=True)
            for version, accepted in (("0.0.1", True), ("1.0.0-rc.1", True),
                                      ("2.1.0-beta.2+build", True),
                                      ("1.0.0", False), ("2.0.0+build", False)):
                (root / "Cargo.toml").write_text(
                    f'[package]\nname="hydragen"\nversion="{version}"\nrust-version="1.89.0"\n')
                (root / "Cargo.lock").write_text(
                    f'[[package]]\nname="hydragen"\nversion="{version}"\n')
                recipe.write_text(f"# Reusable recipe release version: {version}\n"
                                  f"cargo install hydragen --version '={version}' --locked\n")
                # Resolve relative paths without changing process cwd.
                original = release.Path
                with self.subTest(version=version), patch.object(
                        release, "Path", side_effect=lambda name: root / original(name)):
                    if accepted:
                        release.metadata(version)
                    else:
                        with self.assertRaises(release.ReleaseError):
                            release.metadata(version)
            recipe.write_text("# wrong recipe\n")
            (root / "Cargo.toml").write_text(
                '[package]\nname="hydragen"\nversion="0.0.1"\nrust-version="1.89.0"\n')
            (root / "Cargo.lock").write_text(
                '[[package]]\nname="hydragen"\nversion="0.0.1"\n')
            with patch.object(release, "Path", side_effect=lambda name: root / original(name)):
                with self.assertRaises(release.ReleaseError):
                    release.metadata("0.0.1")

    def test_protected_environment_must_already_have_reviewers(self):
        github = Mock()
        for value in ({}, {"name": "release", "protection_rules": []},
                      {"name": "release", "protection_rules": [
                          {"type": "required_reviewers", "reviewers": []}]}):
            github.get.return_value = value
            with self.assertRaises(release.ReleaseError):
                release.protected(github)
        github.get.return_value = {"name": "release", "protection_rules": [
            {"type": "required_reviewers", "reviewers": [{"id": 1}]}]}
        release.protected(github)
        github.post.assert_not_called()

    def test_evidence_digest_and_attempt_exact(self):
        with tempfile.TemporaryDirectory() as directory:
            archive = Path(directory) / "archive"
            evidence = Path(directory) / "evidence.json"
            archive.write_bytes(b"approved archive")
            args = self.args("verify", "--archive", str(archive), "--evidence", str(evidence))
            document = release.provenance(args) | {"archive_sha256": release.digest(archive)}
            evidence.write_text(json.dumps(document))
            self.assertEqual(release.evidence(args), document)
            args.attempt = "2"
            with self.assertRaises(release.ReleaseError):
                release.evidence(args)
            args.attempt = "1"
            archive.write_bytes(b"different")
            with self.assertRaises(release.ReleaseError):
                release.evidence(args)
            # A tag job needs no archive and still verifies all provenance fields.
            self.assertEqual(release.evidence(args, archive=False), document)

    def test_final_prepare_records_and_never_overwrites_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            archive = Path(directory) / "archive"
            evidence = Path(directory) / "release/evidence.json"
            archive.write_bytes(b"approved")
            args = self.args("prepare", "--archive", str(archive), "--evidence", str(evidence))
            with patch.object(release, "trusted"), patch.object(release, "metadata"), \
                    patch.object(release, "GitHub"), patch.object(release, "protected"), \
                    patch.object(release, "ci"), patch.object(release, "tag_state"):
                with contextlib.redirect_stdout(io.StringIO()) as summary:
                    release.execute(args)
                document = json.loads(evidence.read_text())
                self.assertEqual(document, release.provenance(args)
                                 | {"archive_sha256": release.digest(archive)})
                self.assertIn("Version: 0.0.1\n", summary.getvalue())
                self.assertIn(f"Source: {SHA}\n", summary.getvalue())
                self.assertIn("Tag: v0.0.1\n", summary.getvalue())
                self.assertIn(f"Archive SHA-256: {release.digest(archive)}\n", summary.getvalue())
                before = evidence.read_bytes()
                with self.assertRaises(FileExistsError):
                    release.execute(args)
                self.assertEqual(evidence.read_bytes(), before)

    def test_verify_rechecks_gate_ci_and_tag_before_mutation(self):
        args = self.args("verify", "--archive", "archive", "--evidence", "evidence")
        github = Mock()
        with patch.object(release, "trusted"), patch.object(release, "metadata"), \
                patch.object(release, "GitHub", return_value=github), \
                patch.object(release, "evidence"), \
                patch.object(release, "protected") as protected, \
                patch.object(release, "ci") as ci, \
                patch.object(release, "tag_state") as tag:
            release.execute(args)
        protected.assert_called_once_with(github)
        ci.assert_called_once_with(github, args)
        tag.assert_called_once_with(github, "0.0.1", SHA)
        github.post.assert_not_called()

    def test_http_limits_timeout_and_no_credential_redirect(self):
        response = Mock()
        response.status = 200
        response.read.return_value = b"{}"
        response.__enter__ = Mock(return_value=response)
        response.__exit__ = Mock(return_value=False)
        opener = Mock()
        opener.open.return_value = response
        with patch.object(release, "build_opener", return_value=opener) as build:
            self.assertEqual(release.request("https://api.github.com/x", token="secret"), b"{}")
            self.assertIsInstance(build.call_args.args[0], release.NoRedirect)
            self.assertEqual(opener.open.call_args.kwargs["timeout"], release.HTTP_TIMEOUT)
            response.read.assert_called_once_with(release.MAX_JSON + 1)
            response.read.return_value = b"oversized"
            with self.assertRaises(release.ReleaseError):
                release.request("https://api.github.com/x", limit=1)

    def test_registry_only_definitive_version_404_means_absent(self):
        for status in (401, 403, 429, 500, 503):
            with self.subTest(status=status), patch.object(
                    release, "request", side_effect=release.StatusError(status)):
                with self.assertRaises(release.ReleaseError):
                    release.registry("0.0.1", "0" * 64)
        with patch.object(release, "request", side_effect=release.StatusError(404)):
            self.assertEqual(release.registry("0.0.1", "0" * 64), "absent")
        info = json.dumps({"version": {"num": "0.0.1", "crate": "hydragen"}}).encode()
        with patch.object(release, "request", side_effect=[info, release.StatusError(404)]):
            with self.assertRaises(release.ReleaseError):
                release.registry("0.0.1", "0" * 64)

    def test_registry_matches_bytes_not_just_version_or_reported_checksum(self):
        info = json.dumps({"version": {"num": "0.0.1", "crate": "hydragen"}}).encode()
        archive = b"registry archive"
        expected = hashlib.sha256(archive).hexdigest()
        with patch.object(release, "request", side_effect=[info, archive]) as transport:
            self.assertEqual(release.registry("0.0.1", expected), "matching")
            self.assertTrue(all("token" not in call.kwargs for call in transport.call_args_list))
        with patch.object(release, "request", side_effect=[info, b"wrong"]):
            with self.assertRaises(release.ReleaseError):
                release.registry("0.0.1", expected)

    def test_confirmation_is_bounded_and_never_uploads(self):
        with patch.object(release, "registry", return_value="absent") as registry, \
                patch.object(release.time, "sleep") as sleep:
            with self.assertRaisesRegex(release.ReleaseError, "upload may have succeeded"):
                release.confirm("0.0.1", "0" * 64)
            self.assertEqual(registry.call_count, release.POLL_ATTEMPTS)
            self.assertEqual(sleep.call_count, release.POLL_ATTEMPTS - 1)
        with patch.object(release, "registry", side_effect=["absent", "matching"]), \
                patch.object(release.time, "sleep"):
            release.confirm("0.0.1", "0" * 64)
        with patch.object(release, "registry", side_effect=release.ReleaseError("digest mismatch")), \
                patch.object(release.time, "sleep") as sleep:
            with self.assertRaises(release.ReleaseError):
                release.confirm("0.0.1", "0" * 64)
            sleep.assert_not_called()

    def test_tag_rejects_annotated_and_different_commit(self):
        github = Mock()
        for kind, sha in (("tag", SHA), ("commit", "b" * 40)):
            github.get.return_value = {"ref": "refs/tags/v0.0.1",
                                       "object": {"type": kind, "sha": sha}}
            with self.assertRaises(release.ReleaseError):
                release.tag_state(github, "0.0.1", SHA)
        github.get.return_value = {"ref": "refs/tags/v0.0.1",
                                   "object": {"type": "commit", "sha": SHA}}
        self.assertTrue(release.tag_state(github, "0.0.1", SHA))
        github.get.side_effect = release.StatusError(404)
        self.assertFalse(release.tag_state(github, "0.0.1", SHA))

    def test_tag_race_is_read_back_without_force_or_archive(self):
        args = self.args("tag", "--evidence", "evidence.json")
        github = Mock()
        github.post.side_effect = release.StatusError(422)
        with patch.object(release, "trusted"), patch.object(release, "metadata"), \
                patch.object(release, "GitHub", return_value=github), \
                patch.object(release, "evidence", return_value={"archive_sha256": "0" * 64}) as ev, \
                patch.object(release, "confirm"), \
                patch.object(release, "tag_state", side_effect=[False, True, True]):
            release.execute(args)
        ev.assert_called_once_with(args, archive=False)
        github.post.assert_called_once_with("/git/refs", {"ref": "refs/tags/v0.0.1", "sha": SHA})

    def test_cli_registry_stdout_and_secret_safe_error(self):
        argv = ["registry", *COMMON, "--archive", "archive", "--evidence", "evidence"]
        with patch.object(release, "trusted"), patch.object(release, "metadata"), \
                patch.object(release, "GitHub"), \
                patch.object(release, "evidence", return_value={"archive_sha256": "0" * 64}), \
                patch.object(release, "registry", return_value="matching"), \
                contextlib.redirect_stdout(io.StringIO()) as output:
            self.assertEqual(release.main(argv), 0)
            self.assertEqual(output.getvalue(), "matching\n")
        with patch.dict(os.environ, {"GH_TOKEN": "sensitive"}), \
                patch.object(release, "execute", side_effect=release.ReleaseError("sensitive")), \
                contextlib.redirect_stderr(io.StringIO()) as output:
            self.assertEqual(release.main(["prepare", *COMMON]), 1)
            self.assertNotIn("sensitive", output.getvalue())

    def test_exact_ci_identity_events_and_required_jobs(self):
        args = self.args()

        def response(path):
            if not path:
                return {"full_name": "owner/repo", "default_branch": "main"}
            filename = "coverage.yml" if "coverage.yml" in path else "tests.yml"
            if path.startswith("/actions/runs/"):
                filename = "coverage.yml" if "/2/" in path else "tests.yml"
                names = release.WORKFLOWS[filename][1]
                return {"total_count": len(names), "jobs": [
                    {"name": name, "status": "completed", "conclusion": "success",
                     "head_sha": SHA} for name in names]}
            name = release.WORKFLOWS[filename][0]
            identity = 2 if filename == "coverage.yml" else 1
            if "/runs?" not in path:
                return {"id": identity, "name": name, "state": "active",
                        "path": ".github/workflows/" + filename}
            return {"total_count": 1, "workflow_runs": [{
                "id": identity, "workflow_id": identity, "run_attempt": 1,
                "path": ".github/workflows/" + filename, "head_sha": SHA,
                "head_branch": "main", "event": "workflow_dispatch",
                "repository": {"full_name": "owner/repo"},
                "head_repository": {"full_name": "owner/repo"},
                "status": "completed", "conclusion": "success",
            }]}

        github = Mock()
        github.get.side_effect = response
        release.ci(github, args)
        for suffix in ("", "@main", "@refs/heads/main"):
            def supported_path(path, suffix=suffix):
                result = response(path)
                if "workflow_runs" in result:
                    result["workflow_runs"][0]["path"] += suffix
                return result
            github.get.side_effect = supported_path
            with self.subTest(supported_path_suffix=suffix):
                release.ci(github, args)
        for bad_path in (".github/workflows/other.yml",
                         ".github/workflows/tests.yml@other",
                         ".github/workflows/tests.yml@refs/heads/other",
                         ".github/workflows/tests.yml@refs/tags/main"):
            def unsupported_path(path, bad_path=bad_path):
                result = response(path)
                if "workflow_runs" in result:
                    result["workflow_runs"][0]["path"] = bad_path
                return result
            github.get.side_effect = unsupported_path
            with self.subTest(unsupported_path=bad_path), self.assertRaises(release.ReleaseError):
                release.ci(github, args)
        for field, value in (("event", "pull_request"), ("head_sha", "b" * 40),
                             ("conclusion", "failure"), ("workflow_id", 999)):
            def invalid(path, field=field, value=value):
                result = response(path)
                if "workflow_runs" in result:
                    result["workflow_runs"][0][field] = value
                return result
            github.get.side_effect = invalid
            with self.subTest(field=field), self.assertRaises(release.ReleaseError):
                release.ci(github, args)


if __name__ == "__main__":
    unittest.main()
