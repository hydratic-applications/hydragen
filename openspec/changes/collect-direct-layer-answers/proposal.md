## Why

The original increment turned the `layer-a` illustration's supported choices
into real answer collection when adding a layer, without introducing rendering
or transitive questions.

The original collection and inline-input work is complete. The approved bounded
follow-up makes questions required by default, rejects required empty-string
answers consistently, and lets authors explicitly mark questions optional so
developers can genuinely omit them. The follow-up and its question-first
presentation are implemented, independently reviewed and validated, including
full stable/MSRV suites and package verification. Earlier completed tasks remain
historical evidence of the prior contract.

## What Changes

- Define source questions as a map of identifiers to standard JSON Schema
  Draft 2020-12 answer schemas, with exactly two optional authoring aliases:
  `prompt` for `title` and `choices` for `enum`. Plain standard schemas work too.
  Normalize aliases only in memory at schema positions, never in answer data.
- Keep that per-answer schema map and add question-root boolean `optional`
  metadata, defaulting to false. Required questions reject empty-string answers
  through a maintained schema definition and shared standard validation across
  saved, file, inline, prompted, and final-plan values. Source schemas continue
  to own all other value constraints, without changing local reference bases.
- Let optional text controls skip on empty Enter and optional enum/boolean
  controls use a distinct typed Skip action. Persist no value or skip record for
  omission. Explicit provided optional values still validate; false, zero, null,
  empty containers, and whitespace are not implicitly converted to omission.
- Match init's existing cliclack theme, optional labels, native Skip/`Skipped`
  presentation, required-field correction, and cancellation/completion conventions,
  reusing small presentation helpers without importing init metadata constraints
  or redesigning init.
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
  Supplying the option selects a prompt-free route; missing required answers or
  invalid supplied values fail without writes. Missing optionals are allowed.
  Piped answers and positional answers remain unsupported.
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
Every required question needs a valid non-empty-string answer; missing optional
answers do not block unattended or explicit-answer execution. Invalid saved
optional answers still fail. A skipped optional may be offered again on explicit
re-add because skips are not remembered. Automatic default insertion, remembered
skips, answer replacement/reset, coercion, executable validators, and a
general-purpose form engine remain outside this increment.
Newly known question/answer fields no longer accept
arbitrary invalid shapes.
The previously committed philosophy work remains a separate OpenSpec change.
