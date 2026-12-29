## Why

After `hydragen add` collects answers, its completion appends `Answers saved (1)`
and a layer name, even though the prompts already showed the answers. The count
means layers, not answers, and the separate block below the guided outro makes a
routine success confusing rather than useful.

## What Changes

- Remove the separate counted `Answers saved` block from add completion.
- When any dependency is newly added, keep the existing single or grouped
  dependency result without an additional answer summary. Successful completion
  still follows saving references and answers together.
- When only answers are newly saved, use one concise sentence:
  `Saved answers for <dependency names> to <destination>.` List only layers that
  received new answers, once each in request order, separated by commas.
- Apply the same result wording to guided and prompt-free execution. Keep guided
  completion on stderr and unguided completion on stdout.
- Preserve no-op and formatting-only results, styling controls, error/write-state
  reporting, answer validation, and persistence. Do not print answer payloads or
  add an output-control flag.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `layer-dependency-addition`: Simplify successful answer-related feedback while
  distinguishing actual updates from canonical no-ops and formatting-only writes.

## Impact

- Presentation in `src/presentation.rs`; review the existing shared delivery path
  in `src/main.rs` without changing stream selection or failure handling.
- Presentation tests, captured CLI tests in `tests/add.rs`, and bounded terminal
  tests in `tests/interactive_questions.rs`.
- Replace the answer-summary portions of earlier completion decisions in
  `collect-direct-layer-answers` and `pretty-layer-manifest-updates`; preserve
  their collection, canonical formatting, and safe-write requirements.
- Implementation will need a new compatibility assessment under
  `changes/versioning/`. Current development output changes intentionally; no
  layer manifest format, schema, argument, exit-status, or dependency changes
  are proposed.
