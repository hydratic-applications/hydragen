# Canonical layer manifest formatting tasks

## 1. Direction and design

- [x] 1.1 Reconcile the user's whole-file canonical direction; supersede the earlier source-preserving draft and record values versus presentation boundaries.
- [x] 1.2 Review the goal and implementation/delegation plan independently; confirm shared APIs and serializer-supported native TOML pretty output before execution.
- [x] 1.3 Define canonical formatting, deterministic/native ordering, formatting-only outcome and safe-write rules in focused specifications.

## 2. Canonical backend

- [x] 2.1 Implement a shared validated complete-document encoder for YAML/YML, JSON/JSONC and standard native TOML pretty output, with exact established-decoder roundtrip and deterministic root/author/nested ordering.
- [x] 2.2 Route init and complete dependency/answer candidates through that encoder, including semantic repeats; remove obsolete insertion editors and source-layout compatibility branches.
- [x] 2.3 Replace obsolete layout expectations with independent exact canonical-output/value/idempotence tests; retain type, schema, representability, extra-data and frozen-answer safeguards.

## 3. Operation integration

- [x] 3.1 Prepare canonical candidates after successful add verification/collection, compare bytes, retain atomic permissions/cleanup, and bypass replacement only for identical candidates.
- [x] 3.2 Classify/report formatting-only updates separately from semantic additions and unchanged canonical repeats, with accurate post-write failure state and shared status/stream rules.
- [x] 3.3 Cover formatting-only replacement, canonical-repeat no-write, all input routes, source/input immutability, cancelled/failed operations, native intro/context and permission/reporting behaviour.

## 4. Documentation, review and validation

- [x] 4.1 Reconcile foundations, developer guidance, question/design references and concise README; explain whole-file ownership and comment loss without suggesting value loss or compatibility modes.
- [x] 4.2 Obtain independent backend/CLI/contract review and reconcile actionable issues before final validation.
- [x] 4.3 Run admitted formatting, strict lint, stable/MSRV/package, strict OpenSpec and bounded terminal checks; record actual results and limitations.
- [x] 4.4 Review first-time-reader clarity and native output experience, atomically refresh only the requested testing executable and verify disposable fixtures; leave demos untouched and do not commit/push without separate authorisation.
