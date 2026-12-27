# Verification

Publication note — 2026-12-27: the user subsequently authorised committing,
pushing and opening a pull request. Statements below about uncommitted changes
record the state at each validation checkpoint, not ongoing publication status.

## Follow-up: make all question context secondary

The user liked the middle-dot separator but found the bold layer name competed
with the bold question. The whole context line now uses dim regular-weight text:
layer, separator and ID. The question retains its bold active/error heading, and
active selections remain cyan. Plain output retains the separate row and text.
The scoped style regression covers active, rejected, submitted and cancelled
states, checks that context is neither bold nor cyan, and keeps the no-duplicate
ID/no-dangling-separator assertion.

The first introduction validation run found one test incorrectly expecting bold
Name text in a basic terminal. The assertion now follows the existing no-styling
policy for that terminal. That run stopped at the failure; it is not a full-suite
pass. Final validation of the combined introduction and dim-context changes then
passed: **905 tests, 0 failures, 1 intentionally ignored**, formatting, strict
all-target Clippy, locked stable build, whitespace checks and strict OpenSpec
validation. The full run includes all 72 init-terminal and 10 question-terminal
tests. No fresh MSRV/package result is claimed for these presentation refinements.

The testing executable was atomically refreshed and hash-verified
(`699c5f63d651c8a7d6d196ed9fb36fd8e042a8ab8d37e3e7c321ba6855ebb61e`).
Styled and `NO_COLOR` smoke checks through that executable passed, covering the
operation sentence without branding, dim regular-weight context, required
correction, optional omission, native selection and persistence. The initial
smoke assertion was too broad: it treated the operation introduction's bold
names as question context. Restricting that check to context rows verified the
intended distinction without changing runtime code.

Reviewed emitted terminal transcripts and style assertions together: the
question is primary, attribution recedes, the middle dot remains readable, and
cyan identifies the active choice. The native controls and quiet introduction
retain the familiar layout without extra ceremony. Evidence is in the approved
temporary `hydragen-introduction-final` directory. External demos were untouched.
All changes remain uncommitted and unpushed.

## Follow-up: operation introductions instead of banners

The user asked to remove the logo/product/version section from every command and
use the former instruction-line position for a useful command introduction.
Removed runtime banner assets and width-dependent branded/text fallbacks.
Guided init now logs `Initialise a layer`; guided add logs verified, deduplicated
requested names and the destination, for example `Add layer-a to layer-b` or
`Add layer-a, layer-c to layer-b`. These sentences describe intent, not completion.
Questionless, fully answered and explicit-answer routes remain compact; explicit
help/version and existing success, no-op, cancellation and safety rules remain.

Updated the foundations, brand reference, agent guidance, design and interaction
specification to supersede the earlier branded-opening policy without changing
the product name, icon meaning or artwork. New regression coverage checks
single/batch/repeat request names, deduplication, ordering, absence of banners,
and init at normal/narrow/basic terminal widths. The final combined validation
and executable refresh passed as recorded in the section above.

## Follow-up: quiet guided openings

The user asked for help where needed rather than generic instructions up front.
Removed the shared opening-hint function and its calls from both guided init
and add. Session headers now lead directly to the first prompt; local optional
placeholders, native control hints, validation recovery and safety warnings are
unchanged. Foundations now state the general quiet-interaction principle under
DX, with matching agent guidance and the shared interaction decision. This
clarifies the existing goal of reducing attention costs without removing help
or weakening safety.

Init and add terminal regressions reject the old and recent generic opening
instructions while retaining their input, correction and completion checks.
Validation passed: formatting, 10 focused binary tests, all 10 question-terminal
tests, all 72 init-terminal tests, strict all-target Clippy, a locked stable build,
whitespace checks and strict OpenSpec validation. The testing executable was
atomically refreshed and hash-verified. Disposable styled and `NO_COLOR` terminal
smoke checks through that executable confirmed the quiet add opening while
retaining local optional help, required correction and successful persistence.
The existing init/add terminal suites also retain cancellation and completion
coverage. The first prompt is now the useful next action rather than an
instructional preamble, keeping the shared visual layout and native controls.
External demos were untouched; changes remain uncommitted and unpushed.

