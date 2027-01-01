# Distribution verification

## Preparation — 31 December 2026

The OpenSpec change passes strict validation. Distribution implementation is in
progress; no package, tag, workflow, or fixture-repository changes have been
published.

Parent PR #36 at `34867f691d2627d506a7f6ebbf475699ddfa1d6a` has completed
hosted checks:

- MSRV passed.
- Stable Rust's Rust tests passed, but the Python coverage-policy suite failed
  because three tracked `src/interaction/*_tests.rs` paths are filtered by the
  pinned coverage exporter.
- Coverage generation failed in the workflow-behavior fixture's no-write
  snapshot assertion.
- Windows reported failures in badge file identity/path tests, a diagnostic path
  expectation, Git fixtures, artwork bytes, and workflow mutation fixtures.
  Their causes are not yet all established. Cross-compilation was not evidence
  that these runtime tests passed.

Sources:
[testing run](https://github.com/hydratic-applications/hydragen/actions/runs/52908240954)
and [coverage run](https://github.com/hydratic-applications/hydragen/actions/runs/52908240928).
Task 1.1 remains incomplete; these are release blockers, not permission to weaken
the tests or claim the candidate is green.

The public crates.io package endpoint returned HTTP 404 on this check. This
establishes neither ownership nor permission to publish the package name.

Cargo metadata now declares the repository and README, with an explicit package
file set covering Rust sources, the build script, lockfile, maintained schema,
badge templates, documentation/artwork, and licence notices. OpenSpec and agent
configuration are excluded from that file set. Archive verification and
installation tests are pending.

The first local `cargo +1.89.0 package --locked --allow-dirty --no-verify`
completed: 117 archive members, 818,233 bytes compressed, with no planning/agent
files. Archive SHA-256:
`aa4a8114781ce871f4444087e17ddcf715b5c768b7994d7d261d01ad22146157`.
This archive includes uncommitted package metadata changes on top of `34867f6`;
it is not a clean, approved release artifact.

`scripts/check_distribution.py` now checks required archive assets and the
separately installed executable's version, then runs matching/stale/missing/
ambiguous cases in a disposable Git repository and asserts no file/permission
changes. It does not install or publish tooling itself.

A release-profile install from the extracted archive passed under resource
admission with Rust/Cargo 1.89.0, `--locked`, and fresh HOME/Cargo/target directories,
without inherited compiler wrappers or project Cargo configuration.
The installed executable reports `0.1.0`; matching checks passed with exit 0 and
stale/missing/ambiguous checks each failed with exit 1. All four cases left the
fixture repository's file contents and permissions unchanged. Required archive
assets passed inspection.

Tasks 1.2 and 1.3 are complete. This is local archive verification, not registry
or hosted-workflow verification. The install log and archive inventory are
retained in the approved temporary `hydragen-distribution-install-1` and
`hydragen-distribution-local` directories. Parent CI blockers keep task 1.1 open;
publication and subsequent release steps remain incomplete.

## CI corrections in progress

The Windows log's embedded icon contains three CR bytes and 893 bytes total;
removing CR from CRLF matches the original 890-byte artwork exactly. Narrow Git
attributes now preserve LF checkout for that icon, the two workflow templates,
and the candidate public recipe. Original artwork/template contents are unchanged.
Workflow mutation fixtures now assert that each intended mutation actually
applies, with explicit valid/invalid CRLF input coverage.

Windows snapshot identity previously compared creation timestamps instead of
native file identifiers. The correction now uses handle-bound volume/file IDs
and fails closed on identity-query errors. It adds the filesystem API feature
to the existing Windows dependency, not a new dependency version or MSRV.

The public reusable workflow has been materialised for candidate `0.1.0`, matching
the existing package version. It is uncommitted/unpublished and is not an approved
release identity. New distribution tests compare its entire executable body to
the maintained template. The manual release guide is drafted; published install
and hosted-run documentation still await actual release evidence.

## Local repair verification

The combined source review accepted the three repair lanes, candidate workflow,
and release documentation. Original artwork/template bytes remain unchanged.
The three filter-safe test-file renames were staged so the cached-index coverage
guard could inspect the intended source inventory.

The first check stopped on a formatting-only assertion layout. After formatting,
the next frozen-tree run passed:

- Rust 1.89.0 compilation and Windows GNU `check --tests`.
- 240 library tests, 873 ordinary binary tests, 35 author tests, the physical-root
  check, four isolated badge terminal-suite parents, and one doctest.
- 57 of 58 integration targets, including the repaired workflow fixtures.
- All 58 Python coverage-policy tests using diff-cover 10.6.0.
- Candidate workflow actionlint, formatting, and strict OpenSpec validation.
- Stable Clippy with warnings; warning-free lint is not claimed.

The remaining integration failure was in the new distribution metadata test:
TOML's value parser was used for a whole document. It now uses `toml::from_str`;
the focused two-test rerun passed. No production code changed for that correction.
Together with the unchanged targets from the full run, this gives 908 distinct
integration test passes across 58 targets. This is combined split-run evidence,
not a claim that the earlier full invocation had zero failures.

The workflow fixture suite also passed all five tests under actual
`-Cinstrument-coverage`, retaining 185 nonempty profile outputs at the configured
collector path. The full fixture inventory, including `.git`, remained unchanged.
This supports the profile-routing correction without claiming the truncated
historical log identified its exact changed key.

At local-repair closeout, hosted Windows runtime and coverage confirmation were
still pending. Cross-compilation and local instrumented execution did not
substitute for them; subsequent hosted results are recorded below.

The repaired candidate was packaged again and installed in release mode with
Rust/Cargo 1.89.0, `--locked`, fresh HOME/Cargo/target directories, and no inherited
compiler wrappers or project Cargo configuration. The corrected metadata tests
and all four installed-checker smoke cases passed, with unchanged fixture files
and permissions. The archive contains 118 members and is 822,014 bytes compressed;
its SHA-256 is
`0095ad833b36d4c7a723032cc743c7e2bfbe401913c8bea56d238bad75ad6e53`.
This remains an uncommitted local artifact on top of `34867f6`, not a clean or
published release. Retained logs and inventory are in the approved temporary
`hydragen-distribution-repaired-1` directory.

Local preparation and relevant regression checks are complete (tasks 1.2, 1.3,
1.4, and 3.2). Task 1.1 remains open for hosted CI confirmation and registry access.
The user has authorised committing/pushing the readiness branch and opening a
draft PR targeting `docs/hydragen-layer-badges` so hosted CI can verify these
repairs. That permission does not include package/tag publication, merging,
production activation, or live fixture-repository changes.

## Candidate version selection

The user selected **0.0.1** as the candidate instead of 0.1.0. Cargo metadata,
the root lockfile entry, and both recipe version references now agree on 0.0.1.
The install and archive evidence above remains evidence for the earlier 0.1.0
candidate; it has not been relabelled as verification of the new version.
This selection does not authorise publication or create a tag.

Before this version change was pushed, all six hosted checks for PR #38 at
`239bb92a27d7ec609f6834692f36ac871388f8b7` completed successfully, including stable
Rust, MSRV, Windows runtime, coverage generation, and both coverage thresholds.
Observed on 31 December 2026:
[testing run](https://github.com/hydratic-applications/hydragen/actions/runs/52925846702)
and [coverage run](https://github.com/hydratic-applications/hydragen/actions/runs/52925846692).
These establish the repair outcomes for that earlier candidate, not a hosted
pass for the new 0.0.1 head.

The first 0.0.1 run compiled successfully and preserved the production gate, but
found version-coupled fixtures: 52 library, 44 ordinary binary, four author, and
376 integration test failures. Many declared support for the former executable
version; one negative test incorrectly treated the newly selected 0.0.1 as foreign.
The fixture update targets current-executable support and corresponding expected
output only. Independent grammar examples, published dependency versions, nested
literal data, and historical evidence are not being globally replaced.

After the reviewed fixture updates, the complete 0.0.1 split run passed:
240 library tests, 873 ordinary binary tests, 35 author tests, the physical-root
check, four isolated badge terminal-suite parents, 908 integration tests across
all 58 targets, and one doctest. This is 2,062 distinct Rust passes including the
doctest, excluding the separately repeated production-gate check.

Formatting, stable Clippy (with warnings), Rust 1.89.0 Windows GNU test
compilation, all 24 MSRV helper tests, the MSRV declaration check, and strict
parent badge OpenSpec validation also passed.

A fresh 0.0.1 archive was installed in release mode with Rust/Cargo 1.89.0 and
`--locked` in fresh HOME/Cargo/target directories. Required assets, reported
version 0.0.1, and matching/stale/missing/ambiguous checker cases all passed;
fixture files and permissions remained unchanged. This local dirty archive
contains 118 members and is 822,407 bytes compressed, with SHA-256
`ecaf02736d81273a958ea8de482ce343506d95b42896e4ed26efc1be304101b4`.
Logs and inventory are retained in the approved temporary
`hydragen-candidate-0-0-1` directory. It is not a published or approved release
artifact, and hosted CI must still run against the updated PR head.

## Automated release preparation — 1 January 2027

All six hosted checks subsequently passed at the exact 0.0.1 head
`eb165af7067b2eb8876ef7d36828566f9da243de`:
[Testing](https://github.com/hydratic-applications/hydragen/actions/runs/52931339093)
and [Coverage](https://github.com/hydratic-applications/hydragen/actions/runs/52931339102).
That evidence predates the publisher below and is not its hosted verification.

At the user's request, the first and later releases now share one manually
triggered, approval-gated workflow. Local verification of the implementation:

- All 27 standard-library release policy and workflow contract tests passed.
  Network, GitHub protections, registry state, and tag mutations are mocked.
- The two Cargo distribution regressions passed with Cargo 1.89.0.
- Actionlint passed for the release and updated testing workflows, and strict
  validation passed for this OpenSpec change.
- Source review found and corrected GitHub's supported main-qualified workflow
  run paths without relaxing workflow identity, source, branch, or event checks.
- Actual packaging caught an unsupported `cargo package --registry` flag on
  Cargo 1.89.0 stable. Both packaging steps now select crates.io through
  `CARGO_REGISTRY_DEFAULT` and use the supported `cargo package --locked`.
  Regression contracts cover that command; publish keeps its supported explicit
  `--registry crates-io`.

A clean temporary Git snapshot containing the implementation was packaged twice
with Cargo 1.89.0 and locked dependencies. Both archives had SHA-256
`aca99131c50943e8784ff7ecbb5828c27de91da3030c117cbb4697980eb650e4`.
An isolated installation from that archive passed asset/version inspection and
matching, stale, missing, and ambiguous badge checks without changing fixture
files or permissions. Existing Rust warnings remained; no Rust runtime code was
changed for the publisher.

The temporary snapshot commit was
`039cd1f59c5c6ad79069a3a696f59c505f61cfba`, not an approved release commit.
Its result and logs are retained under the approved temporary
`release-validation-9xz7kj_1` directory and `release-package-validation.log`.
This establishes local packaging reproducibility and archive installation, not
registry upload equivalence or hosted workflow execution.

No release dispatch, environment/credential configuration, package upload, tag,
merge, or live caller write was performed. Environment inspection with the real
workflow token, approval enforcement, registry installation, and tagging remain
unverified. The workflow must exist on the default branch and its documented
operator setup must be completed before an authorised release. Production badge
installation remains disabled.

### Hosted CI for the publisher

All six hosted checks passed at the exact implementation commit
`da632fe77f9f8ce4001710a1d584147bef55f33c`: stable Rust, minimum-supported
Rust, Windows runtime, coverage generation, total coverage, and changed-line
coverage. The run readback confirmed that commit as each run's head:
[Testing](https://github.com/hydratic-applications/hydragen/actions/runs/53062996643)
and [Coverage](https://github.com/hydratic-applications/hydragen/actions/runs/53062996727).

These are pull-request CI results for the checked-out source, not execution of
the manually dispatched release workflow. They do not establish the repository's
release-environment protection, registry credentials, default-branch dispatch,
publication, tag creation, or live pinned-caller behaviour. Those external steps
remain incomplete and unauthorised. This hosted-evidence update does not change
the implementation or claim a different tested commit.
