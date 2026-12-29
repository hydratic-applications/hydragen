# Verification: local self-dependencies and new cycles

Verified on 2026-12-29 on Apple Silicon macOS with Hydragen 0.1.0 and
`RUSTUP_TOOLCHAIN=stable` (`rustc 1.99.1`). No commits, publishing, or archive
operation were performed.

## Outcome

The implementation and reviewed scope are complete. Full Rust tests,
compatibility helper tests, the current candidate semantic corpus, and formatting
pass. Strict Clippy does **not** pass: its remaining three findings concern the
unchanged init error type, not the new dependency errors. No lint allowances
or unrelated init refactoring were introduced.

## Final validation

- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --no-fail-fast`: **1,009 passed, 0 failed, 1 ignored**
  across 36 test targets, including the zero-test documentation target.
  The ignored test is the existing child-only controlled author terminal driver;
  its parent terminal tests run normally.
- Isolated Python with the repository's pinned `jsonschema==4.25.1`:
  `python scripts/run_compatibility_tests.py`: **39 passed**.
- Maintained assessment schema validation and candidate corpus execution through
  `compatibility_support.Schemas`, `compatibility_corpus.corpus`, `select`, and
  `run_cases`: **11 cases passed**. Package and actual executable version agree
  at 0.1.0. No test/runtime version override was used.
- `openspec validate clarify-local-self-dependency-error --strict`: passed
  with the completed checklist; apply reports **15/15 tasks complete**.
- `git diff --check`: passed.

Heavy validation used the required admission/claim helper and kept the command
in the foreground for the job lifetime. The final integration ticket was
`33709c02-16d6-4475-ab51-61e7fe9959ac`.

## Strict lint limitation

`cargo clippy --locked --all-targets -- -D warnings` reports only
`clippy::result_large_err` for the existing 152-byte `InitCreationError` at:

- `src/lib.rs:269`
- `src/lib.rs:278`
- `src/lib.rs:290`

`src/lib.rs` is unchanged by this increment. The initial implementation also
triggered this lint through the new incomplete-check payload; boxing the optional
edge evidence removed every new `DependencyError` finding without changing
diagnostics or traversal behaviour. Strict lint remains a non-green validation
result, not a waived or passing check.

## Behaviour and regression evidence

Maintained tests cover:

- `tests/dependencies.rs`: local identity versus equal names; direct and aliased
  self-reference; two-layer and longer return paths; shared subgraphs across
  several proposed roots; downstream loops with and without another branch
  returning to the destination; first-effective-argument alias deduplication;
  independent failure ordering; transitive loading/compatibility evidence and
  warning deduplication; long valid chains; re-add traversal exclusion.
- `src/dependencies.rs` private tests: exact inclusive work budgets, reference
  replay charging, invocation-wide accounting, later-root exhaustion, and a
  refused new node followed by a proven path through admitted identities.
- `tests/add_diagnostic_support/mod.rs`, `tests/add_diagnostics.rs`, and
  `tests/interactive_add.rs`: compact self-dot output; existing/nested/alias
  attribution; proven cycle and incomplete-check diagnostics; inner
  file-as-directory evidence and dependency-specific recovery; escaping,
  source ordering, no-prompt/no-write state, and plain/styled equivalence.
- `tests/questions.rs`, `tests/interactive_questions.rs`, `tests/add.rs`, and
  `tests/layer_compatibility.rs`: traversal does not collect transitive answers
  or bypass compatibility; direct question order and frozen source behaviour
  remain intact; answer-only and repeated relationships retain the direct scope.
- `tests/compatibility/corpus.json`: five additive cases for existing self,
  new-cycle refusal, incomplete-check refusal, downstream-loop acceptance, and
  re-add without a transitive audit. No previous case or expectation was changed.

One compatibility helper previously selected the final corpus case by array
position. It now selects `add-unsupported-source-refusal` by ID, preserving the
same required-diagnostic assertion. Existing direct-only question fixtures were
replaced with valid transitive sources containing required unanswered questions:
they now prove the intended no-transitive-answer rule without conflicting with
the deliberate new-edge reachability check.

## CLI experience review

Real pseudoterminal tests exercise 40, 80, 100, and 120 columns in styled and
`NO_COLOR` modes with bounded waits and owned child cleanup. Inspected saved
ANSI and plain captures for compact self-dot, longer cycles, transitive
file-as-directory failures, and adjacent distinct-directory name conflicts.

- **Visual appeal:** One severity-coloured headline, normal supporting text,
  consistent opening spacing, and no banner or frame keep one-shot errors calm.
- **Enjoyment:** The self-reference case no longer requires reading duplicate
  identities, a uniqueness rule, or unrelated rename advice.
- **Functionality:** Cycle chains explain the proposed edge. Incomplete checks
  retain the actual inner directory/reference/cause and truthful no-change state.
- **Ease of use:** Recovery targets the relevant source or declaration rather
  than incorrectly suggesting moving the invocation directory. Longer paths
  remain available for diagnosis and naturally wrap rather than being truncated.

Raw local logs and terminal captures are saved under:

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-cycle-validation/`

