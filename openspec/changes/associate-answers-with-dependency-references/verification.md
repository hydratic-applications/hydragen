# Answer-key prerequisite verification

## Scope

Implemented `associate-answers-with-dependency-references` only in
`feat/remove-layer-dependencies`. `remove-layer-dependencies` remains a separate
subsequent change in the same planned branch/PR. No removal command, archive,
automatic migration, registry retrieval, or upgrade workflow was implemented.

## Behaviour checked

- Exact stored local paths and classified versionless published names supply
  typed answer keys, separately from declared display names.
- Complete-document loading, validation, encoding, and final reparsing reject
  orphan groups and duplicate derived keys without source access. Field and
  standalone supplied-map validation remain structural.
- Saved, file, inline, collected, and prompted routes use retained effective
  keys. Existing aliases and repeated new aliases preserve their governing
  reference; alternate supplied keys fail rather than silently matching.
- Source-question compilation, required/optional policies, falsy/null values,
  resource limits, strict decoding, conflicts, and no-write failures remain
  covered. Existing source verification remains separate from offline association.
- All five formats preserve arbitrary supported values and native output limits.
  Canonical roundtrip checks and atomic replacement remain in place.
- Legacy and mixed old/new local groups fail before prompting, explicit-answer
  decoding, staging, or writing. Detailed manual migration guidance covers both
  stored and supplied maps and the undetectable mixed local/published legacy case.

## Automated validation

Validation used the required resource-admission helper. Rust commands explicitly
select a toolchain because this environment has no rustup default.

- `cargo +stable test --locked -- --test-threads=1`: **830 passed**, no failures,
  one existing ignored child-driver test.
- Parent-run `cargo +1.89.0 test --locked -- --test-threads=1`: **830 passed**,
  no failures, the same one ignored child-driver test across 35 test targets.
- Focused 12-target regression suite: **139 passed**.
- Final collection/diagnostic/interactive-add refinement run:
  `cargo +stable test --locked --test answer_keys_collection --test add_diagnostics --test interactive_add`:
  **20 passed**.
- Phase-1 checks: six association tests, 27 shared-schema unit tests, and two
  diagnostic unit tests passed before dependent collection work began.
- `cargo +stable clippy --locked --all-targets -- -D warnings`: passed.
- `cargo +stable fmt --all -- --check`: passed.
- `python3 scripts/check_rust_version.py`: passed, declared MSRV **1.89.0**.
- Strict OpenSpec validation and `git diff --check`: passed before final review.

The default-parallel full suite encountered the unchanged init timing test
`slow_context_keeps_name_early_freezes_fallback_and_cleans_up_on_timeout_or_cancel`
at its one-second Name-startup assertion. The serialized full suite passed that
test. Neither the assertion nor init/discovery behaviour was relaxed; this report
does not claim the default-parallel run passed.

## Terminal and documentation review

The parent ran **20 bounded real-PTY cases** at 40 and 80 columns, both styled and
`NO_COLOR`: root/init/add help, orphan failure, and successful guided answer
collection. Each process had a finite deadline and child cleanup. Review artifacts
are in the session temporary directory under `answer-key-terminal-review/`;
they are evidence for this run, not implementation or test inputs.

Observed:

- Help stays plain, wraps prose, and preserves the inherited next-line descriptions,
  examples, and section hierarchy.
- A source named `design-system` at `../shared-dir` retains the declared name in
  question context and completion while saving answers under `../shared-dir`.
- Orphan diagnostics identify the group and available key, explain manual
  correction, report no changes, and do not enter the question flow.
- Narrow and colour-disabled flows preserve native control layout and meaning.

Experience assessment: the existing hierarchy remains calm and scannable; names
make prompts familiar, while exact key locations make corrections actionable.
The command goes directly to the useful question and one completion, without
added branding or generic instructions. Functionality and ease of use are backed
by route, no-write, and alias tests; visual consistency and quiet interaction
support the foundations' beauty/enjoyment goals without a new style.

An independent review approved the schema phase, documentation, and final code
integration with no blocking defects. Maintained documentation received a
first-time-reader review and a check of 350 local links/anchors. Historical
completed artifacts and archived schemas were left unchanged.

## Platform coverage

Stable and minimum-supported Rust validation is complete on Apple Silicon macOS.
Windows and Linux execution have not been performed in this session.

## Validation after integrating remote main

On 28 December 2026, the combined answer-key/removal branch incorporated remote
main at `0247b19`. Serialized full stable and Rust 1.89.0 suites each passed
**1,001 tests**, with one existing ignored child-driver test. Stable all-target
Clippy with warnings denied, formatting, strict validation of both OpenSpec
changes, and the explicit stable binary build passed.

Moved add help examples retain exact declaration-derived keys and manual
migration guidance within upstream's shared structured help. The earlier
plain-help observation describes the pre-integration renderer; eligible terminals
now use shared styling and one invocation-opening line. Single-layer unwrapped
answer input remains an unimplemented proposal.

Independent merge review approved the reconciled answer-key behavior. A
staged/installed-executable smoke test saved answers under `../source` while
displaying the declared name `design-system`, then removed that declaration and
its complete answer group without reading the unavailable source. The existing
executable was backed up and atomically replaced; the stash backup was retained.
