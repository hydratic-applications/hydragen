# Removal prerequisite verification

## Scope and status

The operation-aware removal implementation passed the full stable and Rust
1.89.0 suites, all-target Clippy and formatting checks on 28 December 2026.
Independent review approved the prerequisite matrix, specifications, core
preservation API, CLI integration, documentation and final private test seams.
Source-review approval is separate from the executed results below.

The standalone built-CLI smoke, publication and backed-up local installation
also passed; their separate evidence is recorded below.
This record does not replace the historical evidence for the predecessor changes.

## Executed gates

All Cargo execution used the OpenChamber heavy-job admission gate, explicit
toolchains, one build job, the locked dependency graph and serial test execution.
The final admission was delayed by macOS memory pressure; no tests ran during
that wait.

- `cargo +stable test --locked -- --test-threads=1`: **1,066 passed, zero
  failed, one existing ignored**, across 42 reported test targets.
- `cargo +1.89.0 test --locked -- --test-threads=1`: **1,066 passed, zero
  failed, one existing ignored**, across 42 reported test targets.
- `cargo +stable clippy --locked --all-targets -- -D warnings`: passed.
- `cargo +stable fmt --all -- --check`: passed.
- Strict OpenSpec validation of this change and the reconciled, still
  unimplemented `guide-dependency-removal` change: passed.
- `git diff --check`: passed before the final evidence update; repeated before
  commit.

The ignored test is the existing child-only controlled author-terminal driver,
not a skipped removal test. Earlier incomplete stable runs found stale help
expectations; those were corrected without weakening help-content, wrapping,
styling or plain-output assertions. Neither incomplete run is counted as a
passing full suite.

Local command logs are retained in the session's temporary
`removal-final-acceptance` directory. Temporary files are supporting local evidence,
not implementation inputs or required repository assets.

## What the tests establish

### Selection and answer ownership

`src/removal_core_tests.rs`, `tests/removal.rs` and
`tests/operation_aware_remove_cli.rs` cover:

- The reported legacy-key example succeeds by exact reference and uniquely
  verified declared name. The unmatched answer group remains unchanged, with
  explicit retention facts and a completed-removal warning.
- Exact selection removes all identical stored string occurrences, including
  invalid strings, as one effective group. Invalid strings do not acquire keys
  through text equality.
- Name selection retains the complete identity universe. Distinct references
  sharing a name remain ambiguous, including pinned published declarations.
  Published names can be selected without a version; exact pinned references
  remain available to disambiguate.
- Neither a coincidental answer key nor a directory basename establishes a
  dependency's identity. Unknown requests preserve original bytes and do not emit
  completed-retention warnings, including when only orphan answers exist.
- Whole answer-member deletion requires proven selected ownership and no possible
  surviving owner. Partial shared ownership, unknown surviving declarations,
  opaque containers and unmatched members retain their distinct reasons.
- Unknown selected entries do not prevent independently proven cleanup. Empty
  container cleanup follows the frozen plan rather than sweeping unrelated data.

### Safe interpretation, preservation and strict contracts

Maintained tests exercise all five native formats, unrelated invalid data,
independent expected native output, guarded parsing, source-independent exact
selection, name-only source projections and self-source attribution.
Non-object source roots and missing/invalid source names block name lookup while
exact-reference removal remains possible without changing the source.

The generated-candidate tests corrupt genuine native serialized output to exercise
guarded-decode rejection and decoded-inequality rejection through application
preparation, before staging. These are separate from frozen-plan tampering tests.
Private injection seams retain native serialization, guarded decoding and exact
equality checks; production uses identity text transformation and real validators.
No public unchecked encoder or general tolerant loader was added.

Shared replacement tests cover precommit failures, partial staging writes,
cleanup failures and retained staging paths, and permissions. Removal-specific
tests cover current/source symlink rules and permission preservation. Add, init,
generic loading, identity, association validation and encoding retain their strict
regression tests.

