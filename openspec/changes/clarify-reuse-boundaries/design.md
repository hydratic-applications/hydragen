## Context

This exploration started with a package-first recommendation, then exposed its
limits: a layer can provide useful extension interfaces, and editing a complete
ESLint configuration in place is a valid intended benefit even where native
overrides exist. The user identified developer discipline, not distribution
mechanism, as the important distinction.

The user then proposed layer-defined questions with consumer-persisted answers as
application inputs, and narrowed this increment to a concise philosophy update
and a minimal example using the existing `HT001/layer-a`. The CLI already declares
verified local dependencies with `add`; it does not apply or render them.

## Goals / Non-Goals

**Goals:**

- State the shared-responsibility and supported-variation principle concisely.
- Record the question/answer relationship without choosing its representation.
- Illustrate one answer changing one aspect of existing `layer-a` content.

**Non-Goals:**

- Rank packages or native mechanisms above layers.
- Build a scenario catalogue, renderer, questionnaire, or templating engine.
- Choose answer storage, dependency scoping, question aggregation, validation,
  update reconciliation, or new commands.

## Decisions

### Preserve shared responsibilities without ranking distribution mechanisms

Refine the granular-reuse value, retaining the eight-value structure and DX's
ordinary-file editing commitment. Layers can supply both shared authentication
implementation and extension interfaces; choosing a layer does not require
rewriting its internals. Supported choices and interfaces should accommodate
expected differences. Extensive modifications are evidence to reconsider design
or fit, not a numeric limit or prohibition on intentional local changes.

Retain the ESLint example: seeing all settings and editing in place can justify
layer use even where native composition exists. Replace the ambiguous instruction
to keep packages where they work well with explicit decision factors: shared
responsibility, supported variation, and understanding/editing/maintenance
experience. Packages and native mechanisms remain valid alternatives and can
coexist with layers; no package-installation boundary is settled.

### Record the relationship, not the format

A layer defines questions for supported variation. A consumer persists answers
as application inputs; they configure what the source supplies and are distinct
from contributions beyond that configured content. Add concise linked glossary
definitions and an open question for structure, aggregation, and lifecycle.

Do not add fields to the maintained layer manifest schema or change dependency
references. No storage filename, engine, prompt route, validation grammar, or
aggregation policy is implied by this conceptual agreement.

### Demonstrate one question without changing existing layer content

Use the existing `layer-a/button.json`, whose button variant is `primary`.
Add only `answers-example.md` beside it: show a question, an answer of `secondary`,
and the resulting field, explicitly labelling all notation as illustrative.
Leave `button.json`, `layer.yaml`, and sibling layers unchanged.

Although the note is stored beside the source for convenience, it represents
answers owned by a future consumer, not answers owned by `layer-a`. It contains no
actual template or generated output and cannot be executed by the current CLI.
An executable demonstration would require a separately designed increment.

## Risks / Trade-offs

- **Illustrative JSON could look like a schema decision** → Label it explicitly
  and keep it inside a Markdown note rather than a machine-consumed file.
- **An external example is not portable with a repository clone** → Keep the
  conceptual agreement and button scenario in the foundations; the external note
  is a manual exploration aid, never a required implementation asset.
- **“Avoid extensive modification” could restrict legitimate editing** → State
  that it prompts design review rather than forbids contributions.

## Open Questions

Design answer structure and question aggregation when dependency application is
addressed. Defaults, validation, changed answers, update compatibility, and
contribution reconciliation remain open too. This increment does not require
those decisions to be made upfront.
