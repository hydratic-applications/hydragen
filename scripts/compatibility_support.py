"""Offline schema, version and committed-evidence primitives.

Version syntax belongs solely to the maintained layer manifest schema. Splitting
below interprets validated strings; it is deliberately not an acceptance parser.
"""

from __future__ import annotations

import importlib.metadata
import json
import os
from pathlib import Path, PurePosixPath
import signal
import resource
import subprocess
import struct
import sys
import tempfile
import threading
import tomllib

try:
    import jsonschema
    from referencing import Registry, Resource
except ImportError as error:
    raise SystemExit(
        "Compatibility setup: use an isolated environment with "
        "scripts/requirements-compatibility.txt installed before running offline."
    ) from error


class CheckError(Exception):
    """Invalid input, missing evidence, or failed semantic contract."""


MAX_BYTES = 2 * 1024 * 1024
LAYER_URI = "https://hydragen.dev/schemas/layer-manifest.schema.json"


def strict_json(data):
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise CheckError(f"Duplicate JSON key: {key}")
            result[key] = value
        return result

    def nonfinite(value):
        raise CheckError(f"Non-JSON number: {value}")

    try:
        if len(data) > MAX_BYTES:
            raise CheckError("JSON input exceeds 2 MiB limit")
        return json.loads(data, object_pairs_hook=pairs, parse_constant=nonfinite)
    except (ValueError, UnicodeError, RecursionError) as error:
        raise CheckError(f"Invalid JSON: {error}") from error


def read_bytes(path):
    path = Path(path)
    if path.is_symlink() or not path.is_file():
        raise CheckError(f"Expected regular evidence file: {path}")
    with path.open("rb") as stream:
        data = stream.read(MAX_BYTES + 1)
    if len(data) > MAX_BYTES:
        raise CheckError(f"Evidence exceeds 2 MiB: {path}")
    return data


def run_bounded(args, *, cwd, timeout=5, env=None):
    """Keep an owned, live supervisor as group leader until the final signal.

    A zombie leader is insufficient on macOS: killpg can return EPERM when no
    live members remain. A maintained supervisor reports the candidate's status
    then blocks on our private control pipe, retaining this process-group ID
    until we signal it. We never poll/wait/reap the leader before that signal.
    """
    with tempfile.TemporaryFile() as stdout, tempfile.TemporaryFile() as stderr:
        def limits():
            resource.setrlimit(resource.RLIMIT_FSIZE, (MAX_BYTES, MAX_BYTES))
            resource.setrlimit(resource.RLIMIT_CPU, (10, 10))
        status_read, status_write = os.pipe()
        control_read, control_write = os.pipe()
        try:
            process = subprocess.Popen(
                [
                    sys.executable, "-I", str(Path(__file__).with_name("compatibility_process.py")),
                    str(control_read), str(status_write), *[str(arg) for arg in args],
                ], cwd=cwd, env=env,
                stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
                start_new_session=True, preexec_fn=limits,
                pass_fds=(control_read, status_write),
            )
        except BaseException:
            for descriptor in (status_read, status_write, control_read, control_write):
                os.close(descriptor)
            raise
        os.close(status_write)
        os.close(control_read)
        observed = threading.Event()
        observation = []
        def observe():
            try:
                data = b""
                while len(data) < 4:
                    part = os.read(status_read, 4 - len(data))
                    if not part:
                        break
                    data += part
                observation.append(data)
            except OSError as error:
                observation.append(error)
            finally:
                observed.set()
        observer = threading.Thread(target=observe, daemon=True)
        observer.start()
        try:
            if not observed.wait(timeout):
                raise CheckError(f"Timed out after {timeout}s: {args[0]}")
            if isinstance(observation[0], OSError):
                raise CheckError(f"Subprocess status observation failed: {observation[0]}")
            if len(observation[0]) != 4:
                raise CheckError("Owned process-group supervisor exited before reporting candidate status")
            status = struct.unpack("!i", observation[0])[0]
        finally:
            # The normal leader is still alive and blocked on control_read.
            # No Popen.poll/wait or reaping wait has occurred.
            cleanup_error = None
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            except OSError as error:
                cleanup_error = error
            try:
                observer.join(timeout=2)
                try:
                    process.wait(timeout=2)
                except subprocess.TimeoutExpired as error:
                    raise CheckError("Owned subprocess supervisor could not be reaped after cleanup") from error
                if observer.is_alive():
                    raise CheckError("Subprocess status observer did not finish after cleanup")
                if cleanup_error is not None:
                    raise CheckError(f"Owned process-group cleanup failed: {cleanup_error}")
            finally:
                os.close(status_read)
                os.close(control_write)
        for stream in (stdout, stderr):
            if stream.tell() >= MAX_BYTES:
                raise CheckError(f"Subprocess output exceeds 2 MiB: {args[0]}")
            stream.seek(0)
        if status < 0:
            raise CheckError(f"Subprocess terminated by signal {-status}: {args[0]}")
        return status, stdout.read(), stderr.read()


