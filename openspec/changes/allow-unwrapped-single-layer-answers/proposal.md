## Why

When adding one layer, requiring its name again inside `--answers` duplicates
information already established by the source argument. Accepting a direct
question/value object makes the common single-layer case easier without making
multi-layer answers ambiguous.

## What Changes

- For one verified, deduplicated, explicitly requested layer, accept both
  `{"ui":{"variant":"primary"}}` and `{"variant":"primary"}` through the existing
  `--answers` inline-JSON or file route.
- For more than one effective requested layer, continue requiring a map keyed
  by layer name. Existing unrequested and transitive dependencies do not change
  which input forms are available.
- Give existing layer-name grouping precedence when the sole requested layer's
  name appears at the root. Never retry a failed wrapped input as an unwrapped
  object; document how to use the explicit wrapper for colliding question names.
- Preserve strict JSON decoding, shared schema validation, required/optional
  rules, source attribution, saved-answer conflicts, prompt-free execution,
  complete-batch verification, and no-write-on-failure guarantees.
- Keep persisted answers grouped by layer name. Update help and usage docs when
  this behaviour is implemented, showing the simpler single-layer form alongside
  explicit grouping for batches.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `layer-question-collection`: Extend explicit-answer input interpretation with
  single-layer shorthand and deterministic wrapped-input precedence.
- `cli-interaction`: Explain both single-layer forms and the multi-layer
  grouping requirement without changing the `--answers` route or input flags.

## Impact

- Follow-up only: this change is proposed alongside, but is not implemented by,
  `improve-help-presentation`. That implementation must keep describing the
  currently supported wrapped form until this follow-up lands.
- Likely code: `src/questions.rs`, the add collection boundary in `src/main.rs`,
  shared answer diagnostics, and existing inline/file/persistence tests.
  Existing maintained `answers` and `answerGroup` schema definitions remain the
  content authority; no new value grammar or persisted schema shape is needed.
- Documentation: add help, `docs/layer-questions.md`, focused README examples,
  and the explicit-answer contributor rules in `AGENTS.md`.
- The base `layer-question-collection` capability and explicit-answer help
  requirement are introduced by the implemented but unarchived
  `collect-direct-layer-answers` change. Its specifications must be synchronized
  before this follow-up is synchronized or archived. Preserve that change and
  the active help change rather than editing their historical intent.
- No new flags, defaults, prompts, dependency application, network access,
  question-schema changes, or answer-file writes. Previously accepted wrapped
  inputs keep their meaning; stored answers require no migration.
