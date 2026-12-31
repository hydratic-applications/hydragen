# Direct dependency removal verification

## Scope

Implemented `remove-layer-dependencies` on `feat/remove-layer-dependencies`,
following the verified answer-key prerequisite in the same branch. No source,
content, workspace, contribution, or Git deletion; no registry, rendering,
upgrade, archive, commit, or PR creation was performed.

## Behaviour checked

- `hydragen remove <LAYER>...` requires selections and never prompts.
  Global `--non-interactive` works before or after the command.
- Exact stored references take priority, with no dependency path interpretation,
  directory inspection, or source loading for an all-exact batch. Missing or
  invalid selected and unselected sources do not block that route.
- Name requests consider every direct identity, including exact-selected entries.
  Missing local identity blocks the whole name-resolution batch, including a
  published-name request. Ambiguity is counted by declaration, including local
  aliases to the same directory.
- Focused source-identity loading reuses guarded decoding, maintained structural
  schema and offline associations, without compiling source questions or
  traversing transitive dependencies. Normal loading remains unchanged.
- Plans freeze selected indices, references, typed answer keys, optional names,
  request order and discovery observations before writing.
- Complete associated answer groups are removed, including empty groups and old
  question IDs. Survivor order and unrelated values remain unchanged. Final
  dependencies/groups are omitted under the specified rules; an unrelated
  pre-existing empty answers object is preserved.
- Unknown or ambiguous selections fail the complete batch without formatting.
  Re-adding cannot recover deleted answers. Sources, inputs, project/workspace/
  contribution and Git files remain untouched.
- Canonical output is reparsed, validated and compared with intended data before
  shared atomic replacement. Pre-write, staging/cleanup and already-updated
  reporting failures retain truthful state.
- Trusted parser context and shared diagnostic composition include remove.
  Completion uses known names or escaped references without display-only reads.

## Automated validation

Rust build, test and lint commands used resource-admitted foreground execution
and explicit toolchains; the environment has no rustup default.

- Core-focused validation: **294 tests passed**, including 20 removal tests,
  related core/add/init regressions and shared replacement failure/cleanup tests.
- `cargo +stable test --locked -- --test-threads=1`: **867 passed**, one existing
  ignored child-driver test.
- Parent-run `cargo +1.89.0 test --locked -- --test-threads=1`: **867 passed**,
  no failures, the same ignored child-driver test across 38 test targets.
- After the final help-only clarification, parent-run Rust 1.89.0 CLI, core
  removal, captured/PTY and parser checks: **359 passed**, one ignored.
- Expanded focused CLI/removal/parser/PTY validation: **367 passed**, one ignored.
- Final CLI/help regression run after narrow-help polish: **329 passed**, one ignored.
- `cargo +stable clippy --locked --all-targets -- -D warnings`: passed, including
  a parent rerun after the final help clarification.
- `cargo +stable fmt --all -- --check`: passed, including the final parent rerun.

The prerequisite's default-parallel full run encountered an unchanged one-second
init startup-timing assertion. Its serialized stable/MSRV suites passed; removal
validation also uses serialized full suites without relaxing that assertion.
This report does not claim a successful default-parallel full run.

## Terminal and documentation review

The parent ran **44 bounded real-PTY cases** at 40/80 columns in styled and
`NO_COLOR` terminals: root/init/add/remove help, missing arguments, exact missing
source removal, deduplicated batches, unknown mixed batches, unavailable name
lookup, same-source alias ambiguity, and successful name lookup with source
questions that would fail compilation. Fixture checks proved answer cleanup and
project/source preservation. Each process had a deadline and child cleanup.
Transcripts are session evidence under the temporary `remove-terminal-review/`
directory, not build or test inputs.

Experience assessment:

- **Beauty and enjoyment:** remove joins the existing quiet CLI family with
  compact green results, no frame/banner/confirmation, and stable plain equivalents.
- **Functionality:** exact-reference removal works offline without sources;
  name ambiguity and unavailable identities produce actionable safe failures.
- **Ease of use:** narrow help keeps complete example commands, clear selection
  and behaviour sections, next-line argument descriptions, and explicit answer
  deletion. Results identify the destination without unnecessary paths; errors
  retain useful source paths and explain exact-reference recovery.

Independent review approved the core, documentation and final CLI integration
with no blocking findings. Documentation received first-time-reader review and 359 local link checks.
The README was tightened after review, while detailed rules remain in the focused
reference. Foundations gained only the product distinction between ending a
relationship/its answers and deleting or reconciling content.

## Final review and platform coverage

The final review suggested clarifying help to state that name lookup needs all
local identities even for published-name requests, and that source independence
applies to all-exact batches. This wording-only adjustment and its regression
assertion passed the targeted minimum-supported-Rust checks, formatting,
all-target lint, and repeated 44-case parent terminal review. Both OpenSpec
changes pass strict validation, and all removal tasks are complete.
Execution in this session is on Apple Silicon macOS; Windows and Linux execution
remain unverified here. No commit, archive or PR creation was performed.

## Validation after integrating remote main

On 28 December 2026, this branch incorporated remote main at `0247b19`.
The combined implementation retains upstream dependency/platform fixes and uses
the shared structured help renderer, disabled automatic help commands, and
invocation-scoped terminal opening line. The earlier plain-help observations
above describe the pre-integration implementation, not the current styling policy.

- Serialized full stable and Rust 1.89.0 suites each passed **1,001 tests**,
  with one existing ignored child-driver test.
- Stable all-target Clippy with warnings denied, formatting checks, and the
  explicit stable binary build passed. A targeted stable test also passed after
  removing unnecessary closure borrows from its fixture.
- Both OpenSpec changes passed strict validation.
- The 44 bounded real-terminal cases passed again at 40/80 columns, styled and
  `NO_COLOR`, now checking shared help styling and the single opening line.
- Independent core, documentation and CLI merge reviews found no outstanding
  blockers after stale test fixtures were corrected.

The existing executable on PATH was backed up, staged beside its destination,
verified byte-for-byte, and atomically replaced. Smoke checks through the staged
and installed executable verified root/remove help, add with path-keyed answers,
and exact-reference removal after the source became unavailable. Removal deleted
the declaration and complete answer group while preserving source/project files.
The pre-integration stash and executable backup were retained. Feature edits
remain unstaged and uncommitted; no push, archive or PR creation was performed.

## Example-styling follow-up and publication checks

Diagnostic examples now share help's palette: bold cyan `Example:` labels and
bold authored command text. The shared helper accepts static authored examples,
not arbitrary diagnostic data; ordinary supporting details remain unstyled.
Plain output, colour controls, streams and invocation-opening policy are unchanged.

Final-source checks passed:

- Serialized full stable suite: **1,001 passed**, one existing ignored test.
- Rust 1.89.0 binary/parser/init/add terminal regression targets: **509 passed**,
  the same existing ignored test. The earlier full 1.89.0 result above predates
  this presentation-only follow-up.
- Formatting, all-target stable Clippy with warnings denied and stable build.
- Strict validation of both implemented changes and the separate
  `guide-dependency-removal` planning change.

The first follow-up run exposed assertions that still prohibited coloured
examples; these were updated to check the intended shared palette. It also
exposed a test-fixture race reading an existing but not-yet-written fake-process
PID file. The fixture now waits for non-empty PID content within its unchanged
one-second deadline, preserving malformed-content errors and cleanup checks.
No production timing limits or behavior were changed for that correction.

Guided removal remains a separate, unimplemented proposal. Its artifacts do not
change the current runtime's required selections or always-prompt-free removal.
