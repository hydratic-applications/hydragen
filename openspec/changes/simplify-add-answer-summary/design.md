## Context

`Presentation::add_completion` in `src/presentation.rs` currently appends a counted
`Answers saved` group to reference-plus-answer updates and multi-source answer-only
updates. The group contains layer names, not answers; its count is the number of
layers receiving new values. `src/main.rs` passes this complete message to native
cliclack completion for guided execution, so the extra block can appear beneath
the closed session rather than feel like part of a concise result.

The group was introduced to distinguish saving answers from a no-op, as specified
in `collect-direct-layer-answers`. That distinction matters on re-add: an existing
dependency can gain answers without gaining another reference. It does not require
a separate list after every successful addition.

The current implementation already supplies typed reference/answer change
classification and separate actual write state. Canonical formatting can change
bytes even when neither references nor answers change. This design preserves
those distinctions and the shared completion delivery path.

## Goals / Non-Goals

**Goals:**

- Make the reported single-layer example end with `Added layer-a to layer-b.`
  within its guided outro, without the trailing answer block.
- Keep answer-only updates visibly successful without repeating prompt values.
- Share concise result wording across guided, inline/file `--answers`, and other
  unguided execution.
- Retain truthful no-op, formatting, stream, style, and reporting-failure behaviour.

**Non-Goals:**

- Changing questions, validation, storage, dependency verification, canonical
  formatting, atomic replacement, or argument handling.
- Redesigning multi-dependency `Added` / `Already present` groups, native prompt
  controls, cancellation, or init.
- Showing answer payloads, adding verbosity flags, introducing an audit report,
  or repairing unrelated cliclack layout.

## Decisions

### Report the operation's result, not a second answer inventory

When one or more references were added, use the existing dependency result
unchanged, regardless of whether new answers were saved. One effective request
gets `Added layer-a to layer-b.`; batches retain their destination headline and
nonempty counted `Added` / `Already present` groups. Do not append answer counts,
names, or values. Saving references and answers remains one successful update;
completion is emitted only after that update succeeds.

This also covers a mixed batch where the new answers belong to an already-present
dependency rather than the newly added one. The result describes the completed
add operation, not an exhaustive list of every changed field.

Alternatives considered:

- Showing actual answer values would duplicate prompts, add noise, and expose
  more data in terminal logs.
- Renaming the group to `Layers with saved answers` fixes the count's ambiguity
  but retains the redundant block.
- Removing it only in guided execution adds route-specific layouts and retains
  the confusing block for `--answers`; use one presentation rule instead.
- Appending “and saved answers” to every added result preserves an explicit
  receipt but adds routine wording without changing the success guarantee.

### Make answer-only success one sentence for any batch size

With no new references and at least one new answer, use
`Saved answers for <names> to <destination>.` For example:

```text
Saved answers for layer-a to layer-b.
Saved answers for tooling, rules to app.
```

Build `<names>` from `AnswerAdditions::saved_layers()`: only layers that actually
received new answers, deduplicated and in verified request order. One receiving
layer uses the single-name sentence even if several layers were requested.
Do not add an `Already present` list; it describes unchanged relationships,
not this operation's effective update. Preserve green success and bold name
emphasis when styling is eligible; plain output retains the same words. Use “to”
to identify the layer whose layer manifest stores the answers: “in app” can read
as a general phrase rather than a named destination. Bold all layer names, not
the word “answers”.

The alternative of suppressing all answer-related feedback would incorrectly
make answer-only writes look like a no-op. Retaining the multi-source groups
would keep the original duplication precisely where a short sentence suffices.
Long name lists rely on native terminal wrapping, without truncation or a new
custom renderer.

### Keep change classification and output delivery separate

Use the existing typed change summary and write state, not rendered text:

- No semantic changes and updated bytes: existing formatting-only result.
- New references, with or without new answers: existing added/mixed result.
- New answers only: the concise saved-answers sentence.
- Neither semantic changes nor updated bytes: existing informational no-op.

Do not implement this by dropping all new-answer branches and delegating every
case to `add_success`: a reference-only plan treats answer-only updates as
already present and could falsely report no changes.

Keep `deliver_add_completion_with` and native cliclack outro ownership. Guided
completion remains once on stderr with no stdout duplicate; unguided completion
remains on stdout with its final newline and flushing. No completion may precede
successful replacement, and a returned reporting failure must retain actual write
state. Optional omissions are not new answers.

### Reconcile the relevant planning decisions without expanding scope

This delta replaces only answer-related completion wording in the
`layer-dependency-addition` requirement, incorporating the current canonical
formatting and answer-collection refinements. Do not modify archived decisions
or unrelated pending proposals to make this change appear already implemented.
Record this proposed refinement under design question 10 (CLI experience).
Question 14's storage, traversal, defaults, and secret-handling topics remain
unchanged.

The foundations already require quiet, useful interaction; this is an application
of that value, not a new product belief or term. No foundations or glossary change
is needed for this focused proposal. Recheck that conclusion during implementation.
Update agent-facing guidance when implementing if it still describes the old
completion contract. The README needs no new output tutorial.

## Compatibility Impact

- **Affected surface:** Human-readable successful `hydragen add` output for
  reference-plus-answer updates and answer-only updates.
- **Before / after:** Added results lose the trailing `Answers saved` block;
  multi-source answer-only results become one saved-answers sentence.
  Single-source answer-only results also use “to” instead of “in” to make the
  destination clearer. Exact-text consumers of the old output will see different
  text.
- **Unchanged contracts:** Layer manifest bytes for the same inputs, input routes,
  accepted values, schema, dependency order, validation, file-change guarantees,
  streams, exit status, output-failure semantics, and no-op/formatting meaning.
- **Classification:** `development` for the current `0.1.0` package. This is an
  intentional development presentation change, not a migration or support-policy
  change. No version bump is required. The initial implementation records its
  schema-valid assessment at `changes/versioning/simplify-add-answer-summary.json`.
  The approved “in” → “to” wording follow-up has its own assessment at
  `changes/versioning/clarify-answer-save-destination.json`.
- **Evidence plan:** Update the answer completion tests in `src/presentation.rs`,
  captured inline/file and batch tests in `tests/add.rs`, and actual terminal
  regressions in `tests/interactive_questions.rs`. Retain the completion
  delivery/failure tests in `src/main.rs` and byte-level persistence checks.
  Implementation evidence is recorded in [verification.md](verification.md). Future stable
  application must reassess any documented automation contract rather than assume
  exact output is always cosmetic.

## Risks / Trade-offs

- [Added results no longer explicitly enumerate answer persistence] → Successful
  completion still follows the combined write; retain persistence assertions
  independently of output expectations and explicit answer-only confirmation.
- [Answer-only updates accidentally become informational no-ops] → Keep typed
  classification and test subset-saving batches, skips, and canonical repeats.
- [One-line batch results wrap in narrow terminals] → Rely on native wrapping and
  review narrow/plain output; do not hide or truncate receiving-layer names.
- [Specs lag implemented refinements across unarchived changes] → Use the complete
  replacement requirement in this delta as the next completion contract, preserving
  canonical formatting and collection semantics rather than restoring older rules.

## Migration Plan

Implement the renderer change and its regressions together, then update the
compatibility assessment and relevant guidance. No data conversion, dependency
upgrade, CLI flag, or user migration is required. If the presentation needs to be
reverted, revert only this renderer/test/guidance increment; saved answers and
references remain valid.

## Open Questions

None blocking this increment. Broader answer management, transitive collection,
and rendering remain outside this proposal.
