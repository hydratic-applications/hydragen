# Shared diagnostic presentation verification

## Implemented scope

The CLI now uses one ordered supporting-block/row model for application-authored
context, choices, recovery and source headings. Labels use help's bold-cyan
palette; escaped values and ordinary prose remain normal. Related rows stay
adjacent, distinct blocks have one empty separator, and source-group continuation
lines retain their indentation. Operational errors and warnings preserve roles
through actual delivery rather than flattening a plain body first.

The migration covers content/schema/association, question/answer locations and
resources, add verification, remove selection, operational/staging/completion
failures, known/opaque parser envelopes, warning delivery and neutral result
headings. Result counts remain dim. The generic orphan answer-migration Tip is
removed; useful cause-specific recovery remains. Native help, prompts, rejection,
cancellation, provenance, progress and library/external payload contents retain
their existing boundaries.

The maintained [family matrix](../../../docs/cli-diagnostic-families.md) records
the complete audit dispositions and their coverage. The
[diagnostic reference](../../../docs/cli-diagnostics.md) and agent guidance define
construction, escaping, delivery and future-error obligations.

This is presentation-only. It does not implement the separately agreed
operation-specific validation policy, guided removal, automatic answer migration
or a checking command. Existing schema acceptance, source access, parser-first
ordering, file-operation safety, streams, exits and reporting-state rules remain.

## Final execution

Validation on 28 December 2026 used Apple Silicon macOS, explicit toolchains,
resource-admitted foreground jobs, `CARGO_BUILD_JOBS=1`, and serialized tests:

- `cargo +stable fmt --all` and `cargo +stable fmt --all -- --check`: passed.
- `cargo +stable test --locked --test diagnostic_presentation_guard -- --test-threads=1`:
  **5 passed**. This includes synthetic new-label, writer and delivery-bypass
  negatives and the canonical palette assertion.
- A focused stable run of `interactive_add`, `interactive_diagnostic_roles`,
  `interactive_init`, `interactive_operation_diagnostics`, `interactive_remove`
  and `interactive_usage_errors`: **109 passed**.
- `cargo +stable test --locked --no-fail-fast -- --test-threads=1`:
  **1,017 passed**, no failures, one existing ignored child-driver test.
- `cargo +stable clippy --locked --all-targets -- -D warnings`: passed.
- `cargo +1.89.0 test --locked --no-fail-fast -- --test-threads=1`:
  **1,017 passed**, no failures, the same existing ignored test.
- Explicit stable build of `hydragen` in this worktree's `target` directory: passed.

Final logs are session evidence under approved temporary storage as
`diagnostic-final-{0..7}.log`; tests do not consume these logs or planning files.
The final candidate's implementation-asset SHA-256 is
`d1f2934ace7c14d56663d071221898d88ca863556f15c87ee581d1f89d82749e`,
covering sorted file paths and bytes under `src/`, `tests/`, `schemas/`, plus
`Cargo.toml`, `Cargo.lock` and `build.rs` (118 files). Documentation-only closure
does not change that implementation fingerprint.

Linux and Windows were not executed in this session. No default-parallel full
suite success is claimed.

## Actual delivery and terminal experience

The final runs saved actual terminal transcripts under
`diagnostic-final-evidence/` in approved temporary storage. Parent review compared
representative normal/narrow styled and plain output for:

- The reported orphan answer group: separate Answer group/Available answer keys
  blocks, retained pointer/key values, no generic Tip, unchanged file state.
- Source-question and answer-schema failures: related Field/Constraint rows,
  separate location/rule/recovery blocks and preserved root location.
- Parser missing-input/choice/recovery output: shared label hierarchy and
  Usage/Example adjacency, including native narrow usage wrapping.
- Duplicate warning followed by a dependent error: neutral Tip label, severity
  confined to headlines, existing ordering and one invocation opening gap.
- Added/Already present/Removed/recorded-answer result sections: neutral labels,
  dim counts, unchanged item order and single-result status behavior.

The experience remains quiet and scannable: consistent hierarchy improves beauty
and familiarity without extra decoration; explicit spacing makes correction and
context easier to find. Native controls and help retain their existing interaction
and wrapping, while errors retain useful locations and accurate file state.
Raw ANSI inspection confirmed resets before values; positive role assertions
check that styled data cannot masquerade as an authored label.

The failed-observation warning cannot reliably be induced through the public
CLI. Two bounded source tests inject a writer into the same production observation
composition and warning-delivery path:

- `failed_observation_delivery_keeps_roles_blocks_stderr_and_one_shared_opening_gap`
- `failed_observation_delivery_is_best_effort_even_when_gap_or_body_writes_fail`

Both passed on stable and Rust 1.89.0. They cover rich escaped context, ordering,
prefix/body/partial write failures, no explicit flush, unchanged created bytes
and no retried opening gap. Their later completion write is simulated subsequent
writer output—not an end-to-end command-completion test. These seams do not test
OS stderr acquisition. Actual duplicate-warning PTY/process fixtures separately
cover real routing, ordering and subsequent command outcomes.

## Review and corrective iterations

Independent review approved the implementation plan, production migration,
warning-delivery seam and typed delimiter refinements. Integration review required
anchoring style assertions at the authored label and universally rejecting ANSI
in plain mode. Those fixes and their synthetic negatives were reviewed and passed.

The first integrated run passed the structural guard but rejected correct
production output because test expectations used console's cyan/bold byte ordering
instead of the shared clap palette. The tests now use the authoritative palette
primitive, with an independent exact-byte check. No production styling was
changed to accommodate that mismatch, and strong anchoring/value checks remain.
Earlier source runs exposed test-only access/layout assertions; all were corrected
and passed in the final runs. No failures were skipped or production timing limits
relaxed for this work.

The structural guard is intentionally bounded, not a full Rust parser or arbitrary
data-flow proof. Future output paths still require inventory, role-aware tests
and review; native/opaque exemptions do not excuse adjacent authored labels.

Final independent acceptance reconciled the logs, reproduced the implementation
fingerprint, and inspected representative plain/raw ANSI terminal captures. No
implementation, test, documentation or evidence blockers remained. Installation
of the local development executable is a separate backed-up atomic operation,
not certified by source review or these test results alone.
