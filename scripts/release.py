#!/usr/bin/env python3
"""Bounded release policy checks; Cargo packaging and publication belong to CI."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time
import tomllib
from urllib.error import HTTPError, URLError
from urllib.parse import quote, urlencode, urlsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener


TOOLCHAIN = "1.89.0"
REF = "refs/heads/main"
HTTP_TIMEOUT = 20
MAX_JSON = 4 * 1024 * 1024
MAX_ARCHIVE = 64 * 1024 * 1024
POLL_ATTEMPTS = 6
POLL_DELAY = 5
WORKFLOWS = {
    "tests.yml": ("Testing", {
        "Run tests on stable Rust", "Run tests on minimum supported Rust",
        "Build and test on Windows (stable and minimum Rust)",
    }, {"push", "workflow_dispatch"}),
    "coverage.yml": ("Coverage", {
        "Generate coverage report", "Check total coverage", "Check changed-line coverage",
    }, {"workflow_dispatch"}),
}


class ReleaseError(Exception):
    """An uncertain or conflicting release state; never permission to publish."""


class StatusError(ReleaseError):
    def __init__(self, status):
        self.status = status
        super().__init__(f"HTTP request failed (status {status})")


class NoRedirect(HTTPRedirectHandler):
    # GitHub credentials must never follow a redirect to another endpoint.
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def require(condition, message):
    if not condition:
        raise ReleaseError(message)


def request(url, *, token=None, data=None, limit=MAX_JSON, redirects=False):
    headers = {"User-Agent": "hydragen-release", "Accept": "application/json"}
    if token:
        headers["Authorization"] = f"Bearer {token}"
        headers["X-GitHub-Api-Version"] = "2022-11-28"
    if data is not None:
        headers["Content-Type"] = "application/json"
    req = Request(url, data=None if data is None else json.dumps(data).encode(),
                  headers=headers, method="GET" if data is None else "POST")
    opener = build_opener() if redirects else build_opener(NoRedirect())
    try:
        with opener.open(req, timeout=HTTP_TIMEOUT) as response:
            require(response.status in (200, 201), "Unexpected HTTP success status")
            result = response.read(limit + 1)
            require(len(result) <= limit, "HTTP response exceeds release resource limit")
            return result
    except HTTPError as error:
        raise StatusError(error.code) from None
    except (URLError, TimeoutError, OSError):
        # Do not print urllib exceptions, headers, bodies, or credentials.
        raise ReleaseError("HTTP transport failed; publication state is uncertain") from None


def decode_json(raw):
    try:
        return json.loads(raw)
    except (ValueError, UnicodeError):
        raise ReleaseError("Invalid JSON release evidence or API response") from None


class GitHub:
    def __init__(self, repository):
        base = os.environ.get("GITHUB_API_URL", "https://api.github.com").rstrip("/")
        parsed = urlsplit(base)
        require(parsed.scheme == "https" and parsed.hostname
                and not parsed.username and not parsed.password
                and not parsed.query and not parsed.fragment, "Invalid GitHub API URL")
        self.base = f"{base}/repos/{repository}"
        self.token = os.environ.get("GH_TOKEN")
        require(bool(self.token), "GH_TOKEN is required for release API checks")

    def get(self, path):
        return decode_json(request(self.base + path, token=self.token))

    def post(self, path, data):
        return decode_json(request(self.base + path, token=self.token, data=data))


def git(*arguments):
    environment = {key: value for key, value in os.environ.items()
                   if not key.startswith("GIT_")}
    environment["GIT_TERMINAL_PROMPT"] = "0"
    try:
        result = subprocess.run(["git", *arguments], capture_output=True, text=True,
                                timeout=15, check=False, env=environment)
    except (OSError, subprocess.TimeoutExpired):
        raise ReleaseError("Read-only Git source check failed or timed out") from None
    require(result.returncode == 0, "Read-only Git source check failed")
    require(len(result.stdout) <= MAX_JSON, "Git output exceeds release resource limit")
    return result.stdout.strip()


def trusted(arguments):
    require(re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", arguments.repository),
            "Expected an owner/repository identity")
    require(re.fullmatch(r"[0-9a-f]{40}", arguments.sha), "Expected a full lowercase source SHA")
    require(re.fullmatch(r"[1-9][0-9]*", arguments.run_id)
            and re.fullmatch(r"[1-9][0-9]*", arguments.attempt),
            "Run and attempt must be positive decimal identifiers")
    expected = {
        "GITHUB_EVENT_NAME": "workflow_dispatch",
        "GITHUB_REF": REF,
        "GITHUB_SHA": arguments.sha,
        "GITHUB_REPOSITORY": arguments.repository,
        "GITHUB_RUN_ID": arguments.run_id,
        "GITHUB_RUN_ATTEMPT": arguments.attempt,
        "GITHUB_WORKFLOW_REF":
            f"{arguments.repository}/.github/workflows/release.yml@{REF}",
        "GITHUB_WORKFLOW_SHA": arguments.sha,
    }
    require(all(os.environ.get(key) == value for key, value in expected.items()),
            "Release must use the original main workflow dispatch, source, run, and attempt")
    require(git("rev-parse", "HEAD") == arguments.sha, "Checkout does not match release SHA")
    require(not git("status", "--porcelain", "--untracked-files=normal"),
            "Release source must be clean (put evidence and artifacts outside tracked source)")


def metadata(version):
    try:
        package = tomllib.loads(Path("Cargo.toml").read_text())["package"]
        locked = tomllib.loads(Path("Cargo.lock").read_text())["package"]
        recipe = Path(".github/workflows/hydragen-badge-check.yml").read_text()
    except (OSError, ValueError, KeyError):
        raise ReleaseError("Cannot read Cargo metadata or candidate recipe") from None
    require(isinstance(version, str) and package.get("name") == "hydragen"
            and package.get("version") == version, "Version must exactly match Cargo.toml")
    # Cargo owns package version syntax; policy inspects only the Cargo-authored value.
    core = version.split("+", 1)[0]
    require(core.split(".", 1)[0].isdigit(), "Cannot interpret Cargo version policy")
    require("-" in core or int(core.split(".", 1)[0]) == 0,
            "Final releases with major >= 1 require stable-release safeguards")
    roots = [item for item in locked
             if item.get("name") == "hydragen" and "source" not in item]
    require(len(roots) == 1 and roots[0].get("version") == version,
            "Cargo.lock root version must match Cargo.toml")
    require(package.get("rust-version") == TOOLCHAIN, "Release toolchain contract changed")
    require(recipe.splitlines()[0] == f"# Reusable recipe release version: {version}"
            and recipe.count(f"install hydragen --version '={version}' --locked") == 1,
            "Candidate recipe version must exactly match Cargo metadata")


def protected(github):
    environment = github.get("/environments/release")
    require(environment.get("name") == "release", "Wrong release environment identity")
    rules = environment.get("protection_rules", [])
    require(any(rule.get("type") == "required_reviewers"
                and isinstance(rule.get("reviewers"), list) and rule["reviewers"]
                for rule in rules), "Existing release environment needs required reviewers")


def ci(github, arguments):
    repository = arguments.repository
    repo = github.get("")
    require(repo.get("full_name") == repository and repo.get("default_branch") == "main",
            "Release repository must have main as its default branch")
    for filename, (name, required_jobs, events) in WORKFLOWS.items():
        workflow = github.get(f"/actions/workflows/{filename}")
        require(workflow.get("path") == f".github/workflows/{filename}"
                and workflow.get("name") == name and workflow.get("state") == "active"
                and isinstance(workflow.get("id"), int), "Untrusted CI workflow identity")
        query = urlencode({"head_sha": arguments.sha, "branch": "main", "per_page": 100})
        listing = github.get(f"/actions/workflows/{filename}/runs?{query}")
        runs = listing.get("workflow_runs", [])
        require(isinstance(runs, list) and listing.get("total_count", 101) <= 100,
                "CI run listing is incomplete")
        trusted_paths = {
            workflow["path"],
            workflow["path"] + "@main",
            workflow["path"] + "@refs/heads/main",
        }
        candidates = [run for run in runs if (
            run.get("workflow_id") == workflow["id"]
            and run.get("path") in trusted_paths
            and run.get("head_sha") == arguments.sha
            and run.get("head_branch") == "main"
            and run.get("event") in events
            and run.get("repository", {}).get("full_name") == repository
            and run.get("head_repository", {}).get("full_name") == repository
        )]
        require(candidates, f"No trusted exact-main-SHA {filename} run")
        # A newer failed/in-progress run must not be hidden by an older success.
        run = max(candidates, key=lambda item: item["id"])
        require(run.get("status") == "completed" and run.get("conclusion") == "success",
                f"Latest trusted {filename} run has not succeeded")
        jobs = github.get(f"/actions/runs/{run['id']}/attempts/{run['run_attempt']}"
                          "/jobs?per_page=100")
        entries = jobs.get("jobs", [])
        require(isinstance(entries, list) and jobs.get("total_count", 101) <= 100,
                "CI job listing is incomplete")
        for job_name in required_jobs:
            matches = [job for job in entries if job.get("name") == job_name]
            require(len(matches) == 1 and matches[0].get("status") == "completed"
                    and matches[0].get("conclusion") == "success"
                    and matches[0].get("head_sha") == arguments.sha,
                    f"Required CI job did not succeed: {job_name}")


def tag_state(github, version, sha):
    try:
        ref = github.get("/git/ref/tags/" + quote("v" + version, safe=""))
    except StatusError as error:
        if error.status == 404:
            return False
        raise
    require(ref.get("ref") == f"refs/tags/v{version}"
            and ref.get("object", {}).get("type") == "commit"
            and ref["object"].get("sha") == sha,
            "Release tag conflicts with source or is not a lightweight commit tag")
    return True


def digest(path):
    require(path.is_file() and not path.is_symlink(), "Expected a regular package archive")
    require(0 < path.stat().st_size <= MAX_ARCHIVE, "Package archive size is outside limits")
    return hashlib.sha256(path.read_bytes()).hexdigest()


def provenance(arguments):
    return {
        "schema": 1, "repository": arguments.repository, "run_id": arguments.run_id,
        "attempt": arguments.attempt, "sha": arguments.sha, "version": arguments.version,
        "tag": "v" + arguments.version, "toolchain": TOOLCHAIN,
    }


def evidence(arguments, *, archive=True):
    raw = arguments.evidence.read_bytes()
    require(len(raw) <= MAX_JSON, "Release evidence exceeds resource limit")
    document = decode_json(raw)
    require(isinstance(document, dict), "Release evidence must be an object")
    expected = provenance(arguments)
    require(all(document.get(key) == value for key, value in expected.items())
            and document.keys() == expected.keys() | {"archive_sha256"},
            "Release evidence differs from original preparation; rerun all jobs")
    require(isinstance(document["archive_sha256"], str)
            and re.fullmatch(r"[0-9a-f]{64}", document["archive_sha256"]),
            "Invalid archive digest in evidence")
    if archive:
        require(digest(arguments.archive) == document["archive_sha256"],
                "Regenerated archive differs from approved preparation")
    return document


def registry(version, expected):
    endpoint = "https://crates.io/api/v1/crates/hydragen/" + quote(version, safe="")
    try:
        info = decode_json(request(endpoint))
    except StatusError as error:
        if error.status == 404:
            return "absent"
        raise
    value = info.get("version", {})
    require(value.get("num") == version and value.get("crate") == "hydragen",
            "Registry version endpoint returned a different identity")
    archive = request(
        f"https://static.crates.io/crates/hydragen/hydragen-{quote(version, safe='')}.crate",
        limit=MAX_ARCHIVE, redirects=False)
    require(hashlib.sha256(archive).hexdigest() == expected,
            "Published archive differs from approved bytes; do not tag or republish")
    return "matching"


def confirm(version, expected):
    for attempt in range(POLL_ATTEMPTS):
        try:
            if registry(version, expected) == "matching":
                return
        except StatusError as error:
            if error.status not in (404, 429, 500, 502, 503, 504):
                raise
        if attempt + 1 < POLL_ATTEMPTS:
            time.sleep(POLL_DELAY)
    raise ReleaseError("Registry confirmation timed out; upload may have succeeded. "
                       "Retry the original run, never upload again in this invocation")


def execute(arguments):
    trusted(arguments)
    metadata(arguments.version)
    github = GitHub(arguments.repository)
    if arguments.command == "prepare":
        require(bool(arguments.archive) == bool(arguments.evidence),
                "Final prepare requires both --archive and --evidence")
        protected(github)
        ci(github, arguments)
        tag_state(github, arguments.version, arguments.sha)
        if arguments.archive:
            document = provenance(arguments) | {"archive_sha256": digest(arguments.archive)}
            arguments.evidence.parent.mkdir(parents=True, exist_ok=True)
            with arguments.evidence.open("x") as output:
                output.write(json.dumps(document, sort_keys=True, indent=2) + "\n")
            print("Prepared Hydragen release")
            for label, key in (
                ("Version", "version"), ("Repository", "repository"), ("Source", "sha"),
                ("Tag", "tag"), ("Run", "run_id"), ("Preparation attempt", "attempt"),
                ("Toolchain", "toolchain"), ("Archive SHA-256", "archive_sha256"),
            ):
                print(f"{label}: {document[key]}")
        return
    document = evidence(arguments, archive=arguments.command != "tag")
    if arguments.command == "verify":
        protected(github)
        ci(github, arguments)
        tag_state(github, arguments.version, arguments.sha)
    elif arguments.command == "registry":
        print(registry(arguments.version, document["archive_sha256"]))
    elif arguments.command == "confirm-published":
        confirm(arguments.version, document["archive_sha256"])
    elif arguments.command == "tag":
        # Tagging has no Cargo secret, build, archive, or environment API dependency.
        confirm(arguments.version, document["archive_sha256"])
        if not tag_state(github, arguments.version, arguments.sha):
            try:
                github.post("/git/refs", {"ref": f"refs/tags/v{arguments.version}",
                                          "sha": arguments.sha})
            except ReleaseError:
                # A race/ambiguous response is safe only after an exact readback.
                if not tag_state(github, arguments.version, arguments.sha):
                    raise
            require(tag_state(github, arguments.version, arguments.sha),
                    "Created release tag could not be verified")


def parser():
    root = argparse.ArgumentParser(description=__doc__)
    commands = root.add_subparsers(dest="command", required=True)
    for name in ("prepare", "verify", "registry", "confirm-published", "tag"):
        command = commands.add_parser(name)
        for option in ("version", "sha", "repository", "run-id", "attempt"):
            command.add_argument("--" + option, required=True)
        command.add_argument("--archive", type=Path,
                             required=name not in ("prepare", "tag"))
        command.add_argument("--evidence", type=Path, required=name != "prepare")
    return root


def main(argv=None):
    try:
        execute(parser().parse_args(argv))
        return 0
    except (ReleaseError, OSError, ValueError, KeyError, TypeError, AttributeError):
        # No raw exceptions: transport and subprocess payloads may contain secrets.
        error = sys.exc_info()[1]
        message = str(error) if isinstance(error, ReleaseError) else "Malformed or unreadable release input"
        token = os.environ.get("GH_TOKEN")
        if token:
            message = message.replace(token, "[redacted]")
        print(f"Release refused: {message}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
