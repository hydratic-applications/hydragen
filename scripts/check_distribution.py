#!/usr/bin/env python3
"""Smoke-check a prepared Cargo archive and its separately installed CLI."""

import argparse
import base64
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import stat
import subprocess
import tarfile
import tempfile
import tomllib
from urllib.parse import urlencode


def run(arguments, directory, environment):
    return subprocess.run(
        arguments, cwd=directory, env=environment, capture_output=True,
        text=True, timeout=30, check=False,
    )


def snapshot(directory):
    return {
        str(path.relative_to(directory)): (
            stat.S_IMODE(path.stat().st_mode),
            path.read_bytes() if path.is_file() else None,
        )
        for path in [directory, *sorted(directory.rglob("*"))]
    }


def check(archive, binary):
    with tarfile.open(archive, "r:gz") as package:
        files = {}
        for member in package.getmembers():
            path = PurePosixPath(member.name)
            if path.is_absolute() or ".." in path.parts or len(path.parts) < 2:
                raise RuntimeError(f"Unexpected archive path: {member.name}")
            relative = str(PurePosixPath(*path.parts[1:]))
            if member.isfile():
                if relative in files:
                    raise RuntimeError(f"Duplicate archive member: {relative}")
                files[relative] = package.extractfile(member).read()
            elif not member.isdir():
                raise RuntimeError(f"Unexpected archive member type: {member.name}")
        required = {
            "Cargo.toml", "Cargo.lock", "build.rs", "src/main.rs", "src/lib.rs",
            "schemas/layer-manifest.schema.json", "docs/assets/hydragen-icon.svg",
            "templates/badges/check.yml", "templates/badges/caller.yml",
            "LICENSE", "THIRD_PARTY_NOTICES.md",
        }
        missing = required - files.keys()
        if missing:
            raise RuntimeError(f"Missing package assets: {sorted(missing)}")
        if any(name.startswith(("openspec/", ".opencode/", ".slim/")) for name in files):
            raise RuntimeError("Planning or agent files leaked into the package")
        version = tomllib.loads(files["Cargo.toml"].decode())["package"]["version"]
        icon = base64.b64encode(files["docs/assets/hydragen-icon.svg"]).decode("ascii")

    git = shutil.which("git")
    if git is None:
        raise RuntimeError("Git is required to create the disposable checker fixture")
    environment = {key: value for key, value in os.environ.items()
                   if not key.startswith("GIT_")}
    environment.update(GIT_CONFIG_NOSYSTEM="1", CI="true", NO_COLOR="1")
    with tempfile.TemporaryDirectory(prefix="hydragen-distribution-") as temporary:
        root = Path(temporary)
        config = root / "empty.gitconfig"
        config.write_text("")
        environment["GIT_CONFIG_GLOBAL"] = str(config)
        empty = root / "empty-template"
        empty.mkdir()
        repo = root / "fixture"
        repo.mkdir()
        environment["GIT_TEMPLATE_DIR"] = str(empty)
        initialized = run([git, "init", "--quiet", str(repo)], root, environment)
        if initialized.returncode:
            raise RuntimeError(f"Fixture Git init failed: {initialized.stderr}")
        result = run([str(binary), "--version"], root, environment)
        if result.returncode or result.stdout.strip() != version:
            raise RuntimeError(f"Installed version mismatch: {result.stdout!r} {result.stderr!r}")
        (repo / "layer.json").write_text(json.dumps({
            "name": "distribution-fixture", "hydragen": f"={version}",
        }) + "\n")

        def badge(declaration):
            query = urlencode({
                "message": declaration, "label": "Hydragen", "style": "flat",
                "labelColor": "20262e", "color": "20262e",
                "logo": f"data:image/svg+xml;base64,{icon}",
            })
            return ("[![Declared Hydragen support]"
                    f"(https://img.shields.io/static/v1?{query})]"
                    "(https://github.com/hydratic-applications/hydragen)\n")

        matching = badge(f"={version}")
        cases = {
            "matching": matching,
            "stale": badge("=999999999999999999999.0.0"),
            "missing": "# No badge\n",
            "ambiguous": matching + matching,
        }
        for name, readme in cases.items():
            (repo / "README.md").write_text(readme)
            before = snapshot(repo)
            result = run([str(binary), "--non-interactive", "repo", "check", "badge"],
                         repo, environment)
            expected = 0 if name == "matching" else 1
            if result.returncode != expected:
                raise RuntimeError(
                    f"{name}: expected exit {expected}, got {result.returncode}\n"
                    f"{result.stdout}{result.stderr}")
            if snapshot(repo) != before:
                raise RuntimeError(f"{name}: checker modified the fixture repository")
            print(f"{name}: passed (exit {expected}, repository unchanged)")
    print(f"Package assets and installed Hydragen {version}: passed")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, help="Prepared hydragen .crate archive")
    parser.add_argument("binary", type=Path, help="CLI installed from that archive")
    arguments = parser.parse_args()
    check(arguments.archive.resolve(strict=True), arguments.binary.resolve(strict=True))


if __name__ == "__main__":
    main()
