## Decision

When the CLI identifies a dependency, show its unchanged retained reference first.
Append the declared name in parentheses for local dependencies when available.
Published references retain their full version without parentheses.

```text
Added ../layer-a (layer-a) to layer-b.
No changes needed: ../layer-a (layer-a) is already a dependency of layer-b.
Saved answers for ../layer-a (layer-a) in layer-b.
```

This extends `show-removal-references` to add and related guided presentation.
The destination remains `layer-b`, because it is the layer being edited, not a
dependency declaration.

## Finite adoption

Use one CLI composition helper for add/remove result labels. Apply the same
identity to add's `Added`, `Already present` and `Answers saved` rows, single
success/no-op/answer-only results, guided intent, question-context rows and
known-question diagnostic identity. Keep source-question titles, question IDs,
optional annotations, controls and context styling unchanged.

Do not replace field-specific facts: a name-validation error concerns a name;
an `Answer key` field concerns storage association; an original argument/source
heading concerns failure attribution. Unknown supplied keys have no verified
dependency identity and must not receive a guessed name or reference.

This explicitly supersedes the earlier name-only guided introduction and
`layer-name · question_id` context presentation rules. It does not redefine
layer names, question IDs or answer keys.

## Data and safety

Add's verified retained declarations already provide the reference, name and
local/published source kind. Existing alias re-adds use the original stored
reference; repeated new aliases use the first retained reference. Never use
the latest argument spelling or canonical directory as the label.

Carry raw retained declaration facts where question attribution needs them.
Do not derive a display reference from an answer key, parse an already-formatted
label or store composite labels in configuration/model identity fields.
Saved-answer result labels use the verified in-memory association with requested
declarations; keep `saved_layers()` data/count semantics and insertion order.

Escape each raw reference/name once, then style the completed label. Presentation
must not add filesystem or network work, change validation or answer association,
alter skip/cancellation, or affect candidate preservation and replacement.
Keep current status colours, single-result emphasis, neutral group rows and
native wrapping/layout. Long literal labels may retain existing overflow.

## Limits

Published add remains unsupported. The shared formatter can represent existing
published declarations without suggesting that they can now be added.
Removal's optional local-name lookup and silent fallback remain unchanged.
