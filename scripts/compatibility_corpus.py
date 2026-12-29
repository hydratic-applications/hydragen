"""Bounded, data-only init/add contracts executed against the candidate binary."""

from __future__ import annotations

import json
import os
from pathlib import Path
import tempfile
import tomllib

from compatibility_support import (
    CheckError, read_bytes, run_bounded, safe_path, strict_json,
)


def corpus(data, schemas):
    value = strict_json(data)
    schemas.validate(value, "compatibility-corpus")
    seen = set()
    for case in value["cases"]:
        if case["id"] in seen:
            raise CheckError(f"Duplicate corpus case ID: {case['id']}")
        seen.add(case["id"])
        schemas.version(case["introduced"], True)
        schemas.requirement(case["support"])
        for path in (
            *case["files"], *case["expect"]["documents"],
            *case["expect"]["unchanged"], *case["expect"]["absent"],
        ):
            safe_path(path)
        if case["command"]["operation"] == "add":
            for path in case["command"]["sources"]:
                if not path.startswith("./"):
                    raise CheckError("Corpus add sources must be explicit ./ paths inside the fixture")
                safe_path(path[2:])
        if not (case["expect"]["documents"] or case["expect"]["unchanged"] or case["expect"]["absent"]):
            raise CheckError(f"Case has no state assertions: {case['id']}")
        for path in case["expect"]["unchanged"]:
            if path not in case["files"]:
                raise CheckError(f"Unchanged assertion has no input: {path}")
        for path in case["expect"]["documents"]:
            if Path(path).suffix not in (".json", ".toml"):
                raise CheckError("Decoded corpus documents must use JSON or TOML")
        if set(case["expect"]["absent"]) & (set(case["files"]) | set(case["expect"]["documents"])):
            raise CheckError(f"Contradictory file assertions: {case['id']}")
        if case["expect"].get("generatedCompatibility") and (
            case["command"]["operation"] != "init" or case["expect"]["exit"] != "success"
        ):
            raise CheckError("Generated compatibility assertions are only valid for successful init")
    return value["cases"]


def select(cases, schemas, target):
    # "introduced" names the planned first final release for a contract. A
    # prerelease of that core can exercise it, but support matching below still
    # uses the real prerelease version and therefore requires exact support.
    introduction_target = schemas.version(".".join(target.core), True) if target.pre else target
    selected = [
        case for case in cases
        if schemas.version(case["introduced"], True).compare(introduction_target) <= 0
        and schemas.requirement(case["support"]).matches(target)
    ]
    if not selected:
        raise CheckError(f"Empty applicable corpus selection for {target.text}")
    return selected


def retain(previous, proposed):
    by_id = {case["id"]: case for case in proposed}
    for case in previous:
        if semantic_json(by_id.get(case["id"])) != semantic_json(case):
            raise CheckError(f"Established corpus case removed or altered: {case['id']}")


def semantic_json(value):
    # Python's equality treats False == 0 and True == 1. Contracts must retain
    # JSON value types as well as data, independently of object-member order.
    return json.dumps(value, sort_keys=True, ensure_ascii=False, allow_nan=False)


def clean_environment(root):
    # Do not pass credentials, runtime override attempts, or developer identity.
    return {
        "PATH": os.defpath, "HOME": str(root), "XDG_CONFIG_HOME": str(root),
        "CI": "true", "NO_COLOR": "1", "TERM": "dumb",
        "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull,
        "GIT_TERMINAL_PROMPT": "0",
    }


def execute_case(case, binary, version=None):
    with tempfile.TemporaryDirectory(prefix="hydragen-contract-") as temporary:
        root = Path(temporary)
        work = root / "work"
        work.mkdir()
        for relative, text in case["files"].items():
            path = work / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text.encode("utf-8"))
        command = case["command"]
        args = [binary, "--non-interactive", command["operation"]]
        if command["operation"] == "init":
            args += ["--name", command["name"], "--format", command["format"]]
        else:
            args += command["sources"]
            if "answers" in command:
                args += ["--answers", json.dumps(command["answers"], ensure_ascii=False)]
        status, stdout, stderr = run_bounded(args, cwd=work, env=clean_environment(root))
        success = case["expect"]["exit"] == "success"
        if (status == 0) != success:
            raise CheckError(
                f"{case['id']}: expected {case['expect']['exit']}, got exit {status}: "
                f"{stderr.decode(errors='replace')[:1000]}"
            )
        if not success and stdout:
            raise CheckError(f"{case['id']}: refusal emitted success output")
        if not success and not stderr:
            raise CheckError(f"{case['id']}: refusal had no diagnostic on stderr")
        for fragment in case["expect"].get("stderrContains", []):
            if fragment.encode("utf-8") not in stderr:
                raise CheckError(f"{case['id']}: required diagnostic fragment missing: {fragment!r}")
        for relative, expected in case["expect"]["documents"].items():
            path = work / relative
            raw = read_bytes(path)
            actual = tomllib.loads(raw.decode()) if path.suffix == ".toml" else strict_json(raw)
            if case["expect"].get("generatedCompatibility"):
                if not isinstance(actual, dict) or version is None or actual.pop("hydragen", None) != version.init_default():
                    raise CheckError(f"{case['id']}: init 'hydragen' declaration does not reflect executable version")
            if semantic_json(actual) != semantic_json(expected):
                raise CheckError(f"{case['id']}: decoded state differs: {relative}")
        changed = set(case["expect"]["documents"])
        # Every unlisted input is immutable, not merely explicitly named ones.
        for relative, text in case["files"].items():
            if relative not in changed or relative in case["expect"]["unchanged"]:
                if read_bytes(work / relative) != text.encode():
                    raise CheckError(f"{case['id']}: input changed: {relative}")
        for relative in case["expect"]["absent"]:
            if os.path.lexists(work / relative):
                raise CheckError(f"{case['id']}: forbidden path created: {relative}")
        allowed = set(case["files"]) | changed
        allowed_directories = {
            parent.as_posix() for relative in allowed for parent in Path(relative).parents
        }
        for path in work.rglob("*"):
            if path.is_symlink():
                raise CheckError(f"{case['id']}: unexpected symlink: {path}")
            if path.is_file() and path.relative_to(work).as_posix() not in allowed:
                raise CheckError(f"{case['id']}: unexpected file/staging output: {path.name}")
            if path.is_dir() and path.relative_to(work).as_posix() not in allowed_directories:
                raise CheckError(f"{case['id']}: unexpected directory/staging output: {path.name}")


def run_cases(cases, binary, *, version=None):
    if not cases:
        raise CheckError("Refusing empty contract execution")
    for case in cases:
        execute_case(case, binary, version)