### Advisory inspection and diagnostics

Tests cover the invocation-wide advisory budget, complete safety checks after
budget exhaustion, attributed findings, authored definition/profile/resource
refusals, and direct fatal inspector readiness/compiler setup failures.
Removal compiles destination question definitions; it does not evaluate saved
answers against source question schemas. Answer-engine evaluation tests are not
claimed as removal-inspection evidence.

Captured and terminal tests cover task-first errors, actual selected-file
attribution from nested invocation, valid-name/path fallback, answer-payload
redaction, independent retention reasons, genuine incomplete-inspection warnings,
and quiet intentional source-question exclusions.

The production warning-writer seam verifies best-effort warning delivery and
one invocation opening attempt without extra flushing. Completion write/flush
failures remain fatal and retain already-updated state. Completed warnings require
the actual replacement outcome and are not emitted for failed preparation.

Normal/narrow terminal captures were reviewed for readable hierarchy and plain
output, neutral context labels, colour gates, one opening gap and no prompt,
banner or guided frame. Final help wording is also exercised by the full
terminal-help suites.

## Limits and remaining work

- Passing removal does not certify unrelated configuration or remaining source
  relationships. Saved answers can intentionally remain invalid or unmatched.
- This is not a general operation-aware mode for add/init or generic APIs.
- No checking command, automatic migration, registry access, source-question
  evaluation, guided removal or contribution reconciliation was implemented.
- Atomic replacement does not introduce locks, stale-content detection,
  concurrent merging, unconditional power-loss durability or preservation of
  every filesystem metadata field.
- The unarchived predecessor specifications still need reconciliation in their
  documented dependency order before this delta is archived.

## Standalone built-CLI smoke

The separately admitted smoke ran the actual `target/debug/hydragen`, without
building or installing it, against isolated temporary fixtures. The binary was
newer than every maintained Rust source and had SHA-256
`b8575114011c24505fec5ee8ca5b95536c390305d1bdabb9b2e94a73b887afa4`.

The smoke passed legacy-key retention through both selection routes, canonical
cleanup with an unavailable exact-selected source, strict add/answers compatibility,
negative orphan-key/basename selection, unversioned scoped published-name
selection, ambiguity rejection and shared-owner retention, invalid destination
metadata path fallback, and quiet intentional source-question scope.

Fresh 40/80-column styled and `NO_COLOR` terminal success/help captures passed
the bounded process checks. The final 40-column help and captured legacy warning
were also inspected directly for clear ownership wording, actual file attribution,
no answer payloads and truthful completed-removal state. Local evidence is under
`operation-aware-evidence-i3g5l2ph` in the session temporary directory.

## Publication and installed-path verification

Implementation commit `e078e8d` was pushed to `feat/remove-layer-dependencies`,
and [PR #28](https://github.com/hydratic-applications/hydragen/pull/28) was updated
to describe the implemented prerequisite policy and final validation. The PR
remains unmerged.

The existing executable at
`/Users/Leyton/Developer/Personal/hydragen-2/target/debug/hydragen` was replaced
atomically only after a fresh verified backup and successful staging smokes.
The installed-path smokes also passed, using the same scenarios and terminal
captures as the standalone check. No real project layer manifest was used as a
destructive smoke fixture.

- Installed SHA-256:
  `b8575114011c24505fec5ee8ca5b95536c390305d1bdabb9b2e94a73b887afa4`.
- Previous executable SHA-256:
  `e31b6652f0a1e1a0acfc25684cbedfa6b65dda165602cb18359a5010de33939c`.
- Verified backup:
  `/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/operation-aware-backup-oslro_q4/hydragen`.
- Local staging/installed evidence:
  `operation-aware-evidence-xxm5du23` in the session temporary directory.

Installation did not rebuild the binary. Its source timestamp/provenance was
checked against the fully tested implementation before installation. Later builds
in the primary checkout can overwrite this development executable; this record
describes the verified installation at completion, not an immutable release.
