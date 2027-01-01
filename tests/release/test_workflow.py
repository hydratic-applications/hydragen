"""Static release security contracts; actionlint validates the YAML separately.

Use only the standard library so the ordinary CI entrypoint needs no installer.
These checks deliberately inspect the maintained workflow's indentation rather
than implement a general YAML parser.
"""

from pathlib import Path
import re
import unittest


ROOT = Path(__file__).resolve().parents[2]
CHECKOUT = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"
UPLOAD = "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9"
DOWNLOAD = "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333"


def jobs(text):
    matches = list(re.finditer(r"^  ([a-z][a-z_-]*):\n", text.split("\njobs:\n", 1)[1], re.M))
    body = text.split("\njobs:\n", 1)[1]
    return {
        match.group(1): body[match.start():matches[index + 1].start() if index + 1 < len(matches) else len(body)]
        for index, match in enumerate(matches)
    }


def steps(job):
    return re.findall(
        r"^      - name: .*?(?=^      - name: |\Z)", job, re.M | re.S
    )


class ReleaseWorkflowTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.workflow = (ROOT / ".github/workflows/release.yml").read_text()
        cls.jobs = jobs(cls.workflow)

    def test_only_manual_version_dispatch_and_repository_wide_serialization(self):
        triggers = self.workflow.split("\npermissions:", 1)[0]
        self.assertIn("  workflow_dispatch:\n", triggers)
        self.assertNotRegex(triggers, r"(?m)^  (push|pull_request|release|workflow_run|schedule):")
        self.assertEqual(re.findall(r"(?m)^      (\w+):$", triggers), ["version"])
        self.assertIn("type: string", triggers)
        self.assertIn("group: hydragen-release\n  cancel-in-progress: false", self.workflow)
        self.assertIn("github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/main'", self.jobs["prepare"])

    def test_source_and_user_input_are_environment_values_not_shell_interpolation(self):
        self.assertIn("SOURCE_SHA: ${{ github.sha }}", self.workflow)
        self.assertIn("VERSION: ${{ inputs.version }}", self.workflow)
        self.assertNotRegex(self.workflow, r"\$\{\{\s*(?:github\.event\.inputs|inputs)\.[^}]+\}\}.*(?:;|&&)")
        for job in self.jobs.values():
            self.assertIn("ref: ${{ github.sha }}", job)
            self.assertIn("persist-credentials: false", job)
            for step in steps(job):
                if "run: " in step:
                    script = step.split("run: ", 1)[1]
                    self.assertNotIn("${{", script)
                    if "scripts/release.py" in script:
                        for arg in (
                            '--version "$VERSION"', '--sha "$SOURCE_SHA"',
                            '--repository "$REPOSITORY"', '--run-id "$RELEASE_RUN_ID"',
                            '--attempt "$RELEASE_ATTEMPT"',
                        ):
                            self.assertIn(arg, script)

    def test_existing_pinned_actions_only(self):
        actions = re.findall(r"uses: ([^\s]+)", self.workflow)
        self.assertEqual(set(actions), {CHECKOUT, UPLOAD, DOWNLOAD})
        for action in actions:
            self.assertRegex(action, r"@[0-9a-f]{40}$")

    def test_permissions_and_environment_are_separated(self):
        self.assertEqual(set(self.jobs), {"prepare", "publish", "tag"})
        for name in ("prepare", "publish"):
            self.assertIn("contents: read", self.jobs[name])
            self.assertIn("actions: read", self.jobs[name])
            self.assertNotIn("contents: write", self.jobs[name])
        self.assertIn("environment: release", self.jobs["publish"])
        self.assertNotIn("environment:", self.jobs["prepare"])
        tag = self.jobs["tag"]
        self.assertIn("needs: [prepare, publish]", tag)
        self.assertIn("contents: write", tag)
        self.assertNotIn("environment:", tag)
        self.assertNotRegex(tag, r"\b(?:cargo|rustup)\b|secrets\.")
        self.assertIn("scripts/release.py tag ", tag)
        self.assertNotIn("git push", self.workflow)

    def test_preflight_precedes_packaging_and_approval_summary_precedes_artifact(self):
        prepare = self.jobs["prepare"]
        # Explicit bash makes GitHub use -eo pipefail: tee cannot hide refusal.
        self.assertIn("defaults:\n  run:\n    shell: bash", self.workflow)
        self.assertLess(prepare.index("scripts/release.py prepare"), prepare.index("rustup toolchain install"))
        self.assertLess(prepare.index("scripts/check_distribution.py"), prepare.index("--evidence"))
        self.assertLess(prepare.index('tee -a "$GITHUB_STEP_SUMMARY"'), prepare.index(UPLOAD))
        self.assertNotIn("cargo test", self.workflow)
        self.assertNotIn("matrix:", self.workflow)
        self.assertNotIn("--allow-dirty", self.workflow)
        self.assertEqual(self.workflow.count("cargo +1.89.0 package --locked"), 2)
        self.assertNotIn("package --locked --registry", self.workflow)
        package_steps = [
            step for job in self.jobs.values() for step in steps(job)
            if "cargo +1.89.0 package --locked" in step
        ]
        self.assertEqual(len(package_steps), 2)
        for step in package_steps:
            self.assertIn("CARGO_REGISTRY_DEFAULT: crates-io", step)

    def test_artifact_is_explicit_and_attempt_scoped_outside_checkout(self):
        self.assertIn("name=release-%s-%s", self.workflow)
        self.assertIn('"$RELEASE_RUN_ID" "$RELEASE_ATTEMPT"', self.workflow)
        self.assertIn("artifact: ${{ steps.artifact.outputs.name }}", self.jobs["prepare"])
        self.assertIn("path: ${{ runner.temp }}/release/", self.workflow)
        self.assertIn("if-no-files-found: error", self.workflow)
        for name in ("publish", "tag"):
            self.assertIn("name: ${{ needs.prepare.outputs.artifact }}", self.jobs[name])
            self.assertIn("path: ${{ runner.temp }}/approved", self.jobs[name])
            self.assertIn('--evidence "$RUNNER_TEMP/approved/evidence.json"', self.jobs[name])
        self.assertNotRegex(self.workflow, r"(?m)^\s+(?:merge-multiple|pattern|overwrite):")

    def test_token_only_reaches_one_guarded_nonbuilding_upload_step(self):
        self.assertEqual(self.workflow.count("secrets.CARGO_REGISTRY_TOKEN"), 1)
        token_steps = [
            step for job in self.jobs.values() for step in steps(job)
            if "secrets.CARGO_REGISTRY_TOKEN" in step
        ]
        self.assertEqual(len(token_steps), 1)
        upload = token_steps[0]
        self.assertIn("if: steps.registry.outputs.state == 'absent'", upload)
        self.assertIn("continue-on-error: true", upload)
        self.assertIn('test -n "$CARGO_REGISTRY_TOKEN"', upload)
        self.assertIn("cargo +1.89.0 publish --locked --registry crates-io --no-verify", upload)
        self.assertNotRegex(upload, r"\bcargo .*\b(?:install|build|test|package)\b")
        self.assertEqual(self.workflow.count("cargo +1.89.0 publish"), 1)
        self.assertNotIn("cargo login", self.workflow)

    def test_approved_and_regenerated_bytes_checked_before_registry_mutation(self):
        publish = self.jobs["publish"]
        self.assertEqual(publish.count("scripts/release.py verify "), 2)
        self.assertLess(publish.index("scripts/release.py verify"), publish.index("cargo +1.89.0 package"))
        self.assertLess(publish.index('target/package/hydragen-$VERSION.crate'), publish.index("scripts/release.py registry"))
        self.assertLess(publish.index("scripts/release.py registry"), publish.index("cargo +1.89.0 publish"))
        self.assertIn('absent|matching)', publish)
        self.assertIn("Registry state was not definite; publication refused.", publish)

    def test_uncertain_upload_is_reconciled_before_registry_install(self):
        publish = self.jobs["publish"]
        self.assertLess(publish.index("cargo +1.89.0 publish"), publish.index("scripts/release.py confirm-published"))
        self.assertLess(publish.index("scripts/release.py confirm-published"), publish.index('"$cargo_bin" install hydragen'))
        self.assertIn("Upload may already have succeeded; do not blindly republish.", publish)
        self.assertIn("UPLOAD_OUTCOME: ${{ steps.upload.outcome }}", publish)
        self.assertIn('install hydragen --version "=$VERSION" --registry crates-io', publish)

    def test_archive_and_registry_installs_are_isolated_and_smoked(self):
        for name in ("prepare", "publish"):
            job = self.jobs[name]
            self.assertIn('env -i PATH=/usr/bin:/bin HOME="$isolated/home" CARGO_HOME="$isolated/cargo"', job)
            self.assertIn('RUSTC="$rustc_bin" RUSTDOC="$rustdoc_bin"', job)
            self.assertIn('--locked --bin hydragen --root "$isolated/install" --target-dir "$isolated/target"', job)
            self.assertIn('cd "$isolated/work"', job)
            self.assertIn('scripts/check_distribution.py"', job)
        self.assertIn('--path "$isolated/source/hydragen-$VERSION"', self.jobs["prepare"])
        self.assertNotIn("--path . ", self.workflow)

    def test_existing_ci_runs_the_stdlib_test_suite(self):
        ci = (ROOT / ".github/workflows/tests.yml").read_text()
        self.assertIn("python3 -m unittest discover -s tests/release -p 'test_*.py'", ci)


if __name__ == "__main__":
    unittest.main()