## Follow-up: replace bracketed context with a simple separator

The user selected `layer-name · question_id` after comparing terminal mockups.
The layer remains neutral bold; the separator and ID are dim. When the ID is
already the main heading, only the layer appears underneath, with no separator.
This keeps attribution compact and visually secondary without making static
context look selectable. Native question controls and stored answers are unchanged.
The existing scoped style regression now also covers separator omission, and
terminal expectations use the new context line. Formatting, 10 filtered binary
tests, all 10 question-terminal integration tests, strict all-target Clippy,
the locked stable build and whitespace checks passed. Disposable terminal smoke
checks through the refreshed testing executable passed in styled and `NO_COLOR`
modes, including required rejection, optional omission, selection and persistence.
The executable was atomically replaced and its hash matched the new build.
External demo files were untouched; changes remain uncommitted and unpushed.
No foundations or glossary change is needed for this presentation-only decision.

## Follow-up: distinguish layer context from active controls

Actual use showed that cyan layer tags competed with cyan active selections.
The user chose neutral bold layer tags; question IDs remain dim and active
controls retain cyan. The question-first layout, plain brackets and answer
behaviour are unchanged. This is a presentation refinement, not a change to the
product foundations or terminology.

Validation for this refinement passed formatting, strict all-target Clippy,
10 filtered binary tests (including the new active/error/submitted/cancelled
header regression), all 10 question-terminal integration tests, a locked stable
build and whitespace checks. Disposable actual-terminal smoke checks through the
refreshed testing executable passed with styling enabled and with `NO_COLOR`,
covering the context distinction, selection, required rejection, optional
omission and persistence. The neutral context no longer competes with the active
choice; native controls and familiar layout retain the existing ease of use and
visual restraint. No full stable/MSRV/package rerun is claimed for this small
follow-up; earlier results below describe the earlier implementation.

The testing executable at
`/Users/Leyton/Developer/Personal/hydragen-2/target/debug/hydragen`
was atomically replaced and verified against the new build. External demo
contents were untouched. These source changes remain uncommitted and unpushed.

## Scope

This change adds collection and persistence of answers for explicitly requested
direct local layers. It does not apply answers to content, render files, fetch
dependencies, aggregate transitive questions, or replace recorded answers.

## Focused validation

All Rust build and test commands used heavy-job admission, explicit installed
toolchains, and serial test execution. The passing results below were obtained
across successive bounded runs, not one uninterrupted full-suite run.

- Backend: 126 library tests, 40 dependency-editor tests, 10 maintained-schema
  tests, 8 question-planner tests, 7 question-editor tests, and 14 question-schema
  tests passed.
- Captured CLI: 306 binary tests passed with one intentionally ignored child-only
  driver; 28 captured add tests passed.
- Persistence: both new integration targets passed, covering independent exact
  insertion assertions and actual updates/no-op metadata across all five formats.
- Actual terminals: 13 existing interactive-add tests, 72 existing
  interactive-init tests, and all 6 new question acceptance tests passed.

The new terminal tests cover complete and failing answer files with all standard
streams confirmed to be terminals, native typed controls and correction,
cancellation after accepted answers across sources, physical input loss, compact
reruns, and narrow colour-disabled scrolling. Test deadlines and owned-child
cleanup are bounded; mutex acquisition is bounded too.

Independent reviews approved the backend, prompt-free CLI route, native runtime,
and terminal/DX evidence. These reviews assessed actual emitted frames and
transcripts, not reconstructed screen images.

## Authorised manual example

The `HT001` example was exercised outside the repository and is not a runtime or
test fixture.

