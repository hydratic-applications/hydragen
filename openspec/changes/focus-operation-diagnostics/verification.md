# Operation-focused diagnostic verification

## Scope and status

The repository implementation passed full stable and Rust 1.89.0 suites,
all-target Clippy and formatting on 29 December 2026. Independent reviews accepted
the planning artifacts, execution boundaries, core cleanup API and preservation
checks, shared path/delivery implementation, and bounded follow-up fixes.

This record covers `focus-operation-diagnostics`, not the earlier broad-warning
runtime. Historical verification remains unchanged. No commit, push, PR update
or local executable installation is part of this implementation pass.

## Executed gates

Final-source execution used admitted foreground jobs, explicit toolchains,
`CARGO_BUILD_JOBS=1`, the locked dependency graph and serial tests.

- `cargo +stable test --locked --no-fail-fast -- --test-threads=1`:
  **1,084 passed, zero failed, one existing ignored**, across 43 reported targets.
- `cargo +1.89.0 test --locked --no-fail-fast -- --test-threads=1`:
  **1,084 passed, zero failed, the same one ignored**, across 43 reported targets.
- `cargo +stable clippy --locked --all-targets -- -D warnings`: passed.
- `cargo +stable fmt --all -- --check`: passed.
- Strict validation of this change and the still-unimplemented guided-removal
  proposal: passed.

The ignored test is the existing child-only author-terminal driver, not skipped
coverage of this change. The final logs are retained locally in
`focus-diagnostics-gates-zsgj1dho` under the session temporary directory.
The command runner records the successful exit codes; an empty format log alone
is not the evidence of that command's exit status.

Earlier runs are not counted as passing final gates:

- Initial stable execution compiled all targets and found 23 failures: 22
  superseded path/help expectations and one real contextual-wrapper `Display`
  regression. The wrapper now delegates to its underlying error's `Display`
  while CLI rendering still uses typed context. Tests retain the original error
  kind, value and source-chain checks.
- The next stable run found one remaining absolute self-path expectation in a
  unit test. Only that expectation changed; all its field, rule and recovery
  assertions remain.
- A subsequent stable/MSRV pair passed but Clippy found retained inspector
  internals unused after removal stopped invoking broad advisory audits. The
  existing publicly exported budget/report abstraction now has a documented
  public opt-in `inspect` operation. Private injection callbacks remain private,
  and no routine command invokes the advisory inspector again.
- The first standalone smoke harness incorrectly expected a pinned published
  reference in a result that correctly uses its already-known name. The harness
  expectation was corrected without changing application code.

Some admission waits were blocked by macOS memory pressure. No tests executed
during those waits; the later admitted jobs performed the recorded checks.

## Tested contracts

### Relevant cleanup facts and unchanged safety

Core and removal integration tests cover an existing answers-object member at a
schema-derived selected key, proven selected owners, absence of known surviving
owners, and unresolved survivors preventing otherwise-permitted deletion. These
facts are payload-free, retain original occurrence indices, are collected without
the display cap, and are recomputed in frozen-plan proof.

Silent cases include unmatched legacy answers, known shared surviving ownership,
opaque containers alone, absent selected members, invalid selected strings without
invented ownership, unrelated invalid metadata/questions, and unrequested audit
limits. Positive withheld-cleanup cases and overflow reporting are tested
separately; silence is not a claim of complete validity.

Required readiness, guarded decoding/resource limits, object/dependency shape,
complete declaration universe, conservative name lookup, authoritative
classification/associations, exact mutation proof, native representability,
guarded round-trip and atomic replacement are retained. Five-format tests check
decoded preservation, while shared writer tests retain staging, permission,
cleanup-failure and truthful state coverage. Strict add/init and generic
load/identity/validation/encoding regression suites also passed.

Removal no longer compiles unrelated own questions or collects broad original,
remaining or source-content audits merely to populate warnings. The retained
shared inspector is explicitly advisory, does no file access or mutation, cannot
authorize edits, and is not a saved-answer evaluation API.

### Shared layer-context paths

Adapter units, captured command tests and affected diagnostic family fixtures
cover layer-root-relative self paths, nested invocation, resolved siblings,
component-prefix lookalikes, conservative unknown alias/outside/recovery paths,
hostile leaves and unchanged absolute references, answer keys and metadata.
Formatting adds no filesystem observations or canonicalization and does not
rewrite opaque causes.

Nested invalid/missing-name removal has captured coverage for a selected
`layer.json` plus one neutral `Layer root:` supporting row on stdout, silent
stderr, complete decoded-value preservation and no staging leftovers. The row
belongs to the same fallible completion write/flush. Valid-name results and
same-root fallback results do not acquire this additional context.

Native Windows cross-volume cases are conditional test code, not evidence of a
Windows execution. This session executed on Apple Silicon macOS; Linux and
Windows runtime behavior were not tested here.

### Success-first delivery and terminal presentation

Production init/remove use the shared completion gate: prefix, body and flush
must return successfully before relevant post-write warnings. Tests check
completion-first call order, best-effort warning failure, suppression of queued
warnings after completion prefix/write/flush failure, truthful already-written
state, and one invocation-opening attempt.

Compact init completion now flushes explicitly. Guided native completion retains
its own behavior. Selection/discovery warnings retain their earlier timing.
Streams, exits, style gates, cancellation distinctions and no-rollback behavior
remain tested. Program-order delivery does not promise receipt order across
independently redirected stdout and stderr.

Captured and PTY suites exercise root/init/add/remove help, results and failures
at normal/narrow widths, including `NO_COLOR`, CI/redirection, relevant warnings,
quiet preservation cases and hostile values. The bounded presentation guard
still checks typed labels and actual production delivery routes; it is not a
general Rust data-flow proof.

## Standalone CLI smoke and human review

A separately admitted smoke ran 40 isolated cases against the actual built
`target/debug/hydragen`: captured execution plus 40/80-column styled and
`NO_COLOR` terminals for legacy removal, withheld cleanup, nested invalid-name
fallback, nested strict-add failure, ordinary add/init, and root/remove help.
All 40 cases passed, including source/project-file preservation, quiet legacy
answers, success-before-warning, one opening gap, and no saved-payload leakage.
No installation was attempted.

The built executable's SHA-256 was
`637867b0544aec54b1bd5f34dfe9108085c0e86cb7d1160c15e59c1f72677488`.
Local captures are under `focused-diagnostic-smoke-vn873jff` in the session
temporary directory.

The actual legacy capture contains only `✓ Removed layer-a from layer-b.` after
the normal opening gap. Human review also inspected the positive cleanup warning,
the nested fallback's neutral `Layer root:` row, nested error context and the
shared normal/narrow help/results. The review checked useful hierarchy,
understandable bases, quiet routine success, preserved absolute recovery context
where needed, and readable styled/plain output—not only assertion counts.

## Remaining boundaries

No comprehensive checking command, guided removal, registry access, automatic
migration, schema acceptance change, locking, stale-content check, concurrent
merge or stronger durability guarantee was introduced. The guided-removal
proposal is reconciled to this reporting baseline but remains unimplemented,
including its open all-non-string dependency-array interaction question.

Specification synchronization/archive must retain the documented dependency
order of unarchived predecessors. Publication or installation requires a
separate request; the installed development executable still represents the
previous verified snapshot.