These are local evidence, not required build assets or permanent repository
fixtures. Reproducible fixtures remain in the maintained test locations above.

## Review and scope boundaries

Independent source review approved the algorithm, error adaptation, regression
coverage, fixture corrections, and boxed evidence payload. The review found and
corrected one misleading recovery tip for transitive file-as-directory failures.

The foundations preserve the user's self-reference and circular-chain examples.
README, diagnostic reference, both relevant AGENTS boundaries, and design-question
notes match the implemented incremental scope. No glossary entry or schema
change was needed.

Remaining limits:

- Graph counters bound traversal work, not wall-clock time, filesystem delays,
  layer-manifest size, or schema compilation cost.
- Published references are opaque offline boundaries; this is not proof of
  comprehensive graph validity. Plans remain read-only filesystem observations,
  not locks against concurrent edits.
- Windows, Linux, and the separate MSRV toolchain were not run in this local
  verification. Existing CI remains responsible for its platform/compiler matrix.
- No trusted PR/release comparison SHA was supplied. Current candidate corpus
  and synthetic history checks passed, but no full historical PR/release
  assessment is claimed and no comparison baseline was invented.
- Protected publishing integration remains separate, as required by policy.

## User wording refinement

The user subsequently selected `A layer cannot be added to itself.` and removed
the redundant choose-another-directory tip for attempted self-adds. Stored
self-dependencies retain their useful declaration-removal correction. Library
display, shared CLI adaptation, specification, reference examples, exact output
tests, and the new unreleased corpus expectation are aligned.

Follow-up validation passed after this wording refinement:

- Binary unit tests: 397 passed, 1 existing child-driver ignored.
- Captured diagnostic tests: 2 passed.
- Dependency integration tests: 40 passed.
- Add pseudoterminal tests: 14 passed, including styled/plain checks at the review
  widths and absence of a tip for dot, alias and nested attempted self-adds.
- All 11 current semantic corpus cases and both assessment schemas passed.
- Rust formatting, diff whitespace checks and strict OpenSpec validation passed.

Inspected the new narrow-terminal capture: one self-add headline and one
no-files-changed state, without a tip or extra source context for direct `.`.
Follow-up logs use the `wording-` prefix and `wording-terminal/` directory under
the local evidence directory above. The full-suite and lint results earlier in
this record precede this text-only refinement; no second full-suite or strict
lint pass is claimed.

## Integration with main for PR #32

Merged main at `c7c15998004971007b919deab6377eca700be0d3`, matching the base
commit independently reported by GitHub. The single textual conflict was in
`tests/add.rs`: retained both main's exact persisted-answer assertion and this
branch's explicit assertion that transitive answers are absent. Main's compact
answer-save results and grammatical inline-list changes remain intact.

Validation of the merged result on the same local stable toolchain:

- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --no-fail-fast`: **1,019 passed, 0 failed, 1 existing
  child-driver ignored**.
- Compatibility helpers and synthetic histories: **39 passed**.
- All maintained assessment records are schema-valid; all **11 current
  semantic cases passed**.
- No unresolved paths or conflict markers remain; staged whitespace checks pass.

No lint, platform/MSRV matrix, or historical PR evaluator rerun is claimed for
this conflict-resolution increment. The local logs are under
`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-cycle-merge-validation/`.

## Windows expected-transcript correction

PR #32 run `52441247121`, Windows job `162224588863`, failed the captured
diagnostic family at commit `78ef1a3`. The actual self-dot error retained a
conservative declaring-base row for the Windows extended canonical path. The
fixture's expected transcript did not: it inserted that row by replacing a
`Tip:` anchor which the user had explicitly removed from self-add errors.

Corrected only the expected-transcript fixture. The helper now inserts context
after the headline, keeping operation state in a separate block when no recovery
exists and preserving the existing details/recovery layout otherwise.
A platform-independent regression uses an extended Windows path to assert both
exact no-tip and recovery transcripts. No production diagnostics, accepted input,
identity evidence, path behaviour, or historical corpus expectation changed.

Local validation after the correction:

- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --test add_diagnostics --test interactive_add`:
  **3 captured-diagnostic tests and 15 terminal tests passed**, including the
  new expected-transcript regression in both targets.
- Diff whitespace and the new none-impact assessment schema: passed.

These local runs do not execute the Windows runtime. The pushed PR's Windows
stable/MSRV CI job provides platform confirmation; its outcome must be checked
separately rather than inferred from macOS results.