- Added one `button_variant` question to `layer-a`, using `prompt` and `choices`.
- Preserved `layer-b`'s pre-existing author metadata and dependency reference.
- Refused an incomplete answer file before collection without changing files.
- Selected `secondary` through the native selector and saved an answer-only
  update in `layer-b`.
- Verified saved-answer and complete-file reruns were no-ops, retaining the
  destination's bytes, inode and modification time.
- Kept `layer-a/button.json` unchanged:
  SHA-256 `714e88be1e448d6494ac667efba24d6b43d39155a03ea25648b55b6e7b5d89b6`.

An empty answer file is complete after a valid saved answer exists; the
incomplete-file demonstration deliberately ran before collection.

## Findings reconciled during implementation

- Fixed a YAML indentation regression exposed by existing editor tests.
- Preserved structured authored-schema failures through loading, including both
  alias-conflict locations, and bounded canonical copying before compilation.
- Corrected test expectations rather than introducing nonstandard restrictions
  on empty or duplicate enums. Empty enums are refused when preparing a missing
  answer because no member can be selected.
- Used an actual backtracking-limit fixture to verify fatal evaluation errors
  through direct, `not`, and `anyOf` schemas.
- Fixed an overly broad compact-JSON preservation assertion and a test-only PTY
  mutex lifetime deadlock.

## Final integration checks

The final admitted validation completed successfully after boxing oversized
new error payloads, without changing validation behaviour or suppressing lints.

| Check | Result |
| --- | --- |
| `cargo +stable fmt --all -- --check` | Passed |
| `git diff --check` | Passed |
| `cargo +stable clippy --locked --all-targets -- -D warnings` | Passed |
| `cargo +stable test --locked -- --test-threads=1` | 880 passed, 0 failed, 1 intentionally ignored |
| `cargo +1.89.0 test --locked -- --test-threads=1` | 880 passed, 0 failed, 1 intentionally ignored |
| `cargo +stable package --locked --allow-dirty` | Packaged and verified successfully |
| Strict OpenSpec validation | Feature and separate philosophy changes passed |

Both complete Rust runs covered 31 test-result groups, including actual-terminal
integration and documentation tests. Package verification compiled the packaged
source successfully. Cargo warned about missing optional package metadata and
already-locked yanked versions of `pin-project-lite` and the `serde` family;
no dependency versions or package metadata were changed as part of this feature.
Packaging is local verification, not publication.

Independent final documentation/integration review approved the result subject
to these final checks. That condition is now satisfied. The README, focused
reference, glossary, and question-list links were checked; no missing local
targets were found.

The pre-feature full serial baseline passed. Two author-discovery timing tests
failed during an earlier concurrent baseline but passed serially without code
changes; they were not treated as feature regressions.

## Same-PR inline input follow-up

The existing `--answers <VALUE>` flag now accepts an inline object when its
losslessly UTF-8 value begins with `{` after JSON whitespace. All other values
remain unchanged native file paths. Arrays may be individual answers, not the
top-level inline map. Malformed inline JSON never falls back to a file or prompt.
Inline diagnostics retain a distinct typed origin and useful `--answers`
locations.

Bounded independent plan and implementation reviews approved this extension,
subject to final validation. Focused validation passed: 126 library tests,
307 binary tests with one intentionally ignored driver, 33 captured add tests,
10 question-planning tests, and 6 expanded terminal tests. Owned formatting,
strict all-target Clippy, and whitespace checks passed.

The expanded terminal matrix covers complete and failing inline input alongside
the original file cases. Captured tests establish brace-path escapes, original
whitespace/path bases, same-spelled-file fallback prevention, nested array/falsy
values, saved reuse/conflicts, and parser/verification ordering. On this macOS
filesystem, the non-UTF-8 filename could not be created: the test verifies native
path routing and safe read refusal here; successful reading is exercised only on
filesystems that support that filename.

Final validation for the extension passed under one admitted serial job:

