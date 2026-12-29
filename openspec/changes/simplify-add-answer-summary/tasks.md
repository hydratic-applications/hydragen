## 1. Simplify completion rendering

- [x] 1.1 Update `Presentation::add_completion` in `src/presentation.rs` so new-reference results retain the existing single/grouped dependency summary without an answer-saving block or sentence.
- [x] 1.2 Render all answer-only updates as `Saved answers for <names> to <destination>.`, using only layers receiving new answers in deduplicated request order; omit already-present lists and retain eligible green styling and bold layer names.
- [x] 1.3 Preserve typed no-op/formatting-only classification and the existing `src/main.rs` completion delivery path, streams, final-newline handling, invocation spacing, cancellation, and truthful reporting errors.

## 2. Cover outcome and persistence regressions

- [x] 2.1 Update and extend presentation tests for reference-plus-answer results, single/multiple receiving layers, subset-saving batches, repeats, scoped names, and payload exclusion in styled and plain output.
- [x] 2.2 Update captured tests in `tests/add.rs` for inline/file answers, single/batch/mixed additions, and answer-only updates; independently assert persisted references and answer values rather than checking success text alone.
- [x] 2.3 Add or retain regressions proving questionless/fully answered results, optional-only skips, canonical no-ops, and formatting-only writes keep their existing meaning and write behaviour; exercise completion delivery/failure tests in `src/main.rs`.
- [x] 2.4 Update bounded terminal tests in `tests/interactive_questions.rs` to cover the reported guided single-add outro and answer-only completion, with no trailing answer block or duplicate stdout result; retain cancellation and child-process cleanup checks.

## 3. Verify and record the change

- [x] 3.1 Run formatting, focused presentation/add/terminal tests, and the project's relevant Rust regression checks, using the required workload admission before builds or test suites; record exact commands, results, and unverified environments.
- [x] 3.2 Review actual styled and `NO_COLOR` terminal output at ordinary and narrow widths: check readability, visual balance, enjoyment, accurate wording, natural wrapping, no answer recap, and no block below the single-add outro.
- [x] 3.3 Add schema-valid `changes/versioning/simplify-add-answer-summary.json` with the development impact, affected output, unchanged contracts, and concrete evidence references; run the applicable assessment validation without inventing trusted baseline context.
- [x] 3.4 Align `AGENTS.md` completion guidance if needed, mark the linked design-question refinement implemented only after verification, and recheck foundations/glossary alignment without adding redundant product principles or a README output tutorial.
- [x] 3.5 Re-read revised documentation as a first-time developer, validate this OpenSpec change, and confirm the diff changes presentation rather than answer acceptance, persisted data, filesystem safety, or support policy.

## 4. Clarify the answer-save destination

- [x] 4.1 Replace “in” with “to” in answer-only completion, retain bold layer names, align current specifications/guidance, add a new compatibility assessment, and rerun affected captured and terminal checks before updating PR #30.
