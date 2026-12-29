## Why

Removal reports `../layer-a (layer-a)`, but add still reports only `layer-a`.
The same dependency should have a recognizable identity across outcomes and
guided work, without hiding which reference is retained in `dependencies`.

## What Changes

- Share reference-first dependency label composition between add and remove.
- Apply it to single/batch add, already-present/no-op, saved-answer results and
  guided introductions.
- Use the same label for question context and known-question diagnostic identity.
- Preserve retained path spelling through alias re-adds and new-source deduplication.
- Keep destination names, answer keys, raw failure evidence and name-validation
  errors distinct rather than replacing every use of a layer name.

## Capabilities

### Modified Capabilities

- `cli-interaction`: Consistent dependency identities throughout add presentation.
- `layer-dependency-removal`: Shared composition without changing removal output.

## Impact

Presentation and attribution facts change; matching, validation, answers,
filesystem access and persistence do not. Add already has verified declaration
facts, so no new lookup is needed. No new flags or file format are introduced.