class Schemas:
    def __init__(self, root):
        if importlib.metadata.version("jsonschema") != "4.25.1":
            raise CheckError("Compatibility setup requires jsonschema==4.25.1")
        self.layer = strict_json(read_bytes(Path(root) / "schemas/layer-manifest.schema.json"))
        # Retrieval is refused; only bundled resources can resolve.
        def refuse(uri):
            raise CheckError(f"External schema retrieval is forbidden: {uri}")
        self.registry = Registry(retrieve=refuse).with_resource(
            LAYER_URI, Resource.from_contents(self.layer)
        )
        self.schemas = {}
        for name in ("versioning-assessment", "compatibility-corpus"):
            schema = strict_json(read_bytes(Path(root) / f"schemas/{name}.schema.json"))
            jsonschema.Draft202012Validator.check_schema(schema)
            self.schemas[name] = schema
        jsonschema.Draft202012Validator.check_schema(self.layer)
        for name in ("exactVersion", "releaseVersion", "compatibility"):
            if name not in self.layer.get("$defs", {}):
                raise CheckError(f"Maintained layer manifest schema is missing $defs/{name}")

    def validate(self, value, name):
        schema = self.schemas.get(name)
        if schema is None:
            schema = {"$ref": f"{LAYER_URI}#/$defs/{name}"}
        try:
            jsonschema.Draft202012Validator(
                schema, registry=self.registry,
                format_checker=jsonschema.FormatChecker(),
            ).validate(value)
        except Exception as error:
            raise CheckError(f"{name} validation failed: {error}") from error
        return value

    def version(self, text, release=False):
        return Version(self.validate(text, "releaseVersion" if release else "exactVersion"))

    def requirement(self, text):
        self.validate(text, "compatibility")
        if text.startswith("="):
            return Requirement(self.version(text[1:]), None)
        lower, upper = text[2:].split()
        lower, upper = self.version(lower, True), self.version(upper[1:], True)
        if lower.compare(upper) >= 0:
            raise CheckError(f"Empty or reversed compatibility bounds: {text}")
        return Requirement(lower, upper)


def digit_compare(left, right):
    return (len(left) > len(right)) - (len(left) < len(right)) or (left > right) - (left < right)


def increment(text):
    digits = list(text)
    for index in range(len(digits) - 1, -1, -1):
        if digits[index] != "9":
            digits[index] = chr(ord(digits[index]) + 1)
            return "".join(digits)
        digits[index] = "0"
    return "1" + "".join(digits)


class Version:
    """Construct only after schema validation, including in tests."""
    def __init__(self, text):
        self.text = text
        precedence = text.split("+", 1)[0]
        core, separator, pre = precedence.partition("-")
        self.core = tuple(core.split("."))
        self.pre = tuple(pre.split(".")) if separator else ()

    def compare(self, other):
        for left, right in zip(self.core, other.core):
            result = digit_compare(left, right)
            if result:
                return result
        if not self.pre or not other.pre:
            return bool(other.pre) - bool(self.pre)
        for left, right in zip(self.pre, other.pre):
            if left == right:
                continue
            ln, rn = left.isascii() and left.isdigit(), right.isascii() and right.isdigit()
            if ln and rn:
                return digit_compare(left, right)
            if ln != rn:
                return -1 if ln else 1
            return (left > right) - (left < right)
        return (len(self.pre) > len(other.pre)) - (len(self.pre) < len(other.pre))

    @property
    def stable(self):
        return self.core[0] != "0" and not self.pre

    def init_default(self):
        if not self.stable:
            return "=" + self.text
        return f">={'.'.join(self.core)} <{increment(self.core[0])}.0.0"


class Requirement:
    def __init__(self, lower, upper):
        self.lower, self.upper = lower, upper

    def matches(self, version):
        if self.upper is None:
            return self.lower.compare(version) == 0
        return not version.pre and self.lower.compare(version) <= 0 and version.compare(self.upper) < 0