- Formatting, whitespace checks and strict all-target Clippy passed.
- Full stable tests: **888 passed, 0 failed, 1 intentionally ignored**.
- Full Rust 1.89.0 tests: **888 passed, 0 failed, 1 intentionally ignored**.
- Local `cargo package --locked --allow-dirty` packaged and verified successfully.
  The same optional-metadata and already-locked yanked-dependency warnings noted
  above remain; no dependency versions were changed.
- Strict OpenSpec validation passed for the amended feature change.

The independent implementation review's validation condition is satisfied.
An actual inline `--answers` rerun against the saved `HT001` example also
returned a compact no-op, preserving destination bytes, inode and modification
time. No external demo content was changed for this follow-up.

The original **42 tasks** are complete, including the inline-input follow-up.
Neither change has been archived, and no release has been published. The separate
philosophy change is preserved and has not been folded into this change's runtime
assets. Commit and push delivery do not imply PR merge or publication.

## Required/optional answers and prompt presentation follow-up

Task group 8 adds required-answer empty-string rejection, explicit root
`optional: true` metadata, genuine optional omission and init-consistent native
controls. The user also selected a question-first prompt with quiet bracketed
layer/question context underneath instead of the former slash/em-dash label.
Their verification is recorded separately below rather than attributed to the
earlier full-suite results.

The backend passed bounded independent review and admitted focused validation:
127 library tests, 40 dependency-editor tests, 10 maintained-schema tests,
10 question-planning tests, 7 question-editor tests, 8 new optionality tests,
one persistence and one persistence-editor test, and 14 question-schema tests.
All **218 passed**. Owned-file formatting and selected-target strict Clippy passed.

The backend prepares its maintained presence validator before prompting, keeps
source schemas independently compiled, and exposes typed retryable
`RequiredEmpty` errors and optional accessors. Omitted optionals produce no value
or otherwise unneeded group; invalid supplied/saved optionals still fail.

CLI omission/Skip controls and the chosen headers are implemented. The admitted
CLI validation passed formatting, strict all-target Clippy and whitespace checks,
followed by 127 library tests, 311 binary tests with one intentionally ignored
driver, 35 captured add tests, 13 existing interactive-add tests, 72 existing
interactive-init tests and 10 question-terminal tests: **568 passed, 1 ignored**.
The compile-time inference error found before this passing run was corrected.

Actual styled/plain evidence includes required rejection before JSON parsing,
optional raw/numeric/JSON omission, explicit optional JSON empty-string values,
typed Skip versus action-word values and booleans, no-op repeats, mixed-progress
cancellation, physical input loss and narrow question/context rows. New init
parity cases exercise the same optional labels, skipped rendering, correction,
cancellation and completion conventions. These are emitted terminal transcripts
and fresh frames, not reconstructed screen-image proof of wrapping.

The README, focused reference, foundations capability text, glossary and design
question 14 have been updated after runtime validation and reviewed for first-time
readability. Independent final terminal/DX/documentation review approved the
result, explicitly assessing functionality, ease of use, beauty and enjoyment
against the chosen hierarchy and shared init conventions.
Final admitted validation completed successfully:

- Formatting and whitespace checks passed.
- Strict all-target Clippy passed with `-D warnings`.
- Full stable suite: **907 passed, 0 failed, 1 intentionally ignored**.
- Full Rust 1.89.0 suite: **907 passed, 0 failed, 1 intentionally ignored**.
- Both toolchains covered 32 test-result groups, including the new optionality
  target and actual-terminal integration.
- Local package creation and verification passed. Cargo's existing optional
  metadata and locked yanked-dependency warnings remain unchanged.
- Strict OpenSpec validation passed for the amended feature.

The final independent review assessed functionality, ease of use, beauty and
enjoyment using actual init/add frames, including `NO_COLOR`, and approved the
result. Its final-validation condition is satisfied. All **49 tasks** are complete.
The installed external testing binary and demo have not changed for this
follow-up. These follow-up changes remain uncommitted and unpushed; the earlier
implementation was delivered separately in commit `bee3758`.
