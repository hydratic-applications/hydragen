## Why

A diagnostic that separates “Could not remove…” from its known reason makes the
developer read past the headline to understand the failure. Long recovery prose
also runs beyond narrow terminals, and unexplained selection terminology obscures
the next action. Clear wording and shared wrapping address both problems without
changing what commands accept or write.

## What Changes

- Put one failed action and its concise known reason in one severity headline;
  retain neutral supporting facts and independently attributed batch failures.
- Audit current caller-authored tips for concrete, plain-language actions.
  Unknown removal points to `dependencies` in the actual selected layer manifest,
  not a generic selection-rule paragraph.
- Wrap explicitly authored compact diagnostic prose to the shared width cap and
  fallback, with display-cell measurement and hanging continuation indentation.
- Distinguish wrappable prose from literal/opaque text before rendering. Preserve
  existing opaque string values by default, literal spelling and escaping, manual
  paragraph/action breaks, and canonical unwrapped `.body()`/plain `Display`.
- Record finite production-family adoption and regression coverage; do not replace
  native help/control rendering or rewrite opaque library details.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli-interaction`: Clear single-failure headlines and recovery, plus shared
  width-aware prose rendering with explicit prose/literal boundaries.
- `layer-dependency-removal`: Replace the unknown-selection accepted-forms
  diagnostic requirement with a direct reason and actionable selected-file tip.
  Matching, all-or-nothing safety and source-access rules remain unchanged.

## Impact

The implementation will affect `src/diagnostic_body.rs`, compact diagnostic
presentation and width helpers, and explicit authored-message adapters in
`src/diagnostics/` and parser diagnostics. Tests will cover shared layout and
representative production delivery. Current authoring guidance is clarified in
`FOUNDATIONS.md`, `AGENTS.md`, `docs/cli-diagnostics.md` and the design-question
record; the README needs no new tutorial.

This is a presentation-only successor to the implemented but unarchived
`unify-diagnostic-context-presentation`, `focus-operation-diagnostics` and
`improve-help-presentation` increments. Their effective decisions remain the
baseline except where this change explicitly refines headline/recovery/wrapping.
Historical artifacts and verification remain untouched. No new dependency is
required by the plan; assess existing display-width primitives first. Runtime
implementation and verification are pending.
