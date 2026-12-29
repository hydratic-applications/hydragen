## Why

Inline lists currently read like raw comma-separated data rather than natural
English: `Saved answers for tooling, rules to app.` lacks a conjunction.
Consistent conjunctions and Oxford commas will make CLI messages easier to read
and support Hydragen's developer-experience value in both styled and plain output.

## What Changes

- Use `a and b` for two items and `a, b, and c` for three or more items in
  application-owned inline lists that enumerate items together.
- Apply this rule across operation introductions, answer-only completion,
  duplicate-layer-manifest warnings, diagnostic inventories, and author/contact
  source summaries, rather than fixing only the reported sentence.
- Preserve `or` for alternatives, including suggestions and accepted input choices;
  use `a or b` and `a, b, or c` where Hydragen composes those lists.
- Share list-separator logic while retaining each item's escaping, quoting,
  emphasis, source order, and existing deduplication.
- Keep vertical lists, syntax notation, opaque third-party messages, persisted
  data, and machine-oriented output unchanged.
- Make layout selection a standing rule too: use inline lists for short,
  sentence-like summaries, but retain or choose newline/vertical lists when
  readers need to scan individual items, compare outcomes, or read long entries.
  Do not flatten counted result groups or treat natural terminal wrapping as a
  substitute for a deliberate vertical layout.
- Supersede the earlier comma-only author-source-summary and answer-summary
  presentation choices; retain their other interaction and reporting rules.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli-interaction`: Define shared inline-list grammar and update author/contact
  source summaries to follow it; establish when inline versus vertical lists
  are appropriate for current and future commands.
- `layer-dependency-addition`: Specify conjunctions and Oxford commas for inline
  requested-layer names and answer-only completion.

## Impact

Implementation will affect presentation and diagnostic composition in
`src/presentation.rs`, `src/diagnostics.rs`, `src/usage_errors/facts.rs`, and
author/contact source summaries in `src/author_discovery/mod.rs`, plus other
application-owned inline inventories found during the focused audit.
Existing natural-language source-hint joining provides a small implementation
precedent. No new dependency, flag, schema, filesystem operation, or network
access is needed.

Implementation will align `AGENTS.md` and the diagnostic reference where they
describe these lists, and update affected tests. Historical OpenSpec artifacts
remain unchanged. A compatibility assessment will be added outside OpenSpec
during implementation; this planning-only increment does not change runtime
behaviour or support policy.
