# Verification record

## Windows CI follow-up — 2026-12-28

PR [#25](https://github.com/hydratic-applications/hydragen/pull/25) was published
at `31c4fd6`. Its first native Windows job
[failed](https://github.com/hydratic-applications/hydragen/actions/runs/52206978561/job/161441644779)
in two library tests, after 106 passed:

- The offline-reference fixture constructed `file://` plus a native Windows
  pathname. Backslashes and the missing slash before the drive letter made it
  test malformed-reference rejection rather than disabled retrieval. The fixture
  now constructs a slash-separated, percent-encoded file URI.
- The read-only replacement fixture assumed staging-file deletion always fails
  on Windows. This runner successfully removed the staging file. The test now
  verifies read-only staging permissions and contents before replacement,
  unchanged original contents/permissions after refusal, and consistency between
  the cleanup result and remaining files. Both successful cleanup and a reported
  failure with an intact staging file are valid outcomes. No production
  replacement or permission-changing behaviour was added.

These are bounded test corrections, not skips or retries. Native Windows must
rerun on the follow-up commit; the combined job stopped before completing its
stable/MSRV sequence. The coverage and line-number inventory below describe the
pre-follow-up snapshot, not a fresh measurement of these edits.

Follow-up local validation passed formatting, all 111 library tests on stable
and Rust 1.89, and Windows-GNU all-targets checks on both compilers. The
Windows-only test still requires hosted execution; no local native Windows pass
is claimed. Existing deterministic cleanup-failure tests remain in place.

### Second native run

At `9aff0b4`, the two library failures above passed. The
[next Windows job](https://github.com/hydratic-applications/hydragen/actions/runs/52207701982/job/161443957258)
then reached the binary tests: 281 passed and 12 failed. Both Linux compiler
jobs passed. The Windows minimum-compiler steps were not reached.

The follow-up corrects native-path expectations in diagnostic tests: Windows
drive-rooted paths are used where absolute paths are required; appended filenames
use the native separator; actual selected paths account for Windows canonical
prefixes; and basename checks respect backslashes as Windows separators.
Git configuration fixtures now quote paths and use Git's forward-slash syntax
instead of inserting unescaped native Windows backslashes.

Two process tests observed job-runner completion before a retained descendant
process handle signalled. The revised fixture independently queries native job
accounting **immediately** at runner completion and requires zero active
processes, then requires the root and descendant handles to signal within the
same existing completion budget. This deliberately replaces the former immediate
handle-signal assertion with two distinct checks; it must not excuse an active
job, wait for one to become empty, skip a descendant, or extend production
deadlines. A Windows API feature is enabled solely for that test query.
No production runner or cleanup code changes in this follow-up.

Local formatting, library and binary unit suites passed on both compilers
(111 library tests and 369 binary tests each, plus the existing child-only
ignore). Windows-GNU all-targets checks also passed on both compilers.

### Third native run

At `0284b03`, the
[Windows job](https://github.com/hydratic-applications/hydragen/actions/runs/52208781361/job/161447446619)
passed all 108 library and 293 binary tests, including native process cleanup.
It then failed three `add` integration tests (26 passed). These again assumed
Unix separators or unprefixed selected paths. One also assumed that the invocation
and canonical directory have identical spellings; Windows adds an extended path
prefix, so the existing conservative diagnostic includes base context.

The integration assertions now follow those native representations without
changing product behaviour. Windows Cargo test commands use `--no-fail-fast`
to report every test target in one run, while retaining the command's failing
exit status, immediate PowerShell exit-code checks, normal test scheduling,
and the existing job timeout. This is not a retry or permission to ignore failure.

Local validation passed formatting, all 35 `add` integration tests on both
compilers, all 58 coverage/workflow helper tests (including real diff-cover),
and actionlint.

### Complete Windows target inventory at `55f083e`

The [full stable Windows run](https://github.com/hydratic-applications/hydragen/actions/runs/52209569036/job/161450057213)
now reached every test target. Its remaining failures were in six targets:
diagnostic fixture paths/base context, name-suggestion fixture setup with
Windows-unrepresentable names, an inspection-error fixture assuming Unix's
non-directory error, and two real-CLI JSONC depth tests.

The JSONC failures are real CLI stack overflows at depth 512, not incorrect test
expectations. `build.rs` now reserves an 8 MiB main stack for Windows CLI builds
with MSVC/GNU, retaining the approved 512-container boundary and unchanged
default-process tests. The reserve is not an eager physical-memory allocation.
No parser or schema limit is relaxed and library consumers are not given a
hidden worker thread.

Diagnostic fixtures now construct native appended paths and explicitly account
for conservative base context when Windows invocation/canonical spellings differ.
Windows filesystem-name matrices use representable cases of the same failure
families; Unix keeps its trailing-space, all-space and control-name cases, and
pure input tests continue to cover those values. The inspection-error fixture
uses an embedded NUL, rejected by both platforms, instead of assuming that
inspection through a regular file must yield a non-NotFound error on Windows.

Local validation passed all six affected integration targets on both compilers
(115 tests per compiler), formatting, Windows-GNU all-targets checks on both
compilers, and strict OpenSpec validation. Native linking and execution of the
new Windows stack reservation still require the next hosted run.

## Pre-publication PR closeout status — 2026-12-28

The implementation scope was frozen for handoff at this point. The dated sections
below are historical evidence, not interchangeable results for the latest source
state; the Windows CI follow-up above supersedes platform status here.

- All 19 direct resolved dependencies match the latest stable non-yanked versions
  in the retained final registry observation. This includes jsonschema 0.68.0,
  jsonc-parser 0.35.0, serde-saphyr 3.2.0, process-wrap 11.1.0 and windows-sys
  0.101.0. Declared compiler support remains Rust 1.89.0.
- Ongoing total and applicable changed-line gates require exact 90%. The user
  explicitly replaced the original exact-100% acceptance criterion with meaningful
  reachable-path tests and a reviewed residual inventory, without narrowing scope.
- Approved compatibility changes are standard-only YAML type tags and native
  JSONC counting of at most 512 actual nested containers. Six depth regressions,
  including real default-stack CLI routes, and 19 question-schema tests passed
  on both compilers before the final GitHub fixture split.
- Final measured coverage: **22,760 / 23,055 lines (98.720451%)**, 295 uncovered,
  across all 38 tracked Rust sources. The full Linux instrumented suite and report
  validation passed. Total policy passes; local PR-simulation changed policy
  passes **3,039 / 3,114 lines (97.59%)**. This is not a 100% claim.
- The [final residual inventory](residual-coverage.md) accounts for every uncovered
  line exactly once. Independent review approved its classifications and the
  bounded PR-review handoff; reachable limitations remain limitations, not closed
  or excluded gaps.
- Coverage/workflow helpers: 58 passed. MSRV helpers: 24 passed. Testing workflow
  actionlint passed. These do not establish native Windows runtime behaviour.
- Final-source formatting, locked builds and full suites passed on stable and
  Rust 1.89: **922 tests per compiler**, one existing child-driver ignore each.
  Focused GitHub tests passed 20 per compiler. Intermittent macOS fixtures and the
  observed active-context `Abandoned` result remain disclosed observations, not
  a claimed production reliability fix.
- Final Windows-target all-targets checks pass on both compilers. The hosted
  Windows job is implemented but has not run; cross-target compilation does not
  establish native Windows process or real-console restoration behaviour.
- No commit, push, hosted CI dispatch, PR, merge, publication or main-badge result
  is claimed by this local record.

## Initial discovery — 2026-12-27

This and the following dated sections retain the discovery and implementation
history. The PR closeout summary above supersedes their intermediate status.

This is partial baseline evidence, not implementation completion.

Source HEAD: `90cdc7aeda31aa68035ac7bb2eb683d8f8fcdae5`.
Branch: `chore/update-dependencies-full-coverage`.
Host: Apple Silicon macOS. No tracked implementation files changed.

### Direct dependency inventory

Latest stable, non-yanked versions were read from the
[crates.io API](https://crates.io/api/v1/crates) on 2026-12-27.
Version build metadata is not a prerelease identifier.
The declared features and default-feature settings remain those in `Cargo.toml`.

| Crate | Requirement | Baseline lockfile | Observed latest stable | Declared upstream Rust |
| --- | --- | --- | --- | --- |
| clap | `4` | 4.6.7 | 4.6.10 | 1.85 |
| cliclack | `0.5.7` | 0.5.7 | 0.5.8 | Not declared |
| console | `0.16` | 0.16.6 | 0.16.8 | 1.85 |
| crossterm | `=0.29.0` | 0.29.0 | 0.29.0 | 1.63.0 |
| jsonc-parser | `0.34` | 0.34.0 | 0.34.2 | Not declared |
| jsonschema | `0.59.0` | 0.59.0 | 0.67.0 | 1.85.0 |
| process-wrap | `=10.0.1` | 10.0.1 | 11.1.0 | 1.88.0 |
| serde | `1` | 1.0.229 | 1.0.230 | 1.71 |
| serde-saphyr | `2` | 2.0.0 | 3.2.0 | 1.89 |
| serde_json | `1` | 1.0.154 | 1.0.157 | 1.71 |
| sha2 | `0.11.1` | 0.11.1 | 0.11.3 | 1.88 |
| tempfile | `3.27` | 3.27.0 | 3.27.0 | 1.63 |
| toml | `1.1` | 1.1.8+spec-1.1.0 | 1.2.3+spec-1.1.0 | 1.85 |
| toml_edit | `0.25` | 0.25.17+spec-1.1.0 | 0.25.22+spec-1.1.0 | 1.85 |
| unicode-normalization | `=0.1.26` | 0.1.26 | 0.1.26 | 1.36 |
| whoami | `=2.1.3` | 2.1.3 | 2.1.3 | 1.75 |
| libc (Unix) | `0.2` | 0.2.190 | 0.2.192 | 1.65 |
| windows-sys (Windows) | `0.61` | 0.61.2 | 0.101.0 | 1.85 |
| portable-pty (development) | `0.9` | 0.9.0 | 0.9.0 | Not declared |

No declared direct upstream minimum exceeds Rust 1.89.0. This does not prove
whole-graph compiler compatibility: undeclared minimums, transitives and target
dependencies still need locked build/test verification.

Declared features at baseline:

- clap: defaults plus `derive`, `wrap_help`; serde: defaults plus `derive`.
- crossterm: no defaults; `events`, `windows`.
- jsonschema: no defaults.
- process-wrap: no defaults; `std`, `process-group`, `job-object`, `creation-flags`.
- serde-saphyr: no defaults; `serialize`, `deserialize`, `comments`.
- sha2: no defaults.
- toml: no defaults; `std`, `serde`, `parse`, `display`.
- toml_edit: no defaults; `parse`.
- whoami: no defaults; `std`.
- windows-sys: defaults plus `Win32_Foundation`, `Win32_System_Console`.
- Other direct crates use their defaults.

The historical author-discovery design selects focused synchronous crossterm,
process-wrap and whoami APIs to avoid an async runtime and preserve terminal mode
and bounded process cleanup. Exact pins retain that reviewed API baseline;
updating process-wrap must preserve an exact pin at the newly reviewed release.
No separate permanent prohibition on version upgrades was found. The safe-name
design selects Unicode composition data 0.1.26 with its required Unicode notice;
that release is still current and its exact pin remains unchanged.

Incompatible-release review:

- [jsonschema changelog](https://github.com/Stranger6667/jsonschema/blob/master/CHANGELOG.md):
  through 0.67.0, regex handling changes include removal of
  `ValidationErrorKind::RegexEngineFailure` in 0.62.0, ECMA 262 pattern translation,
  and reference/evaluation fixes. Hydragen matches evaluation failures in
  `src/questions/schema.rs`; preserve explicit evaluation/resource refusals and
  review whitespace/pattern behaviour before adopting new defaults.
- [process-wrap changelog](https://github.com/watchexec/process-wrap/blob/main/CHANGELOG.md):
  11 requires Rust 1.88, adds std wrappers, changes Windows job waiting to cover
  descendants, and 11.1 resumes suspended children through NtResumeProcess.
  Preserve Hydragen's nonblocking kill/poll lifecycle rather than use blocking waits.
- [serde-saphyr 3.0](https://github.com/bourumir-wyngs/serde-saphyr/releases/tag/3.0.0)
  changes local versus standard tags, quoted/block scalar coercion, tagged
  struct-field handling, and numeric-underscore options.
  [3.2](https://github.com/bourumir-wyngs/serde-saphyr/releases/tag/3.2.0)
  adds opt-in quoted scalar coercion. Preserve existing decoded-value contracts;
  do not enable new include/property/robotics features.
- [windows-rs release 101](https://github.com/microsoft/windows-rs/releases/tag/101)
  unifies crate versions, regenerates raw linking/bindings using Rust 2024 and
  raises the umbrella crates' compiler floor to 1.85. The metadata baseline is
  retained; native compile/runtime verification remains necessary.

### Baseline commands and results

The following sequence ran through the OpenChamber heavy-job admission helper
and stopped at the first failed command:

1. `cargo +stable build --locked` — passed.
2. `cargo +stable test --locked` — failed, exit 101.
   Library unit tests: 75 passed.
   Binary unit tests: 308 passed, 2 failed, 1 existing child-driver test ignored.

Failures on unchanged code:

- `author_discovery::github::tests::null_wrong_type_invalid_and_scheme_less_contacts_do_not_erase_names_or_other_fields`:
  `src/author_discovery/github.rs:649`, observed no names instead of
  `["alex", "Website", "valid"]`.
- `author_discovery::preparation::tests::running_processes::author_cutoff_preserves_profile_and_first_page_and_reaps_stalled_later_page`:
  `src/author_discovery/preparation.rs:942`, source did not signal startup.

These failures have not been diagnosed or established as deterministic versus
timing-sensitive. Integration/doc tests after the failed binary and the remaining
commands did not run. Rust 1.89.0 build/tests and both Python helper suites remain
unverified.

### Platform/tool availability

- Installed toolchains: stable, 1.89.0 and 1.95.0 for aarch64 Apple macOS.
- Python: 3.14.6.
- `cargo-llvm-cov` and `diff-cover` were not found on PATH.
- Docker CLI exists, but `docker info` cannot connect to the configured OrbStack
  socket. No Linux daemon was started, context switched, or image downloaded.
- No Windows runtime route has been established.
- No Linux report, uncovered-line inventory, 100% result, or upgraded dependency
  verification exists yet.

## Pause and next decision

The initial blocker pause was resolved by the user selecting baseline stabilisation
first and reporting that OrbStack had been started. Docker now reports server
28.5.2, linux/arm64. No Linux report has been generated yet.

Next step: rerun the failing baseline tests in isolation and, if necessary,
stabilise their test harness before dependency migration. The Linux container
route is now available for setup; Windows runtime verification remains a separate
completion prerequisite. Any provisional macOS-only progress remains incomplete.

## Baseline isolation results — 2026-12-27

Both originally failing tests passed three consecutive isolated exact-filter runs.
The following commands then all passed without any Rust or test-harness changes:

- `cargo +stable test --locked -- --test-threads=1`
- `cargo +1.89.0 build --locked`
- `cargo +1.89.0 test --locked -- --test-threads=1`
- `python3 -m unittest discover -s tests/rust_version -v` — 24 passed.

Stable is Rust/Cargo 1.99.1, LLVM 23.1.1. MSRV rustc is 1.89.0, LLVM 20.1.7.
The two tests failed under concurrent execution and passed isolated/serial reruns;
timing or contention is suspected, with root cause unconfirmed. A serial pass does
not establish that the default parallel suite is now stable. No tests were removed
or newly ignored.

The local Linux tool image `hydragen-coverage:local` was built from
`rust:1.99.1-bookworm` (base digest
`sha256:e6f2cff35d0f309acf8433b4f05878ed77092602c5065cc81801177da0bb3a9c`),
with matching LLVM tools, cargo-llvm-cov 0.9.1 and diff-cover 10.6.0.
The coverage tool's own locked installation warns about yanked serde 1.0.229;
this is separate from Hydragen's graph and no tool-version refresh was introduced.
Linux baseline validation is running against a full-history clone of the baseline
commit under `target/coverage-baseline/source`, with evidence directed to
`target/coverage-baseline/evidence`. It uses two build/test threads and a 4 GiB
container memory bound; this changes scheduling, not included test targets.

## Updated graph preflight — 2026-12-27

The four incompatible requirement lines now select jsonschema 0.67.0,
process-wrap exactly 11.1.0, serde-saphyr 3.2, and windows-sys 0.101.
All feature/default-feature settings are unchanged. Other requirements already
accept their latest stable versions, so their bounds were not rewritten.

`cargo +stable update` refreshed 105 packages using Cargo's Rust-1.89-compatible
resolution. `cargo +stable metadata --locked --format-version 1` completed for the
full graph, including target and development dependencies: 212 packages, none with
a declared minimum above 1.89.0. Thirty-nine packages omit `rust-version`, including
cliclack, jsonc-parser and portable-pty; those are unknown, not assumed compatible.
The source/API migrations and actual upgraded builds/tests remain pending.

All nineteen direct resolved versions match the latest stable column above.
Selected older transitive versions remain for their dependents' incompatible
version bounds; `cargo tree --locked --duplicates --target all` identifies:

- bitflags 1.3.2 through portable-pty versus 2.13.2 through current platform crates.
- nix 0.28.0 through portable-pty versus 0.32.0 through process-wrap.
- cfg_aliases 0.1.1 and 0.2.2 through those respective nix versions.
- syn 2.0.119 through strum/thiserror/Windows/zerocopy macros versus 3.0.10
  through current clap/serde and other macros.
- windows-sys 0.61.2 through errno/mio/serial2/tempfile/terminal_size versus direct
  0.101.0 and its updated dependents; windows-link consequently retains both
  0.2.1 and 0.101.0.

These are not overridden with incompatible releases. An all-target lockfile entry
for tokio 1.55.0 is introduced through js-sys; `cargo tree --locked --invert tokio`
prints no dependency for the native macOS target, so this is not evidence of a
new native asynchronous runtime.

License metadata for every updated/new graph package was reviewed. The new
jsonschema-graph offers MIT, utf_types offers Apache-2.0 or MIT, and the Windows
additions offer MIT or Apache-2.0. Existing simultaneous obligations still include
encoding_rs's BSD-3-Clause and Unicode-3.0 for ICU and Unicode data; MIT alternatives
are available for the updated crates offering LGPL or LLVM-exception choices.
No third-party source is vendored and the specifically noticed
unicode-normalization 0.1.26/tinyvec 1.13.3 pair is unchanged. The existing targeted
notices remain accurate; this metadata review does not replace the documented
target/feature-specific notice bundle required before compiled distribution.

## Provisional source migration and YAML design blocker

The validator lane explicitly retains Rust-engine pattern syntax so the
jsonschema upgrade does not change Unicode whitespace or regex acceptance.
It removes only the upstream-deleted error variant and retains fatal typed
backtracking/reference/nested evaluation handling. The YAML reader also explicitly
retains its former 250,000-node limit; the new upstream default is larger.
These source edits and a whitespace regression have not yet been executed.

The process lane identified a real Windows lifecycle difference:
process-wrap 11.1 waits for job descendants in `try_wait`, whereas Hydragen needs
to notice root exit and then terminate descendants that retain capture pipes.
The provisional Windows path polls the direct inner child before existing
nonblocking job-wide termination. Two Windows runtime regressions were added.
Native compile/runtime and console-restoration evidence remain unavailable;
the separate nonblocking user question asks which Windows verification route to use.

YAML migration is blocked on a product compatibility choice. Upstream 3.x
intentionally removes standard-type interpretation of local/legacy tags such as
`!int`, `!str`, and `tag:yaml.org,2002:!int`; it has no legacy alias option.
Existing tests require those aliases, including explicit numeric conversion of
quoted hexadecimal scalars and string/binary characterization.
Disabling unknown-tag rejection would neither preserve those type semantics nor
meet Hydragen's safety policy.

Relevant existing tests:
`tests/layer_manifest_yaml_scalars.rs` and
`tests/layer_manifest_yaml_integers.rs`.
Preservation needs a separately reviewed compatibility adapter or upstream support.
Alternatively, requiring standard `!!int`/`!!str`/`!!binary` spellings is an
explicit input-compatibility change requiring updated specifications, diagnostics
and tests. Keeping serde-saphyr 2 would leave the latest-direct-dependency goal unmet.
No existing legacy-tag tests have been weakened or removed; task 2.2 is incomplete.

## Approved compatibility update — 2026-12-28

The user selected **Require standard YAML tags**. The proposal now marks this as
breaking, and the design, layer-manifest delta, dependency-compatibility exception,
task 2.2 and shared design-question decision are aligned. The bounded implementation
will deliberately replace former alias acceptance with rejection/correction
regressions, while preserving standard resolved tag identities and all other
validation/resource/value contracts. This supersedes the preceding YAML design
blocker, not the remaining implementation and test requirements.

## Ongoing 90% policy verification — 2026-12-28

The complete updated Python policy suite passed: **56 tests**, including real
diff-cover, exact 90%/rounded-below-boundary cases, later 90/99/100% passing reports,
invalid/empty evidence, independent gates, retained low reports and upload safety.

Successful host command:

```sh
TMPDIR=/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode \
DIFF_COVER="$PWD/target/coverage-venv/bin/diff-cover" \
python3 -m unittest discover -s tests/coverage -v
```

The isolated venv contains diff-cover[toml] 10.6.0. Two earlier execution routes
were incomplete: Docker 55/56 encountered the linked-worktree `.git` path, and
the initial host 55/56 encountered macOS `/var` versus Git's canonical `/private/var`
temporary-path spelling. Selecting the approved canonical temporary directory
resolved that fixture environment mismatch without changing the inventory test.
The ongoing policy is verified; no 100% Rust coverage claim follows from it.

The initial Linux baseline timed out without a report. A retry exposed a missing
nested Docker mountpoint inside the read-only source bind. Its ignored target
directory is now prepared in the private clone before mounting the target volume,
and timeout cleanup targets only the owned container. A new baseline run is active.

## Linux baseline progress and Windows CI authorisation — 2026-12-28

The mountpoint-corrected baseline run passed the unchanged **50-test coverage
helper suite** and **24-test MSRV helper suite** on Linux arm64, matching the
baseline snapshot. Combined with the earlier stable/MSRV build and serial test
passes, baseline task 1.2 is complete. Default-parallel stability is still not
established by those runs.

Instrumented baseline library tests (75) and binary tests (310, plus the existing
ignored child driver) passed, followed by several integration targets. The run
then failed `fifo_setup_exit_and_timeout_reap_the_private_reader`: after its shell
killed itself, an orphan reader remained visible. This container used Python as
PID 1 without an init reaper. The retry will use Docker `--init` so adopted orphan
children can be reaped normally; no production or fixture assertion is relaxed.
No successful full Rust coverage run or validated report exists yet.

The user explicitly approved adding a GitHub-hosted Windows job. The proposal,
design, new test-ci delta and task 2.6 now include native stable/validated-MSRV
builds and ordinary tests, while keeping Linux jobs/coverage independent.
Authorisation covers adding the workflow, not a push or CI dispatch.
Interactive real-console mode restoration remains a distinct verification item.

## Successful unchanged Linux baseline — 2026-12-28

With Docker `--init`, the full unchanged instrumented Rust suite passed, including
the previously failing orphan-reader fixture. Report preparation validated all
**38 tracked Rust sources**, preserving the normal workspace/all-targets scope.

- Measured source commit: `90cdc7aeda31aa68035ac7bb2eb683d8f8fcdae5`.
- Covered/measured unique executable lines: **19,522 / 20,121 = 97.023011%**.
- Uncovered measured lines: **599**.
- Scope: Linux arm64, stable 1.99.1 with matching LLVM 23.1.1,
  cargo-llvm-cov 0.9.1, two build/test threads, init reaper.
- Raw report: `target/coverage-baseline/evidence/lcov.raw.info`.
- Validated canonical report/inventory:
  `target/coverage-baseline/evidence/canonical/`.
- Full per-module zero-hit line inventory:
  `target/coverage-baseline/evidence/summary.json`.

The local preparation used `workflow_dispatch` with explicit head=base and local
run/attempt values 1/1. Those identifiers are a local simulation, not a GitHub run.
No report was uploaded. This is baseline evidence, not upgraded-source coverage.

Inventory by behavioural family:

- Question definition/answer errors and schema evaluation/resource failures:
  `src/questions.rs` (48 lines), `src/questions/schema.rs` (94).
- Dependency verification, layer loading/editing/encoding and library errors:
  `src/dependencies.rs` (36), `src/layer_manifest.rs` (28),
  `src/layer_manifest/edit.rs` (27), `decode.rs` (6), `encode.rs` (3),
  `schema.rs` (17), `src/lib.rs` (19), `src/replacement.rs` (4).
- Author discovery, contacts, process failure/cleanup and preparation:
  `src/author_discovery/` modules (95 lines total).
- Diagnostics, source/error chains and CLI fact adapters:
  `src/diagnostics.rs` and submodules (74), `src/usage_errors.rs` and submodules (24).
- Interaction controls, terminal harness paths and cancellation:
  `src/interaction.rs` (18), `author_terminal.rs` (35), `author_wait.rs` (9),
  `src/question_prompts.rs` (8).
- Remaining author-input test paths (8), name-suggestion test paths (3) and
  presentation edge cases (2), plus CLI dispatch/reporting/test paths in
  `src/main.rs` (41).

Inline unit-test and fixture lines are included by the established metric.
The per-line inventory distinguishes those from production paths; necessary
failure assertions and defensive code cannot simply be removed to raise the score.
Gap-specific implementation still awaits a fresh post-migration report.

## Upgraded library and workflow checks — 2026-12-28

The granit-parser 3 API required explicit migration to public struct-variant
patterns and `ScalarStyle::is_plain()`. After correcting that compile failure:

- `cargo +stable test --locked --lib` — **75 passed**.
- `cargo +1.89.0 test --locked --lib` — **75 passed**.
- `actionlint .github/workflows/tests.yml` — passed.
- Updated coverage/workflow Python suite with canonical TMPDIR and pinned
  diff-cover — **58 passed**.
- MSRV Python helper suite — **24 passed**.

The Windows workflow addition (task 2.6) is implemented and locally linted/tested.
It has not run on Windows: no project push or CI dispatch has been performed.
Pure-library passes do not establish binary, integration, Windows or full upgraded
coverage success. Tasks 2.1/2.2/2.3 remain pending their focused/integrated evidence.

## Focused migration results and recurring parallel failure — 2026-12-28

All seven focused integration targets passed on stable and Rust 1.89.0:
`questions_schema` (15), `layer_manifest` (32), `layer_manifest_schema` (10),
`layer_manifest_yaml_scalars` (10), `layer_manifest_yaml_integers` (11),
`canonical_encoder` (9), and `yaml_field_order` (5): **92 tests per compiler**.
Together with the 75 library tests per compiler, this completes the focused
validator and approved YAML migration work (tasks 2.1/2.2).

The upgraded stable locked build passed. A default-scheduling full test run then
stopped in binary unit tests: 309 passed, one failed, one existing child driver
ignored. The failure is the recurring
`author_cutoff_preserves_profile_and_first_page_and_reaps_stalled_later_page`
fixture startup signal. Later integration/MSRV commands in that sequence did not
run. It is not dismissed as pre-existing or hidden through serial CI.
Test-only request/runner/context diagnostics have now been added to the fixture;
production clocks, deadlines, result handling and success assertions are unchanged.
The next default-scheduled recurrence run will establish where the sequence stops.

Windows cleanup acknowledgement was strengthened after review: root status is
separate from job-empty confirmation, with original bounded cleanup and abandoned
ownership retained. Native handle-based tests cover descendants with and without
captured pipes, cancellation, controlled deadline and delayed acknowledgement.
The existing target-specific windows-sys dependency now additionally enables
`Win32_System_Threading` for OpenProcess/WaitForSingleObject/TerminateProcess in
these native test liveness guards. This is a reviewed feature addition, not a new
dependency or asynchronous runtime. Native Windows checks remain pending.

## Windows cross-checks and fixture diagnosis — 2026-12-28

Both supplementary commands passed from macOS after installing their Windows
standard-library targets:

```sh
cargo +stable check --locked --all-targets --target x86_64-pc-windows-gnu
cargo +1.89.0 check --locked --all-targets --target x86_64-pc-windows-gnu
```

These typecheck the Windows-only implementation and test code on both compilers;
they do not link, run, or establish MSVC/native console behaviour. Warnings report
unused platform-conditional test helpers, not compile failures. Source/API
migration task 2.3 is complete; native execution remains part of tasks 2.5/5.1.

The diagnostic default-scheduled binary run failed two startup checks, with 308
other tests passing and the existing child driver ignored. For the preparation
test, the request trace contained only the start of the initial `user` request:
no fake-shell request log existed, context remained active with the simulated
clock frozen at its base, one process reservation was owned and the collector
had not returned. There was no completed request or observed `Failure::Abandoned`
at the assertion. The second failure was the GitHub stalled-request test's
two-second startup-log assertion.

This evidence identifies a fixture readiness bound coupled to concurrent OS
startup/scheduling, not the previously hypothesised capture-loss classification.
The bounded test-only correction gives startup its own allowance and measures
deadline/cleanup response only after actual readiness. Production discovery
lifetime, Author wait and capture cleanup bounds remain unchanged. The next full
default-scheduling run is still required; no pass is inferred from this diagnosis.

## Post-migration Linux coverage and macOS full-suite result — 2026-12-28

The fresh Linux arm64 run passed the instrumented workspace/all-targets suite,
coverage-policy helper suite and MSRV helper suite. Canonical report preparation
validated all 38 tracked Rust source files. The immutable local-only snapshot is
`c3b824967a303643ed7ed9dd08e76e87e48fa0fc`; it includes the migrated dependencies,
source changes and test-only startup-readiness correction. Evidence is retained at
`target/coverage-after-migration/evidence/summary.json`, with raw and canonical
LCOV alongside it. This is a local workflow-dispatch simulation, not a hosted run.

Coverage is **19,598 / 20,214 distinct measured lines (96.952607%)**, leaving
**616 zero-hit lines**. The one-time 100% target remains unmet. The fresh inventory
groups into:

- Validation, codecs, relationship/edit logic and library errors: 293 lines,
  including 94 in question-schema handling and 48 in question input/error handling.
- Author discovery, preparation and owned process failures: 112 lines.
- CLI dispatch, diagnostics, parser errors and result presentation: 141 lines.
- Interaction, terminal helpers, Author waiting and question prompts: 70 lines.

These include inline-test/helper lines as well as production paths. Each group
requires behaviour assertions, including concrete error formatting/source-chain
checks where applicable; counts alone do not justify exclusions or fabricated hits.
This completes the fresh inventory task 3.1, not its implementation tasks.

On macOS, the subsequent locked stable build passed. Default-scheduled tests
passed 75 library and 310 binary tests (one existing child-only driver ignored),
then passed integration targets through `interactive_add`. `interactive_init`
passed 70 tests and failed two: contextual organisation initial selection at one
review width, and slow-context early-Name elapsed time. The sequence stopped;
full Rust 1.89 commands did not run. The latter timer begins before terminal-lock
acquisition, so fixture lock waiting must be distinguished from child startup
before judging CLI responsiveness. The context failure's recorded Git calls
contained identity lookup but no context commands; its cause remains open.
Linux success does not replace these outstanding macOS default-scheduling checks.

## First coverage implementation pass — 2026-12-28

Four disjoint lanes added assertion-driven tests for the fresh inventory. Static
review provisionally approved discovery process ownership/cleanup tests,
interaction semantics and real raw-owner PTY tests, CLI diagnostic/source-chain
tests, question-schema failure contracts, and validation/write-path tests.
Production refactoring is limited to a private optional-selector callback seam and
two private filesystem-inspection seams. Review confirmed native operations,
ordering, validation, initial Skip, error handling and normal controls remain intact.
Directly constructed errors establish formatting/source contracts, not proof that
ordinary commands produce defensive states.

The integrated stable run compiled and passed **108 library tests**. Binary tests
reported **357 passes, three failures and one existing ignored child driver**.
Two new assertions incorrectly expected low-level resource wording on the outer
CLI error and prohibited native clap `tip:` text in an opaque fallback. Those
tests now assert the actual typed nested cause/limits and escaped native fallback
contract respectively; production behaviour was not changed.

The third failure was an empty result in an existing GitHub contextual-promotion
fixture. Its cause is not established. Scoped request/runner tracing now accompanies
an explicit expected baseline assertion before indexing, without recording response
bodies or stderr. No timeout change, retry or serial test setting was introduced.
That run stopped before integrations or full MSRV tests; no later success is implied.

The terminal-harness first-prompt timer now excludes waiting for its own test mutex
while preserving the one-second CLI responsiveness assertion. The separate
context-ranking failure has fixture-owned Git lifecycle/Trace2 diagnostics;
its original cause remains unconfirmed.

Corrected full stable and Rust 1.89 suites are now scheduled independently, and a
fresh Linux `gap-pass-1` measurement uses a frozen private snapshot and clean
profiles. Coverage gains and tasks 3.2–3.5 remain unverified until those results.
Panic/unreachable guards, immutable-serialization paths and defensive round-trip
checks reported by the lanes remain open; no exclusions or fabricated hits were
introduced to close them.

## First remeasurement and literal-100% conflict — 2026-12-28

The `gap-pass-1` Linux run passed the full instrumented suite, both helper suites
and canonical report validation for all 38 tracked source files. Local snapshot
`d074de72b1de76ddd3882ae6f87ae382449d5bd0` reports **22,074 / 22,380 lines
(98.632708%)**, with **306 uncovered lines**, down from 616. The denominator
includes the new inline tests; neither source inventory nor coverage filters
were narrowed. Evidence remains under `target/coverage-gap-pass-1/evidence/`.

The ongoing total gate passes. Local workflow-dispatch changed policy reports
validated N/A. A separately identified local PR simulation against baseline
`90cdc7aeda31aa68035ac7bb2eb683d8f8fcdae5` passes changed-line policy:
**2,289 / 2,348 lines (97.49%)** using pinned diff-cover. These are local synthetic
contexts, not hosted runs or a real PR comparison.

Independent residual review identifies meaningful further failure tests, but also
proven invariant and intentionally nonexecuted paths. Examples in this snapshot:

- `src/author_discovery/mod.rs:332`: an inner unreachable variant excluded by
  the outer match.
- `src/diagnostics/content.rs:139` and `add_verification.rs:210`: cases already
  handled by earlier branches.
- `src/layer_manifest/edit.rs:110–117`: failed revalidation of immutable,
  already-validated frozen answers; serializer/decoder agreement guards also
  cannot be reached without an actual disagreement.
- `src/dependencies.rs:339–342`: a Windows-only `cfg!(windows)` branch measured
  in the Linux artifact.
- Test panic arms, intentionally uncalled callbacks, and diagnostics evaluated
  only when a passing fixture fails.

Additional tests cannot execute the proven unreachable cases while preserving
their invariants. This conflicts with the literal one-time 100% criterion under
the unchanged scope and no-exclusion/safety rules. The target remains unmet;
maintainer direction is required before revising acceptance. No exclusions,
guard removal, fabricated hits or deliberate test failures are proposed.
Full macOS stable/MSRV results and native Windows execution remain outstanding.

## Approved acceptance revision and complete compiler suites — 2026-12-28

After reviewing the literal-100% conflict, the user explicitly selected
**Continue useful tests; revise one-time acceptance**. The change now requires
meaningful reachable-path testing, actual fresh coverage counts, and an
independently reviewed residual inventory. Measurement scope, defensive safeguards
and ongoing 90% gates remain unchanged. No new fixed one-time percentage is
selected, and the increment must not claim 100%. Proposal, design, specifications,
tasks and maintained coverage guidance now reflect that decision; strict OpenSpec
validation passes.

The corrected full macOS suites both passed:

```sh
cargo +stable test --locked
cargo +1.89.0 test --locked
```

Each compiler reports **900 passing tests**, with one existing child-only terminal
driver ignored, across 33 result targets including the empty doctest result.
Both include 108 library tests, 360 binary tests and all integration targets.
Ordinary test scheduling was preserved. This supports the current fixtures and
implementation, not retrospective proof of every earlier intermittent cause.
Native Windows runtime and manual real-console restoration remain unverified.

## Final currency recheck requires two additional upgrades — 2026-12-28

A fresh crates.io API observation of all 19 direct dependencies found latest
stable non-yanked `jsonschema` **0.68.0** and `jsonc-parser` **0.35.0**, newer than
the earlier resolved 0.67.0/0.34.2. The other 17 direct resolved versions match
their latest observed stable releases. Detailed requirements, versions, yanked
flags and published compiler declarations are retained in
`target/dependency-final-currency.json`.

The two Cargo requirements and targeted lockfile resolution were updated, without
changing root features/default-feature settings or intentional exact pins.
Fresh metadata describes **228 packages**, zero declared MSRV above 1.89, and
**40 undeclared MSRVs**. Metadata is not runtime/compiler proof. The refreshed
graph includes `email_address` 0.3.1 and resolved Diesel/Jiff/Darling families;
their feature paths, licenses and impact require review before completion.
Tasks 2.1 and 2.4 are reopened for the new final-state evidence rather than
carrying forward checks from older dependency versions.

Primary sources:

- [jsonschema 0.68 changelog](https://github.com/Stranger6667/jsonschema/blob/master/CHANGELOG.md):
  new canonical string-view field and referencing-error variants, and validator
  reference/pattern/dialect corrections. Hydragen's engine-syntax selection and
  offline/schema attribution contracts remain required.
- [jsonc-parser 0.35 release](https://github.com/dprint/jsonc-parser/releases/tag/0.35.0):
  AST property-range/comment representation changes, stricter scanner handling
  and a consistent 512-container nesting cap. Compare the earlier cap and
  Hydragen's acceptance/refusal behaviour explicitly before claiming compatibility.

The 900-test compiler passes above apply to their prior source/dependency state.
The second bounded test increment and these two upgrades still require focused,
full compiler, supplementary Windows and fresh Linux coverage verification.

The graph review finds 23 new or version-changed package records relative to the
earlier 212-package graph. Every package declares license metadata. New records
offer MIT/Apache-2.0 alternatives, with Jiff offering `Unlicense OR MIT`; none
introduces a new vendored asset or a compiled release. Existing
`THIRD_PARTY_NOTICES.md` explicitly defers a complete target/feature-specific
notice bundle until distribution, and its targeted Unicode notice remains correct.

The added duplicate family is `downcast-rs` 1.2.1 (portable-pty) versus 2.0.2
(Diesel), both constrained by upstream consumers. The six prior duplicate families
remain: bitflags, cfg_aliases, nix, syn, windows-link and windows-sys. The resolved
normal-dependency path includes `jsonschema -> email_address -> diesel -> jiff`;
the added macro/helper dependencies follow that upstream graph, not new Hydragen
database functionality. Root feature/default-feature declarations are unchanged.
The 228-package metadata and feature sets are retained in `target/final-metadata.json`.

## Refreshed focused results and approved JSONC depth rule — 2026-12-28

With jsonschema 0.68.0 and jsonc-parser 0.35.0, both stable and Rust 1.89 passed
**111 library tests plus 92 focused integration tests**. No call-site API
adaptation was needed for these final two upgrades. Engine syntax, schema-owned
constraints, offline references, typed error distinctions, strict JSONC tokens,
decoded values and canonical encoder regressions pass in those targets.

Read-only cached-source comparison established a JSONC acceptance expansion:
0.34.2's collected AST path counted object-property ranges and containers in its
depth stack; 0.35.0 limits actual containers to 512. A root object plus 256 nested
single-property objects previously exceeded the old range counter but fits the
new container counter. No newly narrowed depth acceptance for valid object-root
layer manifests was identified. Invalid non-object roots can instead fail depth
decoding before metadata validation, and diagnostic locations change.

The user explicitly selected **Adopt the consistent 512-container limit**.
The design and layer-manifest delta record that choice, including changed
diagnostics, unchanged strict-token guards and other content/resource limits.
The README states the decoder limit concisely. Boundary regressions remain to
be added and executed after the active full-build/test source freeze.
Neither source analysis nor earlier focused passes alone establish every depth
boundary. The prior 900-test results still do not validate this refreshed state.

## Refreshed full run still has intermittent fixture failures — 2026-12-28

Both refreshed locked builds passed. Stable tests reached `interactive_init`,
where 70 passed and two failed: promoted-context initial selection and the
slow-context fixture's Author-latency assertion (`context introduced a new wait
budget`) after reaching Author. The initial summary misidentified the latter as
startup; reading the complete failure excerpt corrects that attribution.
Rust 1.89 binary tests
reported 366 passes, one failure and the existing child-driver ignore; the
failure was an empty GitHub result where a later-page failure should retain the
earlier profile and membership records. These are not recorded as successful
full runs, and their causes remain open. Narrow request/runner and Git lifecycle
diagnostics are being added at the actual failed fixtures without changing
production timing, retrying within tests or forcing serial CI.

The final host helper check passed all **58 coverage/workflow tests**,
**24 MSRV-helper tests**, and `actionlint .github/workflows/tests.yml`.
These results verify policy/workflow structure, not native Windows runtime.

## Approved depth boundaries pass; abandonment is captured — 2026-12-28

After correcting the invalid-root test to Hydragen's existing
`MetadataError::NotObject` adapter, all **six JSONC depth tests and 19 question-schema
tests passed on stable and Rust 1.89**. The real CLI used its normal stack for
both source loading and deep-destination canonical updates at 512 containers,
with normal refusal at 513. Refusals retained source/destination bytes and directory
entries; signals, aborts and watchdog expiry would fail. These results establish
the tested macOS routes, not native Windows stack safety.

The same frozen sequence passed formatting, stable build and 111 library tests,
then stopped with 366 binary passes, one failure and the existing child-driver
ignore. This time the shared fixture retained concrete request evidence:
the first `user` profile helper ran, but its runner returned **`Failure::Abandoned`**
while the context was active and its 15-second deadline had not expired.
No GraphQL request followed, and the collector therefore had no profile to retain.
The full MSRV commands later in that sequence did not run.

This identifies the actual failure boundary rather than attributing an empty
result to the discovery deadline. It does not yet distinguish late child cleanup
acknowledgement from late capture/EOF completion inside the fixed cleanup budget.
Production timing remains unchanged. Independent review is selecting a bounded
fixture correction that preserves data-semantic assertions and real OS/process
coverage; successful retries alone are not a resolution.

## Second Linux remeasurement — 2026-12-28

The independent `gap-pass-2` snapshot
`9e0bfd35a6466248941789ead8889f8834435860` passed the full Linux instrumented suite,
both helper suites and canonical report validation for all 38 tracked source
files. It includes jsonschema 0.68.0, jsonc-parser 0.35.0, the bounded second test
increment, and default-stack CLI depth regressions. Counts are
**22,589 / 22,887 lines**, with **298 uncovered lines**.
Evidence is retained under `target/coverage-gap-pass-2/evidence/`.

This is not final-state evidence: the independently approved GitHub fixture split
is still being implemented. It will separate deterministic response-data contracts,
real helper argument/environment execution, and production process ownership while
retaining each layer's meaningful assertions. Production runner limits and failure
semantics remain unchanged, and any recurring production-adapter failure remains
an open issue. Remeasure after the resulting source diff settles.

## Final-source validation for PR handoff — 2026-12-28

The final local source passed:

```sh
cargo +stable fmt --all -- --check
cargo +stable test --locked --bin hydragen author_discovery::github::tests::
cargo +1.89.0 test --locked --bin hydragen author_discovery::github::tests::
cargo +stable build --locked
cargo +stable test --locked
cargo +1.89.0 build --locked
cargo +1.89.0 test --locked
cargo +stable check --locked --all-targets --target x86_64-pc-windows-gnu
cargo +1.89.0 check --locked --all-targets --target x86_64-pc-windows-gnu
```

Each full macOS compiler suite passed **922 tests**, with one existing ignored
child-only terminal driver. Each focused GitHub run passed 20 tests. Normal test
scheduling was retained. These successful runs are not a claim that every
previous intermittent fixture failure is fixed.

The final Linux arm64 workspace/all-targets producer passed the full instrumented
suite and both Python helper suites, then validated all 38 tracked source files.
It used a private, immutable local snapshot
**`a07e6bd0bf0294a13f9cd656a331114348b9b658`**. This synthetic commit exists only
in the coverage clone, not in the user checkout. A subsequent byte comparison
confirmed all **81 Cargo/Rust source and test files** match the measured snapshot.
Only planning/evidence documentation has changed afterward.

Final evidence remains in `target/coverage-final/evidence/`:

- `summary.json`: **22,760 / 23,055 lines (98.720451%)**, 295 uncovered.
- `lcov.raw.info` and `canonical/`: fresh raw and validated canonical evidence.
- `local-pr/` and `gate-results.json`: separately identified local simulations.

The unchanged gate path reports:

- Total: **PASS**, 98.72%, with the exact ongoing 90% predicate.
- Non-PR changed policy: validated **N/A**, not numeric full coverage.
- Local PR simulation against baseline
  `90cdc7aeda31aa68035ac7bb2eb683d8f8fcdae5`: **PASS**, 3,039 / 3,114 changed
  lines (97.59%), using pinned diff-cover 10.6.0.

The Linux environment retains Rust 1.99.1 / LLVM 23.1.1, cargo-llvm-cov 0.9.1,
the existing tracked-source scope, clean profiles and instrumented child-process
handling. Report/run IDs `1/1` describe local simulations, not GitHub evidence.
No real hosted PR comparison or Codecov/main-badge processing is claimed.

The final lockfile matches all 19 latest stable non-yanked direct versions in the
retained dated registry observation; post-refresh resolution is recorded in
`target/dependency-final-currency-post-refresh.json`. Compiler support remains
1.89.0; metadata review does not claim support for every untested platform.

The remaining merge-verification work is native Windows stable/MSRV execution
and separate real-console completion/timeout/Escape/Ctrl-C restoration checks.
Tasks 2.5 and 5.1 remain incomplete for that reason. The existing discovery/
context reliability backlog now includes the captured active-context abandonment
observation; production timing was not altered to conceal it. No further
implementation is part of this closeout.

### Closeout review disposition

Independent review approved the frozen change for **PR review**, subject to the
disclosed native Windows and real-console evidence gaps. The residual inventory
was independently reconciled against the final report: 295 lines across 27
residual files, with no omissions, duplicates or extras. Its classifications are
39 demonstrated invariants, four platform/privilege-specific lines, 190 test-failure
or intentionally uncalled lines, 24 mapping/observation uncertainties and 38
reachable-failure testing limitations.

Tasks 3.5 and 5.2 are complete on that evidence. Tasks 2.5 and 5.1 remain open;
the change is not archived as fully verified. The reliability observation and
Windows verification are retained in the project backlog. Approval for PR review
does not authorise or establish a commit, push, PR, hosted dispatch, merge or
publication.

## Focused baseline harness review — 2026-12-27

Static review only: no builds or tests were run in this review, and no Rust or
Cargo files were changed. The parent session owns isolated reruns and baseline
validation.

### Confirmed failure paths

- The contact-validation test uses `collect_responses_with_headers` in
  `src/author_discovery/github.rs`. Its context uses the real 15-second discovery
  lifetime. Each fixture response starts a shell and `/bin/cat`, and the request
  log is read successfully before the reported empty-choice assertion. This
  establishes that a fixture request ran, but not that its captured output was
  accepted. Missing or invalid contacts do not clear already published records.
- `request_output` discards process-runner failures with `.ok()`. Consequently,
  `collect_with` can return `Ok(())` with no records when the profile request
  fails, including when its output cannot be collected in time. An expired
  context can also prevent profile publication.
- `src/author_discovery/process.rs` allows only 100 ms of real time after child
  termination for child/capture completion. Unfinished capture threads produce
  `Failure::Abandoned`; GitHub discovery treats this as an unavailable response.
  This real-time window is independent of an injected discovery clock. Scheduler
  contention is therefore a plausible shared mechanism, not a confirmed cause.
- The preparation test freezes discovery time until `Fixture::started_pid`
  returns. Its PID signal is written only by the third GitHub request, after
  successful profile and first-page collection. Its two-second real-time,
  `yield_now` polling loop can fail either because setup is slow or because an
  earlier response was discarded and the third request never starts. Extending
  that startup timeout alone would not fix the latter case.

### Fix decision and validation handoff

No harness patch is justified by the available failure output alone. Freezing the
contact test's clock would remove its unrelated lifetime dependency but would not
address the independent capture cutoff. Increasing startup waits or adding fixture
delays would likewise not establish that output capture is reliable. Production
timing, cleanup ownership, and all meaningful assertions remain unchanged.

The parent's isolated reruns should distinguish these mechanisms before selecting
a fix: whether the failed contact case reached one or both logged requests,
whether its context remained active, and whether preparation logged one, two, or
three requests before the missing PID signal. If failures recur with an active
context, inspect the process runner's failure classification and capture completion
rather than assuming the simulated discovery deadline expired. No baseline pass,
deterministic reproduction, or root-cause confirmation is claimed here.
