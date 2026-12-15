## Why

The `layer-a` illustration establishes supported choices, but the CLI cannot yet
collect them when a consumer adds that layer. The next focused increment makes
that interaction real without introducing rendering or transitive questions.

## What Changes

- Define source questions as a map of identifiers to standard JSON Schema
  Draft 2020-12 answer schemas, with exactly two optional authoring aliases:
  `prompt` for `title` and `choices` for `enum`. Plain standard schemas work too.
  Normalize aliases only in memory at schema positions, never in answer data.
- Persist consumer answers as JSON values keyed by verified dependency name and
  question identifier in the consumer layer manifest. Validate known map shapes
  through the maintained schema and answer values through the same compiled
  question schemas across all input routes.
- Reuse the existing `jsonschema` 0.59 library for offline meta-validation and
  validation, allowing references within a question but no external retrieval.
- Use a small native cliclack adapter for missing answers after complete batch
  verification: enum selection, string input, boolean confirmation, numeric input,
  and strict JSON text input for complex or ambiguous schemas.
- Persist the dependency and answers together through one source-preserving,
  schema-checked atomic update; cancellation saves neither.
- Reuse valid recorded answers. Keep questionless additions compact and
  prompt-free. Do not collect transitive questions.
- **BREAKING:** `add` may now prompt for declared questions in eligible terminals;
  CI, redirected streams, and `--non-interactive` remain prompt-free and fail
  without writes when required answers are missing.
- Add one generic `--answers <VALUE>` option for a validated JSON answer map,
  supplied inline or through a file, not flags for individual dynamic questions.
  A leading `{` after JSON whitespace selects inline JSON; everything else is a
  native file path. Malformed inline JSON never falls back to reading a file.
  Supplying the option selects a prompt-free route; missing or invalid values
  fail without writes. Piped answers and positional answers remain unsupported.
- Keep edits insertion-only and reject values that the selected format cannot
  represent, such as TOML null, with a specific error before staging rather than
  silently converting data.
- Prepare the authorised `HT001/layer-a` and `layer-b` example for a real terminal
  run, while preserving the existing button content.

## Capabilities

### New Capabilities

- `layer-question-collection`: Direct schema-validated answer collection, answer reuse,
  cancellation, and separate cliclack/validated-argument routes without dependency
  application.

### Modified Capabilities

- `layer-manifest`: Schema-backed source questions and consumer answers in all
  supported layer manifest formats.
- `layer-dependency-addition`: Add verification, safe editing, no-op detection,
  and reporting include newly collected answers as well as dependency references.
- `cli-interaction`: Eligible add sessions use cliclack questions; non-interactive
  execution never collects missing answers.

## Impact

Maintained schema, layer manifest models/editing, dependency planning, CLI
interaction/diagnostics, tests, and user/contributor documentation. No dependency
content is fetched, copied, rendered, or templated; no contribution capture,
registry access, upgrade workflow, or cross-layer question aggregation is added.
Every declared question requires an answer; optional questions, automatic default
insertion, coercion, executable validators, and a general-purpose form engine are
outside this increment. Newly known question/answer fields no longer accept
arbitrary invalid shapes.
Existing uncommitted philosophy work remains a separate change.
