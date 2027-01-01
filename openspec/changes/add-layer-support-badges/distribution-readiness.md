# Badge distribution readiness

## Current decision

**Installation activation is blocked.** No published Hydragen package version
or public version-tagged reusable-workflow commit has been established.
The installation frontends are implemented and locally verified, but that does
not establish published distribution. Keep `repo install badge` explicitly
unavailable until the distribution prerequisites are met. Do not publish tooling,
substitute a moving reference, or install an unusable caller to bypass this gate.

This does not prevent using the implemented local check/refresh commands.
It does prevent claiming that the planned reusable CI or required-check setup
is available.

## Read-only observations — 30 December 2026

- The official [crates.io package API](https://crates.io/api/v1/crates/hydragen)
  returned HTTP 404. No exact published version or downloadable package was
  established by this observation.
- The official [GitHub releases API](https://api.github.com/repos/hydratic-applications/hydragen/releases)
  returned `[]`.
- The official [GitHub tags API](https://api.github.com/repos/hydratic-applications/hydragen/tags)
  returned `[]`. No public version tag, corresponding full commit SHA, or
  reusable-workflow contents at that release identity were established.

These are observations of the responses visible during this check, not proof
about unpublished work, future releases, ownership of a registry name, or
private provider state. No publication, authentication change or remote mutation
was performed.

## Coordination update — 31 December 2026

The orchestrating session reports a further read-only check of the same official
endpoints today: crates.io returned HTTP 404, and GitHub releases and tags each
returned `[]`. No usable package version, tagged recipe SHA, or packaged-tool
behaviour was established. This documentation pass performed no network checks;
the observation is attributed to that session, not an independent verification.

Production installation remains blocked. Private frontend and helper work is
ongoing, not a completed installation path. Earlier passing test runs below are
historical evidence for their respective increments, not a current full-suite
pass. The latest coordinated report includes a clipboard cleanup/live-child
uncertainty failure in the binary suite. The 14B1 source has been accepted,
with risk review still pending. Neither report establishes production readiness.

## Subsequent local frontend verification — 31 December 2026

The orchestrating session subsequently reports accepted explicit-install
verification with **one passing parent test exercising 28 native fixture
scenarios** and eight developer-experience captures, and guided-init verification
with **one passing parent test exercising 16 native fixture scenarios** and eight
developer-experience captures. These are local fixtures, not live integration
tests. The strict macOS state guard passed, and the complete frontend source
review was accepted. These results supersede the earlier
incomplete-frontend status above, not the dated failure observations or missing
distribution evidence.

The private frontend gate passes provided release parameters through unchanged.
`production_distribution()` still returns `None`, so production installation
remains closed. A private passthrough is not evidence of a published package or
public tagged workflow identity. No live required-rule API acceptance, desktop
clipboard, publication, or hosted CI verification is claimed. Final regression, Windows,
and lint verification remain separate from these targeted local results.

## Requirements established by inspection

Before enabling installation, identify one exact published package version and
one public version tag whose full commit contains the maintained reusable recipe.
Check the contents at that immutable identity; the existence of a tag alone
does not prove that the recipe exists or invokes the intended checker.

The recipe must select its Cargo/Rust toolchain deliberately. The checkout's
minimum Rust version, 1.89.0, is a local build/test compatibility floor, not an
already selected production CI toolchain or a promise about later dependencies.

The [Cargo 1.89 install reference](https://doc.rust-lang.org/1.89.0/cargo/commands/cargo-install.html#dealing-with-the-lockfile)
states that installation normally recomputes dependencies and that `--locked`
uses the packaged lockfile if available. Its
[configuration-discovery section](https://doc.rust-lang.org/1.89.0/cargo/commands/cargo-install.html#configuration-discovery)
distinguishes registry installation from `--path`: registry installation ignores
local project configuration, while `--path` can read configuration from that
project. The
[current reference](https://doc.rust-lang.org/cargo/commands/cargo-install.html#dealing-with-the-lockfile)
describes a different default lockfile policy. Therefore record and test the
chosen toolchain's actual behaviour rather than infer it from an unversioned
manual or the `--locked` flag alone.

For the selected published package, inspect the archive for its lockfile, required
schemas and artwork. Verify installation and checker behaviour with the selected
Cargo version. Missing or unexpectedly resolved lockfile inputs are not acceptable
evidence of a reproducible packaged installation. A successful checkout build
does not establish this package contract.

Build/install and toolchain setup must not run PR-controlled scripts, actions,
toolchain overrides, Cargo configuration, compiler wrappers or build-cache inputs.
Use a trusted working directory and deliberately controlled Cargo/Rust environment
and cache policy. Obtain tooling from the established published source, not the
PR checkout. Only after trusted tool preparation should the checker read the
same-commit layer manifest and README as data.

The installed caller must use the full SHA of the established tagged recipe,
read-only permissions and no inherited secrets or persisted checkout credentials.
Preserve existing recognised pins on ordinary repeats. Updating pins remains an
explicit maintenance action, not a latest-version lookup or automatic upgrade.

## Behaviour verified by execution

Earlier local locked Rust 1.89.0 builds and tests, offline check/refresh behaviour,
and macOS terminal/process fixtures are recorded in [verification.md](verification.md).
They do **not** verify a downloaded published package, registry installation,
packaged-lockfile handling, production reusable-workflow execution, private
rendering, or required-rule API acceptance.

No package installation or workflow execution was attempted in this readiness
increment. Those checks remain pending because the required published identities
were not established. Task 1.5 and workflow/installation tasks remain incomplete.
