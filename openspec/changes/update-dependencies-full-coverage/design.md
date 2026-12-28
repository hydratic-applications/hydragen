## Context

`Cargo.toml` declares eighteen production dependencies, including platform-specific
ones, plus the `portable-pty` development dependency. A read-only check of
[deps.rs](https://deps.rs/repo/github/hydratic-applications/hydragen) on
2026-12-27 reports these outdated requirements:

- `jsonschema`: `0.59.0` → `0.67.0`
- `process-wrap`: exact `10.0.1` → `11.1.0`
- `serde-saphyr`: major version `2` → `3.2.0`
- `windows-sys`: `0.61` → `0.101.0`

These are registry observations, not approved final versions or a local lockfile
audit. Recheck upstream releases when implementing. Several other dependencies
are deliberately pinned exactly; a blanket version rewrite could undo those choices.

Coverage uses stable Rust and cargo-llvm-cov on Linux. The maintained helper
validates a run-bound LCOV artifact, counts distinct measured lines in every tracked
`src/**/*.rs` file, and applies independent total and PR changed-line gates.
`decide` currently enforces 80% with integer arithmetic. The reported 97% has not
been reproduced in this planning session. Inline unit-test lines remain in the
existing scope; platform-disabled code, branches, and doctests are not promised.
The split Testing, Coverage, and Coverage on main workflows are already implemented,
although their OpenSpec change is not archived.

## Goals / Non-Goals

**Goals:**

- Finish this increment with all direct Cargo requirements accepting the latest
  stable, non-yanked releases observed at final verification, and a refreshed,
  reproducibly buildable lockfile.
- Improve meaningful coverage of reachable behaviour within the existing measured
  Linux line scope, review every residual group, and enforce an ongoing 90% minimum.
- Preserve CLI behaviour, safety boundaries, offline schema handling, supported
  formats, bounded child cleanup, and declared compiler support, except for the
  explicitly approved YAML legacy-tag and JSONC depth-accounting changes below.

**Non-Goals:**

- Continuous dependency monitoring, automated updates, or forced replacement of
  transitive crates whose upstream dependents still constrain their versions.
- A new layer dependency-upgrade command or changes to layer manifest semantics
  beyond the explicitly approved YAML tag and JSONC depth-accounting changes.
- Broad refactoring, dependency removal to improve a badge, new coverage exclusions,
  nightly branch coverage, or claiming 100% coverage across all platforms.
- Updating CI tools/actions merely because this increment updates Cargo crates.

## Decisions

### Refresh direct requirements and the lockfile, not just the badge

Inventory normal, target-specific, and development dependencies, their enabled
features, resolved versions, available stable versions, and upstream compiler
requirements. Review upstream changelogs for the four incompatible upgrades.
Use targeted requirement updates followed by a reviewed lockfile refresh.
Broad compatible ranges need not become exact pins, while existing exact pins
retain their purpose at an updated version when necessary.

Check currency against registry metadata and the actual branch, not only deps.rs,
which reads the published repository and can lag. The final record must distinguish
requirement currency from resolved lockfile currency. Refresh transitives to the
newest versions allowed by the updated graph; explain older duplicates or
upstream-constrained releases rather than overriding them indiscriminately.
Retain disabled network/default features and review licenses/notices.

Alternative: `cargo update` alone does not cross incompatible requirement bounds
and would not resolve the four reported outdated requirements.

### Preserve compatibility instead of silently raising the compiler floor

Retain Rust 1.89.0 and verify locked builds/tests on it and stable. If a latest
dependency cannot support that floor, stop for a maintainer decision with upstream
evidence; neither silently raising `rust-version` nor calling an older version
"latest" meets the plan. Review and exercise Windows-specific changes on a Windows
runner or host; cross-compilation alone is not a runtime test.

The compiler-support part of design question 8 is relevant but already resolved.
This change preserves it. The broader product questions do not need resolution.
The foundations already express the relevant DX, performance, and traceability
values; no new product belief or glossary term is needed.

### Close measured gaps with assertions, not instrumentation tricks

Generate fresh LCOV after the dependency migration, list zero-hit lines by module,
and group them by behaviour. Add unit tests for pure logic, integration tests for
CLI/file effects, and bounded pseudo-terminal tests for interaction. Test schema
failures, serialization fidelity, write/report failures, cancellation, deadlines,
and process cleanup where the report identifies actual gaps.

For rare OS or I/O failures, prefer a small internal injection point around the
real dependency boundary. Assert both the failure and its externally meaningful
consequences; do not add broad public abstractions just for tests. Review removal
of genuinely dead code separately from merely hard-to-test safety paths.
Retain instrumented child profile handling and existing time limits. No ignored
tests, `cfg(coverage)` shortcuts, excluded lines, edited LCOV hits, or smaller
inventory can establish completion.

Alternative: replacing real tests with superficial execution or removing defensive
branches improves a number without establishing behaviour.

### Require standard YAML tag identities rather than retain legacy aliases

On 2026-12-28 the user explicitly chose standard-tag-only behaviour after review
showed serde-saphyr 3.x has no legacy alias mode. This supersedes the original
blanket input-compatibility goal for local/legacy type aliases only.

Use the maintained parser's resolved tag identity, not source-text matching.
Standard `!!int`, `!!str`, and equivalent standard URI identities retain supported
type semantics; a `%TAG` directive that resolves to one of those standard
identities is valid too. Reject local aliases such as `!int`/`!str` and the legacy
`tag:yaml.org,2002:!int`/`!str` identities rather than reinterpret them as strings
or silently rewrite source data. Give source-located correction where those
aliases are known. Standard binary tags remain unsupported data, not an invitation
to enable binary decoding. Ordinary strings merely containing tag-like text,
anchors, aliases, and parser limits keep their established rules.

Update the affected characterization/regression tests deliberately for the new
contract, retain negative coverage and standard-tag controls, and document how to
migrate handwritten layer manifests. No compatibility adapter is added.

Alternatives: preserving aliases requires extra adapter design and maintenance;
keeping the older crate would leave the direct-dependency currency goal unmet.
The user selected neither.

### Adopt the JSONC parser's consistent container-depth limit

The final currency check adds jsonc-parser 0.35.0. Its collected-token AST path,
which Hydragen uses, limits actual nested arrays/objects to 512. Version 0.34.2
counted object-property ranges as well as containers, so deep objects exhausted
the old counter earlier. The user explicitly chose the new 512-container rule on
2026-12-28 rather than an extra guard reproducing the old implementation detail.

Count the object root as one container. A valid object-root document may therefore
contain deeper objects than before; this is an approved acceptance expansion,
not a claim of unchanged depth behaviour. Beyond the native cap, decoding fails
at the excess container. Invalid non-object roots remain invalid, but can fail
decoding earlier rather than reach the object-root schema check. Depth and invalid
token diagnostics may move to upstream parser locations.

Retain Hydragen's existing strict string-token and inter-token-gap validation:
upstream scanner fixes do not justify removing these independent checks. Keep
decoded duplicate detection, exact numeric values, read-only loading, and schema/
question resource limits. A document within the parser cap is not automatically
valid. Add boundary regressions for scalar/empty leaves, mixed object/array
containers, expanded object nesting, and invalid roots, without increasing limits
to make a fixture pass.

Native Windows CI subsequently exposed stack exhaustion in the real CLI at
the approved boundary. Reserve an 8 MiB main stack for the Windows CLI through
target-specific linker options in `build.rs` (MSVC and GNU). This is a fixed
virtual-address reservation; it does not eagerly allocate 8 MiB of physical
memory, increase accepted nesting, or replace the CLI with a larger-stack test
worker. The default Windows reservation is only 1 MiB; see Microsoft's
[stack-allocation reference](https://learn.microsoft.com/en-us/cpp/build/reference/stack-stack-allocations).
Keep the real CLI tests at 512/513 with no test-supplied stack override.
Library consumers retain their own thread-stack policy.

### Replace exact-100% acceptance with meaningful tests and reviewed residuals

The original one-time criterion required `C == N` with `N > 0`. After the first
coverage pass, independent review identified measured paths that cannot execute
in passing tests while preserving their invariants: already-handled match arms,
intentionally uncalled callbacks, failure-only test diagnostics, and a Windows-only
branch measured in the Linux report. On 2026-12-28 the user explicitly approved
continuing useful tests and replacing exact-100% acceptance, not changing scope or
removing safeguards.

Final evidence must instead include a fresh validated report, meaningful tests
for identified reachable behaviour, and an independently reviewed residual
inventory. Attribute residual lines to concrete behaviour and explain whether
they are invariant guards, platform-specific, failure-only test diagnostics, or
uncovered reachable failures with an explicit testing limitation. A reachable
failure is not an invariant merely because it is difficult to reproduce.
Prioritise narrow tests of real handling; explain any remaining limitation rather
than inventing failure states or expanding test seams without a useful contract.
Keep every residual line in the measured denominator. Report actual positive
covered/measured counts, without a 100% claim or a new fixed one-time percentage.
The change's existing directory name is historical, not a coverage result.

Change the shared ongoing decision predicate to `10 * C >= 9 * N` for validated
integer counts. Total requires `N > 0`. Applicable PR changed-line coverage uses
the same 90% minimum. Zero applicable PR lines and non-PR changed-line checks
retain explicit N/A after validation. A fraction below 90% fails even when its
formatted percentage rounds to 90%.

Update tests of the old 80% boundary, add exact-90%/below-boundary/full/invalid/empty cases, and
retain real diff-cover, artifact integrity, omitted-source, and independent-job
regressions. Keep report production percentage-free, retain below-target reports,
and preserve eligible main upload independent of the gates. Do not add a producer
`--fail-under` flag: that would suppress the evidence needed to diagnose failures.

Alternative: a permanent 100% gate contradicts the user's clarified preference.
Keeping the old 80% minimum would not provide the stronger ongoing guardrail.
Codecov enforcement would add an unnecessary external-service dependency.

### Keep claims tied to their source and revision

Update the existing coverage reference and README guidance in place. Record
tool/compiler versions, revision or working-tree identity, commands, dependency
checks, covered/measured counts and uncovered-line count in a verification record.
If a service display differs, investigate its scope and processing rather than
changing a badge to a fixed percentage. No merge, publication, account change,
or live main-badge result is implied by local implementation success.
Implementation assets and tests remain outside `openspec/`.

### Verify Windows natively in an independent hosted job

On 2026-12-28 the user approved GitHub-hosted Windows CI in addition to Linux.
Add a bounded, read-only `windows-latest` job in the existing Testing workflow.
Retain its event triggers and immutable test-head checkout with no persisted
credentials. Build and run the ordinary locked Rust tests on stable and on the
minimum compiler obtained from the existing validated Cargo declaration.
Do not duplicate an unvalidated hardcoded minimum or put a Windows requirement
on Linux coverage generation.

Keep the existing Linux job ids/names and independence. The Windows job needs no
coverage tooling, Codecov credentials, OIDC, publication or repository-write
permission. Use native PowerShell failure propagation so a failed native command
cannot be concealed by a later successful one. Align workflow regression tests
and existing developer CI guidance.

Automated Windows tests cover the new root-exit/job-descendant and deadline paths.
A noninteractive hosted runner is not proof of exact mode restoration in a real
interactive console; document the remaining manual completion/timeout/Escape/Ctrl-C
checks rather than claiming the job establishes them. Adding the workflow does
not authorise pushing or dispatching it.

Alternative: a self-managed Windows machine is unnecessary for ordinary hosted
tests. Cross-compilation alone would not verify job-object runtime behaviour.

## Risks / Trade-offs

- Incompatible crate releases can change schema, YAML, or process behaviour →
  migrate in reviewable groups and run relevant regressions before the full suite.
- Latest dependencies may require newer Rust → obtain an explicit compatibility
  decision before continuing; retain the goal as blocked rather than misreport it.
- Full coverage may expose genuinely difficult environment failures → use narrow,
  behaviour-preserving injection points, with real terminal/OS regressions retained.
- Linux instrumentation does not exercise Windows-only paths → verify Windows
  compatibility independently and label the coverage target accurately.
- Full line coverage is not proof of correctness → require meaningful assertions
  and preserve existing negative, cancellation, and safety tests.
- Dependencies can release again during implementation → date final observations
  and recheck direct currency before completion; this is not a perpetual guarantee.

## Migration Plan

1. Capture the baseline without modifying dependency or coverage scope.
2. Upgrade dependencies and adapt APIs while preserving compiler/platform support.
3. Close coverage gaps in focused groups and remeasure from clean profiles.
4. Raise the shared gates to 90%, update policy tests and documentation together.
5. Run locked stable/MSRV tests, policy/helper tests, Windows checks, and the same
   Linux report/gates used by CI. Record positive covered/measured counts and
   independently review residual gaps under the approved revised acceptance.
   A 90% CI pass alone does not establish meaningful test completeness.
   Retain evidence for any unmet requirement.

There is no storage-layout change or automatic user-data migration. Handwritten
YAML using rejected aliases requires the manual edits below. If an upgrade
regresses behaviour outside that approved change,
revert only this increment's affected dependency/API changes together; do not
weaken tests or silently lower the new coverage policy to conceal the regression.
Merging and refreshing public main badges remain separate maintainer actions.

Handwritten YAML using legacy tags needs an explicit edit: replace `!str` with
`!!str` and `!int` with `!!int`; use the standard expanded identity when writing
URI tags. Do not rewrite files automatically. Binary-tag input remains rejected;
use an ordinary string or `!!str` for text, not `!!binary`.

## Open Questions

- Can all latest stable dependencies retain Rust 1.89.0? Registry and upstream
  evidence during implementation determines whether a maintainer decision is needed.
- Which measured lines comprise the remaining gap? A fresh Linux report is needed
  before assigning module-specific test work; no uncovered-module list is invented here.
