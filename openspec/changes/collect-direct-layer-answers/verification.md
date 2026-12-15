# Verification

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

All **42 tasks** are complete, including the inline-input follow-up. Neither
change has been archived, and no release has been published. The separate
philosophy change is preserved and has not been folded into this change's
runtime assets. Commit and push delivery do not imply PR merge or publication.
