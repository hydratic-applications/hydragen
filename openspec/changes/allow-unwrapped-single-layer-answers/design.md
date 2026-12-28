## Context

The existing `--answers` route accepts a strict-JSON object grouped by verified
layer name, from inline text or a read-only file. `src/questions.rs` currently
validates that grouped shape while decoding and constructs `SuppliedAnswers`.
Its locations assume `/layer/question` pointers. The question plan already knows
the verified, deduplicated direct requests and reuses frozen source validators.

The user noticed that `hydragen add ../ui` already identifies the sole answer
recipient, yet `{"ui":{"variant":"primary"}}` repeats its name. They requested
`{"variant":"primary"}` as an optional shorthand, keeping the grouped form valid
and requiring grouping for multiple requested layers.

This is a separate follow-up to `improve-help-presentation`, not permission to
change answer parsing during that help implementation. Question collection is
already implemented by the unarchived `collect-direct-layer-answers` change.
The modified requirements below use its `layer-question-collection` and
explicit-answer help requirements as their baseline. Synchronize that base
before synchronizing or archiving this follow-up; do not modify archived copies
or load implementation assets from OpenSpec.

The relevant shared design question is question 14's explicit-answer format.
Resolve only this input convenience, not transitive collection, application,
answer replacement, defaults, or secret handling.

## Goals / Non-Goals

**Goals:**

- Remove a redundant layer-name key when exactly one layer is requested.
- Accept both grouped and direct question/value objects through inline and file
  input, preserving every previously accepted grouped input's meaning.
- Keep multi-layer attribution explicit and deterministic.
- Reuse strict decoding, maintained schemas, source validators, conflict checks,
  completeness, staging, and persistence without a weaker shortcut.
- Report pointers to the object the user actually supplied.

**Non-Goals:**

- No new flags, syntax prefixes, schema aliases, prompt fallback, answer
  replacement, or automatic default values.
- No changes to persisted answers, layer names, source discovery, source
  validation, dependency application, or answer-file path selection.
- No flattening saved layer manifests or interpreting nested answer objects as
  another routing envelope.

## Decisions

### Count effective explicit requests after verification

Select the answer layout only after the complete source batch is verified.
Use the number of deduplicated explicit direct requests in the verified add plan,
not raw argument count, newly appended dependencies, missing questions, or the
number of answer groups in the payload.

Repeated paths to the same accepted layer can therefore use the single-layer
form. Existing unrequested dependencies and transitive dependencies do not count.
Two distinct requested layers require grouping even if one is already present,
has no questions, or receives no new answers.

This preserves the existing source identity and deduplication policy instead of
introducing a second way to decide which layer a request refers to.

### Preserve grouped-input precedence without validation retries

Once strict JSON has been decoded:

1. With multiple effective requested layers, interpret only the existing
   layer-name-to-question-map form.
2. With one effective requested layer, if the root contains that layer's exact
   verified name, interpret the entire root as the existing grouped form.
3. Otherwise, interpret the root as that layer's direct question/value object.

Both input formats still require an object. This is an input-layout decision,
not content validation: use the maintained `answers` definition for grouped data
and `answerGroup` for direct data, then normalize direct data to the same grouped
in-memory representation. Do not guess from value types, partial key matches,
directory basenames, or whether validation happens to succeed.

Once a layout is selected, a failure remains a failure. Do not retry malformed
grouped input as direct input, silently combine grouped and direct keys, drop
unknown keys, or distribute an ungrouped object across multiple layers.

For a sole layer named `ui`, `{"ui":{"variant":"primary"}}` stays grouped and
`{"variant":"primary"}` is direct. `{"ui":false}` still fails the grouped-map
shape check instead of being reinterpreted as a boolean answer.

**Name collisions:** A question can legitimately be named `ui`. Supplying that
question for a layer also named `ui` uses the explicit grouped form:
`{"ui":{"ui":{"enabled":true}}}`. The outer `ui` selects the layer; the inner
`ui` is the question ID. This escape works for every answer value type and
preserves old meaning without another flag. Document it briefly in the focused
reference rather than imply every possible direct object is unambiguous.

