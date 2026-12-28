# Layer questions and answers

A layer can declare questions for supported variation, such as a button variant
or retry count. `hydragen add` collects answers for explicitly requested direct
local layers and saves them in the consumer's layer manifest. It does not yet
apply those answers to files, render content, or collect questions from a
dependency's own dependencies.

Answers configure what a dependency is intended to supply. They are not
[contributions](../GLOSSARY.md#contribution), which describe the consumer's own
additions, modifications, and deletions beyond that configured result.

## Declare questions and store answers

In the source layer's `layer.yaml`:

```yaml
name: shared-buttons
hydragen: =0.1.0
questions:
  button_variant:
    prompt: Which button variant should this project use?
    choices: [primary, secondary]
  retries:
    title: Retry count
    optional: true
    type: integer
    minimum: 0
```

Each `questions` key is a non-blank identifier, kept exactly as written. Its value
is an object or boolean JSON Schema describing valid values for one answer,
independently of other answers.
`questions` may be absent or an empty object. A title and type are not required.
Use standard schema constraints rather than a separate Hydragen question grammar.

After `hydragen add ../shared-buttons`, the consumer might have:

```yaml
name: my-project
hydragen: =0.1.0
dependencies:
  - ../shared-buttons
answers:
  shared-buttons:
    button_variant: secondary
    retries: 3
```

`answers` groups values by the source's verified layer name, not its directory
name or path, then by exact question identifier. Values can be strings, numbers,
booleans, arrays, objects, or null, subject to the question schema and the storage
format. The outer map and each group must be objects; they may be empty. A null
answer is different from a null group, which is invalid.

Questions are **required by default**. At an object question's root,
`optional: true` permits omission; omitted `optional` or `optional: false` means
required. The marker must be boolean. Boolean schemas such as `true` are required
by default. Only the question-root marker has this meaning: a nested schema or
literal answer property named `optional` does not change question presence.

Every provided answer must satisfy its source schema. Required answers also
reject the empty string `""` on every route, including saved, file, inline, and
prompt input, even if the source schema permits it. This rule concerns the
whole answer, not empty strings inside an array or object. Optional questions
may accept intentional empty-string values. `false`, `0`, `null`, and empty
containers are values, not omission. Text is not trimmed: whitespace remains
subject to the source schema.

`optional` is Hydragen presence metadata, not a third alias or JSON Schema's
`required` keyword. Standard `required` controls properties inside an object
answer, not whether to answer the question. `default` and `examples` are
annotations: they describe values but neither supply nor prefill an answer.
In contrast, `const` requires the answer to equal its value; it does not supply
that value either.

YAML/YML, JSON, JSONC, and TOML layer manifests use the same decoded content
rules. These examples use this checkout's development declaration, `=0.1.0`;
every source and consumer needs its own
[compatibility declaration](layer-compatibility.md). Init generates compatibility,
not question or answer placeholders.

## Two readable aliases

Hydragen supports exactly `prompt` → `title` and `choices` → `enum`. The example
uses both aliases and canonical keywords; either spelling works. If both
spellings occur at the same schema object, equal decoded values are accepted and
different values fail with both locations. Standard keyword validity is checked
by the JSON Schema engine, not by custom title or choice rules.

Aliases are normalised only in an in-memory copy, not in stored question keys or
values. Loading remains read-only; successful add may reformat the destination
layer manifest without changing those keys or values. External JSON Schema tools
need the canonical form to enforce `choices`; the alias itself is not a standard
validation keyword. Unknown extension keywords do not become extra Hydragen
aliases or validation rules.

Normalisation follows only locations that hold schemas:

- The question root.
- Map values in `$defs`, `definitions`, `properties`, `patternProperties`, and
  `dependentSchemas`.
- Array members of `allOf`, `anyOf`, `oneOf`, and `prefixItems`.
- The schema under `items`, `contains`, `additionalProperties`,
  `unevaluatedProperties`, `unevaluatedItems`, `propertyNames`, `not`, `if`,
  `then`, `else`, and `contentSchema`.

Map keys are never renamed. A property named `choices` stays named `choices`,
although the schema describing that property can use aliases. Data inside
`enum`, `const`, `default`, `examples`, `required`, and arbitrary extension values
is not rewritten. Walking `definitions` supports alias handling and reference
targets, not older JSON Schema dialect behaviour.

## Supported JSON Schema profile

Each question uses **Draft 2020-12**, a version of the JSON Schema standard, and
is compiled as its own **resource**: a self-contained schema document, independent
of other questions and of the layer manifest's schema. Omitting `$schema`
selects Draft 2020-12; an incompatible declared version is refused.
Standard schema-definition checks and answer validation use
the shared `jsonschema` engine with offline format assertions, such as email/URI
syntax checks, without verifying reachability.

A root `$id` may identify the question resource, and local `$anchor` and
`$dynamicAnchor` names may identify schemas within it. Nested `$id` resources are
not supported. `$ref` and `$dynamicRef` must be fragment-only references within
the question, such as `#/$defs/retry` or `#retry`, and must target one of the
schema locations listed above. They cannot target literal enum/default/example
data or an unknown extension's contents.

Acyclic local references work: following them must not lead back to a schema
already on the same reference path. Recursive graphs, including cycles that make
no progress, are refused before compilation. Recursion is valid in JSON Schema
generally; this is a Hydragen support boundary, not a new definition of schema
validity. Cross-question, layer-manifest, external URI, and relative-file
references are refused. Hydragen retrieves no schema from the network or
filesystem and runs no executable or JavaScript validator.

### Processing limits

Limits apply to every answer route, including saved values, inline objects,
files, enum candidates, prompts, and final update checks:

- Each canonical question schema, after alias normalisation: at most **256 KiB**
  of compact UTF-8 JSON, **depth 32**, and **2,048 JSON value nodes**.
- Expanded traversal of schema locations through acyclic references: at most
  **4,096 visits**, counting repeated reference visits even to the same target.
- Each answer value: at most **64 KiB** of compact UTF-8 JSON, **depth 64**, and
  **4,096 JSON value nodes**.
- The engine uses `fancy-regex` with a **10,000 backtracking limit**, bounding
  that regular-expression engine's retry work.

A KiB is 1,024 bytes. Compact JSON excludes formatting whitespace. The root is
depth **one**; every scalar, array, and object value counts as a node, including
all literal data in schema annotations and extensions, not just nested schemas.
Exact-boundary values remain eligible for validation. Over-limit input is refused
with its question/answer location and applicable limit; values are not truncated
or coerced and constraints are not skipped.

These are resource bounds, not a guaranteed wall-clock duration or cancellable
validation timeout. Schema preparation failures and answer resource/evaluation
failures stop the operation without writes; they are not editable retry prompts.
An ordinary schema rejection or required empty answer during guided entry can
be corrected in place. Source-authored definition failures are attributed to
that source and question, not confused with failures preparing Hydragen's
bundled schema machinery.

## Guided collection and saved values

Add checks each loaded layer's declared support for the running CLI before
compiling its source questions. It verifies the current layer, existing direct
dependencies, and the whole requested batch before collecting anything.
It freezes the loaded source schemas for that invocation. Sources are deduplicated
in first-appearance argument order;
questions use lexical identifier order and enum choices retain authored order.
Existing but unrequested dependencies are checked, not questioned. The current
layer's own questions and transitive dependencies are not collected.

Valid saved answers are reused unchanged, even if recorded before the dependency
reference was added. An invalid saved answer to a currently requested question,
including an optional one, fails before prompts or staging; explicit input cannot
replace it. Extra saved question keys and unrequested groups with valid map
shapes keep their values, without cleanup or migration, although a successful add
rewrites the whole file in Hydragen's standard layout. Add has no answer
replacement or reset operation.

Without `--answers`, missing questions use native cliclack terminal controls only
when all standard streams are terminals, CI is disabled, and
`--non-interactive` is absent. Otherwise missing required answers fail without
reading piped input or opening another terminal; absent optionals do not block
unattended execution. If no questions remain unanswered, or the source declares
none, no guided session opens.

Prompt selection uses the first applicable rule from the canonical top-level
schema:

- `enum` uses a selector. Every candidate is checked against the **whole schema**,
  required-answer policy, and resource limits first; only admissible values
  appear, in authored order. Values retain their JSON types, independently of
  displayed labels. Required selectors start on the first value; optional
  selectors start on a separate Skip action. Nothing is answered until accepted.
- A single `type: string` uses raw text without JSON parsing or trimming.
- A single `type: boolean` uses confirmation when required, or a selector with
  false, true, and initially selected Skip when optional. Provided booleans are
  validated on acceptance; false is never a skip.
- A single `type: integer` or `type: number` uses text parsed as one strict JSON
  value, then validated without numeric coercion.
- Other schemas use strict JSON text, including objects, arrays, unions,
  reference-only schemas, and boolean schemas without a specialised form.
  For example, enter `{"host":"localhost"}` for an object answer or `null` for null.

At every **required text control**, empty Enter stays at that question with
required-answer feedback before JSON parsing. At every **optional text control**,
including numeric and JSON input, empty Enter omits the answer before parsing.
The field is labelled optional and gives local clear-and-Enter guidance. Accepted
omission displays `Skipped`, as in init. Explicit JSON text `""` is not blank
input: it can supply an optional empty-string value if schema-valid, but required
questions reject it. An optional enum can likewise provide an intentional empty
string; a string value labelled `Skip` remains distinct from the Skip action.

A `true` question schema accepts every supported value except `""`, because it
is required; `false` accepts none. A literal `false` schema or required
top-level enum with no admissible values is refused before prompts.
An optional enum with no admissible values offers only Skip. An empty enum is
a valid standard schema definition, not a compilation error. Definition, setup,
reference, resource, and evaluation failures remain fatal even for optional
questions; they do not turn into skips. Hydragen does not otherwise attempt to
prove that every schema has a possible answer. Every provided value uses the
same validation as saved/inline/file/final-plan values; controls do not define
a second acceptance grammar.

Guided add starts with a short operation sentence, such as
`Add shared-buttons to my-project`, without a logo or version banner.
Prompts lead with the question title, then show quiet `layer-name · question_id`
context beneath it. The entire context line is dim regular-weight text, leaving
the question visually primary and cyan for active controls. Without a distinct
title, the identifier is the main label and only the layer appears beneath it.
Descriptions provide further context.
The native layout, optional annotation, rejection, and `Skipped` presentation
follow init. There is no final confirmation step. Escape/Ctrl-C cancels the whole
collection with a nonzero exit and no changes; unexpected input/I/O failures are
reported separately.

## Prompt-free inline objects and answer files

```sh
hydragen add ../shared-buttons --answers answers.json
hydragen add ../shared-buttons --answers '{"shared-buttons":{"button_variant":"secondary","retries":3}}'
```

Both forms supply the answer map itself, not an `answers` wrapper:

```json
{"shared-buttons": {"button_variant": "secondary", "retries": 3}}
```

The same `--answers <VALUE>` option chooses the form predictably, without checking
whether a file exists:

- If the argument is losslessly UTF-8 and its first character after leading JSON
  whitespace is `{`, it is inline JSON. JSON whitespace means only ordinary
  space, tab, carriage return, and line feed. Detection ignores that prefix, but
  the original argument is parsed unchanged, retaining useful error locations.
- Every other argument is the unchanged native file path, including non-UTF-8
  paths and paths containing surrounding whitespace. To name a file beginning
  with `{`, use `./{filename}` or an absolute path.

Malformed inline input never falls back to a same-named file. Tokens such as
`[]`, `null`, and `false` are file paths, not additional inline forms. The
top-level answer map must be an object. Arrays can still be individual answers
where the question permits them, for example a `hosts` value of `["a", "b"]`
inside a layer's question/value object.

This route never prompts, even if the terminal would otherwise allow it. Both
forms require strict JSON: no comments, trailing commas, JSON5 syntax, multiple
top-level values, or duplicate decoded keys at any depth. Files are read-only
and must contain UTF-8 text. The same strict JSON rules apply to JSON-valued
prompt entry.

Every supplied layer must be explicitly requested in this invocation, and each
supplied question must exist on that source. Unknown/unrequested layers and
undefined question IDs fail, even when equivalent extra keys are preserved in
saved data. Equal saved/supplied values are harmless; different values fail rather
than replacing the saved value. All supplied values are validated. Combined
valid saved and supplied values must answer every required question; a partial
object is sufficient if saved values supply the remaining required answers.
Absent optionals are allowed, but every provided optional value is still checked.
Invalid input or missing required answers fail without fallback questions,
staging, or writes. Inline diagnostics identify `--answers` and the relevant
JSON location rather than pretending it is a file or a prompted answer.

Relative answer-file paths resolve from the **invocation directory**. Relative
source paths resolve from the **selected layer manifest's directory**. For
example, from `/work/app/src`, with `/work/app/layer.yaml` selected,
`../shared` means `/work/shared`, but `answers.json` means
`/work/app/src/answers.json`.

Quote inline JSON so the shell passes it as one unchanged argument; the examples
use POSIX-shell single quotes. Other shells may need different quoting.
Inline input avoids a temporary answer file, but command arguments can appear in
shell history and process lists and have operating-system size limits. Prefer a
file for larger maps. Both forms use the same answer validation and limits.

## Persistence and privacy

New answers and optional omission decisions remain in memory until collection
is complete and all required and provided answers are validated. Add records
only absent answer groups/keys and new references, preserving every existing
configuration value and authored schema key/value. It then serializes the whole
destination layer manifest in a consistent, readable native format. Hand-edited
layout and comments are not preserved; JSONC output uses the pretty JSON subset.
All changes are saved through one atomic replacement, never separate partial
updates. Re-adding a dependency with missing answers can save answers alone.
Without new references or answers, a successful add still corrects noncanonical
formatting and reports a formatting-only update. It avoids staging/replacement
only when the complete candidate already matches the file.
Skipping does not save a key, null substitute, skip marker, or otherwise unneeded
empty answer group. Skipping every unanswered optional on an existing dependency
adds no values, but may still permit a formatting-only update after successful
collection. No skip is remembered, so explicitly re-adding that source may
offer its unanswered optionals again.

The destination format must represent the exact JSON data. TOML cannot represent
null at any depth; other numeric/representation limits can also prevent lossless
serialization. Add refuses with the affected answer and format before staging, rather
than stringifying, dropping, coercing, or automatically converting it. Choose a
suitable layer manifest format deliberately if needed. A mixed-type TOML array
is not refused solely because its element types differ.

Existing [file-safety and concurrency limitations](../README.md#existing-files-and-failures)
still apply: atomic replacement is not a lock or protection from another writer's
lost updates, and abrupt termination can leave a hidden staging file.

**Do not enter secrets through prompts, inline input, or files.** There is no
secret-input or encrypted-storage facility. Guided answers can be visible in the
terminal; answers persist unencrypted in a layer manifest that may be committed
or shared.
Invalid-input diagnostics may include payload values. Normal completion
reports saved-answer facts without listing payloads, but is not a redaction
guarantee for errors or interaction.

## Specifications and remaining scope

See the [collection specification](../openspec/changes/collect-direct-layer-answers/specs/layer-question-collection/spec.md),
[interaction specification](../openspec/changes/collect-direct-layer-answers/specs/cli-interaction/spec.md),
and [design decisions](../openspec/changes/collect-direct-layer-answers/design.md).
The [canonical formatting design](../openspec/changes/pretty-layer-manifest-updates/design.md)
supersedes that earlier change's insertion-only/source-layout promises, without
changing question or answer semantics.
The [compatibility specification](../openspec/changes/establish-layer-compatibility/specs/layer-compatibility/spec.md)
adds the required support declaration and early version check; earlier examples
without compatibility are not complete current layer manifests.
Transitive aggregation, application/rendering, automatic defaults, answer
changes/reset, update migrations, and secret handling are separate future work.