def safe_path(text):
    path = PurePosixPath(text)
    if (
        not text or path.is_absolute() or ".." in path.parts or "." in path.parts
        or str(path) != text or "\\" in text or "\0" in text
        or any(part == ".git" for part in path.parts)
    ):
        raise CheckError(f"Unsafe corpus/evidence path: {text!r}")
    return path


def package_version(data):
    try:
        return tomllib.loads(data.decode("utf-8"))["package"]["version"]
    except (ValueError, KeyError, UnicodeError) as error:
        raise CheckError(f"Cannot read package.version: {error}") from error


class GitObjects:
    """Read data at one explicit immutable commit; never execute its helpers."""
    def __init__(self, repo, commit, *, candidate_root=None):
        if not commit or len(commit) not in (40, 64) or any(c not in "0123456789abcdef" for c in commit):
            raise CheckError("Evidence requires a full lowercase immutable commit SHA")
        self.repo, self.commit = Path(repo).resolve(), commit
        # Ignore caller routing overrides and replace objects.
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.env.update(
            GIT_NO_REPLACE_OBJECTS="1", GIT_CONFIG_NOSYSTEM="1",
            GIT_CONFIG_GLOBAL=os.devnull, GIT_TERMINAL_PROMPT="0",
            GIT_NO_LAZY_FETCH="1", GIT_OPTIONAL_LOCKS="0",
            GIT_ALLOW_PROTOCOL="", GIT_GRAFT_FILE=os.devnull,
        )
        if candidate_root is not None:
            effective = self.git("rev-parse", "--show-toplevel").decode().removesuffix("\n")
            if Path(effective).resolve() != Path(candidate_root).resolve():
                raise CheckError("Effective candidate Git working-tree root differs from --candidate-root")
        if self.git("cat-file", "-t", commit).strip() != b"commit":
            raise CheckError(f"Evidence object is not a commit: {commit}")

    def git(self, *args):
        # Reads must not execute repository-configured conveniences or open a
        # transport, including a promisor remote's implicit lazy fetch.
        controls = [
            "-c", "core.fsmonitor=false", "-c", "core.hooksPath=" + os.devnull,
            "-c", "core.untrackedCache=false", "-c", "diff.external=",
            "-c", "protocol.allow=never", "-c", "credential.helper=",
            "-c", "core.pager=cat", "-c", "core.attributesFile=" + os.devnull,
            "-c", "core.commitGraph=false",
        ]
        status, output, error = run_bounded(
            ["git", "--no-pager", "--no-replace-objects", *controls, *args], cwd=self.repo, env=self.env,
        )
        if status:
            raise CheckError(f"Committed evidence unavailable at {self.commit}: {error.decode(errors='replace').strip()}")
        return output

    def read(self, path):
        safe_path(path)
        # Refuse committed symlink blobs instead of interpreting their text.
        entry = self.git("ls-tree", self.commit, "--", path).split(b"\t", 1)[0]
        if not entry.startswith(b"100644 blob ") and not entry.startswith(b"100755 blob "):
            raise CheckError(f"Missing/non-regular committed evidence: {path} at {self.commit}")
        return self.git("show", f"{self.commit}:{path}")

    def paths(self, prefix):
        return [
            item.decode("utf-8") for item in
            self.git("ls-tree", "-r", "--name-only", "-z", self.commit, "--", prefix).split(b"\0") if item
        ]

    def history_since(self, baseline):
        """Require complete local ancestry; never retrieve missing history."""
        if self.git("rev-parse", "--is-shallow-repository").strip() != b"false":
            raise CheckError("Stable aggregation requires complete local history, not a shallow repository")
        if self.git("cat-file", "-t", baseline).strip() != b"commit":
            raise CheckError("Stable baseline commit is unavailable in candidate local history")
        try:
            self.git("merge-base", "--is-ancestor", baseline, self.commit)
        except CheckError as error:
            raise CheckError("Stable baseline must be an available local ancestor of candidate HEAD") from error
        commits = self.git("rev-list", "--max-count=2049", "--reverse", f"{baseline}..{self.commit}").splitlines()
        if len(commits) > 2048:
            raise CheckError("Stable aggregation exceeds the 2048-commit review bound; human decision required")
        return [commit.decode("ascii") for commit in commits]
