## Why

Exploration initially conflated useful extension interfaces with a preference for
packages over layers. The agreed refinement is about disciplined customisation:
layers can expose interfaces and supported choices too, while keeping ordinary
in-place editing. A small questions-and-answers illustration is enough for this
increment; dependency application is not implemented.

## What Changes

- Concisely refine the existing granular-reuse value: preserve coherent shared
  responsibilities, support expected variation, and treat extensive modification
  as a design warning rather than ban intentional changes.
- Remove the earlier draft's package-first recommendation and retain the ESLint
  in-place editing scenario.
- Define layer questions and consumer-persisted answers at a conceptual level.
- Add a static, single-question illustration beside `HT001/layer-a/button.json`,
  preserving existing files and leaving all runtime/schema behaviour unchanged.
- Defer answer structure, question aggregation, template syntax, and application
  commands to dependency-application design.

## Capabilities

### New Capabilities

- `layer-customisation-principles`: Documentation requirements for supported
  variation and the conceptual question/answer relationship, without choosing an
  implementation.

### Modified Capabilities

None. Existing CLI and layer manifest contracts are unchanged.

## Impact

Documentation only: `FOUNDATIONS.md`, `GLOSSARY.md`,
`openspec/design-questions.md`, and this change's artifacts. The user-authorised
manual illustration lives at
`/Users/Leyton/Developer/Personal/hydragen-tests/HT001/layer-a/answers-example.md`;
it is not a build or test input. No commands, schemas, runtime dependencies,
rendering, or contribution-capture behaviour are added. The earlier draft's
separate selection guide and README/AGENTS edits are withdrawn.