An object key named `answers` is not a new special wrapper. In direct input it
is a question ID only if the source actually declares that question. Values
inside answers remain literal data and are never recursively unwrapped.

**Alternatives:** Trying both interpretations until one validates can silently
change meaning as source schemas evolve. Accepting only a sole object-valued
matching key as grouped would change malformed-group handling and complicate
mixed-input cases. Reserving the exact requested layer key for grouping is a
small, deterministic compatibility rule with an existing explicit escape.

### Separate strict decoding from plan-dependent binding

Keep inline/file route selection unchanged: only an original lossless-UTF-8
argument beginning with `{` after JSON whitespace is inline; everything else
is an unchanged native file path relative to invocation cwd. Decode once with
the maintained strict duplicate-key guard.

The explicit-input boundary needs decoded JSON plus its inline/file origin
before it can bind a payload to a verified request. Refactor that boundary
without forcing existing grouped programmatic constructors or collected answers
to infer layout. Keep the verified plan available to one shared interpretation
function for both file and inline values.

After binding, every supplied value goes through the existing schema-backed map
checks and frozen per-question validators, including required empty-string,
optional-presence, resource-limit, conflict, and completeness policy. Stored
answers and final candidates retain the existing grouped shape. Do not change
the maintained layer manifest schema to accept flattened persisted answers.

### Preserve locations from the supplied layout

Carry a typed input-layout marker with source provenance. Direct input errors
point to `/variant`; grouped input errors point to `/ui/variant`; saved-answer
locations remain `/answers/ui/variant`. Escape question/layer keys with the shared
JSON-pointer helper. A synthetic in-memory grouping key must not appear in a file
or inline pointer as if the user had supplied it.

Keep file paths, inline attribution, schema/source locations, and both sides of
saved-answer conflicts. Diagnose ambiguous-key cases with the chosen grouped
interpretation and useful explicit-wrapper guidance, without dumping payloads
or attempting to infer intent from an English validator message.

### Update help only with implemented behaviour

After implementation, show the direct form first for a one-layer example:

```sh
hydragen add ../ui \
  --answers '{"variant":"primary"}'
```

Explain that the grouped form still works for a single layer and is required
when several layers are requested. Show a grouped multi-layer example and a
read-only file example. Explain that names are verified layer names, not path
basenames, and that files follow the same single-versus-multiple rule.

Keep the helper style and authoring rules from `improve-help-presentation`.
Retain strict-JSON, prompt-free, path-base, privacy, and shell-quoting guidance in
the relevant sections. Update `docs/layer-questions.md`, focused README examples,
and `AGENTS.md` explicit-answer rules at the same time. Until then, the active
help change must continue documenting the current grouped form.

## Risks / Trade-offs

- **Layer/question key collision** → Grouped input wins deterministically; the
  existing explicit wrapper can represent every question and value.
- **Different request counts change interpretation** → Base the decision on
  verified effective requests and document that batches require layer keys.
- **Synthetic wrapper corrupts diagnostics** → Keep typed layout provenance and
  test original-input pointers separately from persisted locations.
- **Convenience weakens validation** → Bind into the same grouped representation
  and reuse maintained schemas, validators, conflicts and atomic write checks.
- **Docs advertise a future feature too early** → Keep this proposal separate,
  and change executable help only when the parser supports both forms.
- **Specifications have not been synchronized from the base change** → Record
  the base dependency and synchronize in dependency order before archival.

## Migration Plan

No data migration is needed. Previously valid grouped inputs remain valid, and
new answers still persist under the verified layer name. Implement input binding,
location preservation, coverage, and documentation as one focused follow-up.
The active help change can finish independently. Synchronize the completed
collection baseline before this follow-up's delta specifications.

## Open Questions

No blocking product decision remains for this increment. Implementation should
choose the smallest explicit-input representation that retains layout provenance
without changing grouped library constructors. Broader answer-input formats and
answer replacement remain deferred.
