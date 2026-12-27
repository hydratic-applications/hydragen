# Canonical, pretty layer manifests in their chosen format

## Why

Adding answers currently writes compact JSON-shaped text even inside a YAML
layer manifest. The developer chose YAML and expects readable native output.
They also want Hydragen to own the complete file's presentation, rather than
preserve hand-edited formatting or support old compact layouts.

## What Changes

- Use one canonical whole-file encoder for YAML/YML, TOML, JSON and JSONC.
  Format the complete configuration consistently, including existing answers,
  dependencies and metadata.
- Retain all decoded values, extra fields, question/schema data and array order.
  Hand-authored whitespace, quoting, comments and physical field order are not
  preservation guarantees.
- Check formatting during successful create/add operations. An add can perform
  a formatting-only update even when no dependency or answer is new.
- Keep byte-identical canonical repeats as true no-ops. Preserve schema
  validation, exact value/representation checks, atomic replacement, cancellation
  and accurate reporting of whether a file changed.

## Non-goals

No legacy-output mode, section-preserving edit engine, migration tooling,
standalone formatter command, schema/answer normalization or silent value change.
Do not format files during help/version, failed validation or cancellation, or
rewrite source dependencies, answer-input files or unrelated project files.
The future validate command's formatting/fix policy is not selected here.

## Impact

Supersedes the source-layout/comment-preservation and insertion-only update
contract for tool-written destination layer manifests. Requires canonical output
tests, formatting-only persistence/reporting tests and explicit updates to the
foundations and developer guidance. Existing pre-release compact output has no
special compatibility path.
