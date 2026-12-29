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
  "../shared-buttons":
    button_variant: secondary
    retries: 3
```

`answers` groups values by a declaration-derived
[answer key](../GLOSSARY.md#answer-key), then by exact question identifier.
For this local dependency, the key is the stored path `../shared-buttons`, not
the source's declared name `shared-buttons`. Values can be strings, numbers,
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

## Answer keys and declaration association

Derive each outer answer key from its direct `dependencies` declaration:

- **Local dependency:** use the entire exact stored path. If `../shared-ui`
  declares its name as `design-system`, the key is still `../shared-ui`.
  Do not replace it with a basename, declared name, resolved absolute path, or
  normalised spelling.
- **Published dependency:** use its name without the version, retaining any
  scope. `design-system@1.2.0` uses `design-system`;
  `@team/tooling@2.0.0-beta.1+build.7` uses `@team/tooling`, without version,
  prerelease, or build data.

For example, this YAML layer manifest records both kinds of declaration:

```yaml
name: my-project
dependencies:
  - ../shared-ui
  - design-system@1.2.0
  - "@team/tooling@2.0.0-beta.1+build.7"
answers:
  "../shared-ui":
    variant: primary
  design-system:
    theme: dark
  "@team/tooling":
    lint: true
```

Quote strings beginning with `@` in YAML, including scoped declarations and
answer keys. In TOML, quote a path key as a single table-name component:

```toml
name = "my-project"
dependencies = ["../shared-ui"]

[answers."../shared-ui"]
variant = "primary"
```

Saved answers, prompt results, inline JSON, and answer files all use the same
keys. Human-facing prompts still show the source's declared layer name and
question identifier.

If `../ui` is already stored and `/work/ui` identifies the same verified layer,
`hydragen add /work/ui` retains `../ui` and reads or records answers under
`../ui`. Supplied input must also use `../ui`; `/work/ui` is not an alternative
answer key. When several arguments identify the same new dependency, the first
retained reference supplies its key.

### Offline association checks

Strict loading or validation of a complete layer manifest checks its declarations and
saved groups without reading dependency sources or using the network:

- Every saved group, even an empty one, must match exactly one declaration-derived
  key. A group with no match is an **orphan group** and is rejected, not deleted.
  You cannot pre-record a saved group before declaring its dependency.
- Declaration-derived keys must be unique, even if no answers exist. For example,
  `rules@1.0.0` and `rules@2.0.0` collide because both derive `rules`.
- A declaration need not have an answer group. An associated group can retain
  extra saved question IDs, including ones its source no longer declares;
  association is about the outer group, not those nested IDs.

Association does not prove a source exists or its answers satisfy that source's
questions. A missing local directory can still have a correctly associated
group, although add's separate source verification will fail. Standalone answer
maps have no dependency list: their structure is checked separately, then add
requires supplied groups to match its explicitly requested effective keys.

### Migrate older name-keyed answers manually

**This is a breaking prototype format change.** Earlier local groups used the
source's declared name. Convert the outer keys in both saved layer manifests and
supplied answer files or inline maps before using add or strict validation:

1. Inspect each declaration and confirm which source owns each old group. For a
   local source declaring `design-system` at stored path `../shared-ui`, change
   the saved group from `answers.design-system` to `answers["../shared-ui"]`.
2. Make the same outer-key change in any supplied map: for example,
   `{"design-system":{"variant":"primary"}}` becomes
   `{"../shared-ui":{"variant":"primary"}}`. Do not add an `answers` wrapper.
3. Preserve every nested question identifier and value unchanged. If old and new
   groups both exist, inspect and reconcile them yourself rather than expecting
   Hydragen to choose or merge them. Remove an unwanted orphan group only after
   deciding its values are no longer needed.

Correctly associated versionless published groups need no key conversion.
However, **mixed legacy local/published intent cannot be detected**: if an old
local group named `design-system` also matches a published
`design-system@1.2.0` declaration, the new format associates it with the published
dependency. Inspect these cases manually; successful association cannot establish
what an older binary or author intended.

Hydragen does not automatically migrate, rename, merge, discard, or fall back to
local name-keyed groups. A failed saved association stops add before prompts or
writes, including when both a valid path group and an orphan old name group exist.
Remove instead preserves unmatched groups silently; it does not interpret them as
answers for the selected local source. Supplied maps must use the new effective
keys too; no legacy fallback is available there.

Manually changing a local reference from `../ui` to `../layers/ui` also requires
moving its answer group to that exact new key, even if both paths reach the same
directory. A published version change leaves its versionless key unchanged, but
does **not** establish that saved answers are compatible with the new version's
questions. Published addition, remote retrieval, an upgrade workflow, and applying
or rendering answers are not implemented by this key format.

## Removing a dependency and its answers

`hydragen remove <layer> [<layer> ...]` deletes selected direct declarations.
It deletes an entire answers-object member only when at least one proven owner
is selected, all known owners are selected, and no unresolved surviving declaration
could own it. For an exclusively owned `../shared-ui` group,
`hydragen remove ../shared-ui` deletes both the declaration and
`answers["../shared-ui"]`. This whole-member deletion includes empty or malformed
values and obsolete question IDs. Source question schemas are not compiled and
deleted values are not checked against them. A dependency with no answer group
is still removable.

Selection first compares each argument with the exact stored references. It
does not trim, change case, expand home/environment syntax, normalise paths or
resolve aliases for matching. All-exact selection and cleanup do not depend on
reading dependency sources. Completion may make a best-effort lookup of selected
local names for display, but lookup failures are silent and cannot prevent
removal or change answer ownership. Unselected sources are not read for display.
Exact selection removes **all**
occurrences of an identical stored string as one effective selection, including
strings that are not valid references. Other strings and non-string entries in a
mixed dependency array remain unchanged.

An argument without an exact match instead selects by declared name. Published
names come from their stored declarations; local names come from the direct
sources' layer manifests, with stored paths resolved from the consumer's layer
manifest directory. A source must decode safely to an object with a valid name;
unrelated metadata or question defects do not invalidate that identity, and its
questions are not compiled for lookup. Every direct identity must be established
to rule out ambiguity, even for a published-name request. Non-string or
unclassifiable declarations also leave that universe unknown. Identical references
form one group, but distinct references with the same name remain ambiguous,
even if they reach the same directory. Unknown identities or ambiguous names fail
name selection; retry with exact stored references rather
than assuming an unreadable source cannot match. Directory basenames and answer
keys are not substitutes for declared local names. No dependency chain is traversed.
Skipping source-question compilation is the deliberate scope of name lookup,
not a defect or inspection refusal: an otherwise valid named source with questions
does not produce a scope-only warning. Name lookup does not certify the full source.

Remove never prompts. Every selection must succeed before any update; an unknown
or ambiguous selection rejects the whole batch, including requests that matched
exactly. Repeated selections are deduplicated by stored-reference group in
first-request order. A later request for an already-removed dependency fails as
unknown without formatting.

### When answers are retained

Preservation alone does not warrant a warning. Removal reports only demonstrated
limitations of cleanup for the selected dependencies, after primary completion.
The [operation-focused reporting design](../openspec/changes/focus-operation-diagnostics/design.md)
explains this distinction.

Removal never guesses ownership or sweeps orphan answers:

- Unmatched groups, including older local name keys, remain unchanged. For
  `dependencies: ["../layer-a"]` with `answers.layer-a`, removing `../layer-a`
  retains that group silently. Name selection has the same cleanup rule once its
  separate identity checks pass.
- If one owner of a shared key survives, the shared member remains. For example,
  removing only `rules@1.0.0` from declarations of both `rules@1.0.0` and
  `rules@2.0.0` retains `answers.rules`. Selecting every owner permits deletion
  only if no unresolved survivor could own it. Known surviving ownership is normal
  preservation, not a warning that selected cleanup was incomplete.
- Any unclassified surviving declaration prevents answer-ownership proof, so all
  answers are preserved. An invalid selected string does not acquire an answer
  key merely because an answer member has the same text. Warn only if an object
  member at a selected schema-derived key exists, has a proven selected owner and
  no known surviving owner, and unresolved surviving ownership is what prevents
  its otherwise permitted deletion. Identify uncertainty, not exclusive ownership.
- A non-object `answers` value is preserved as opaque data. Opacity alone cannot
  establish a selected answer group or its owner and does not warrant a warning.

A legacy-looking key matching a surviving published declaration keeps that
association; removal cannot infer its earlier intent. Relevant cleanup warnings
identify the affected member and reason without printing saved answer payloads.

Remaining dependencies keep their order. Unrelated decoded values, including
invalid metadata, the consumer's own questions, author representation and extra
fields, are preserved. Removing the final array entry omits `dependencies`;
deleting members that empty the answers object omits `answers`. A pre-existing
empty `answers` object remains when no member was deleted. There is no retention
flag, automatic migration, backup group or general answer-reset operation.
Re-adding cannot restore deleted answers; retained invalid associations can still
block add's strict checks.

### Safety and outcome

Remove checks validity but requires only the facts needed for safe selection,
cleanup and preservation. Unrelated content findings do not require full repair
first. Guarded decoding, an object root, an interpretable dependency array, schema
machinery readiness and file safety remain prerequisites. A malformed dependency
container cannot be treated as an empty list.

The complete selected layer manifest is canonically formatted and guarded-reparsed.
Before staging, removal proves exact equality to the expected decoded document,
allowing only selected declaration occurrences, proven whole-member deletions and
the empty-container cleanup above. It does not require the final document to be
wholly valid. Unrepresentable or lossy output is refused without writing. One
atomic replacement installs the planned changes, using the existing
[file-safety and concurrency limits](../README.md#existing-files-and-failures).
This changes neither source content nor project, workspace or contribution files;
it does not render, capture contributions, use a registry or change Git, and does
not establish that remaining contributions will work without the removed layer.

After replacement, primary completion write/flush precedes relevant stderr
warnings. The legacy name-selected example simply reports
`Removed layer-a from layer-b.`; its unmatched group remains
unchanged without a warning. Exact-reference selection still reports the unchanged
reference, not a name discovered just for display.
Warnings identify actual selected-cleanup limitations, not unrelated findings,
opaque containers alone or incompleteness of an unrequested audit. Remove does
not compile the destination's own questions or run broad content audits solely to populate
warnings. Required schema setup, safe decoding, classification, ownership and
preservation checks remain in force. Relevant notices are bounded, not required
safety checks.
Quiet success is not a validity certificate or a new checking command.
Completion uses the destination's valid name, otherwise the actual selected layer
manifest path. Shared path presentation defaults to the layer-root-relative
spelling, not a nested invocation directory, with base context and meaningful
outside paths or absolute recovery locations when needed. Stored references,
answer keys and metadata remain unchanged.
Failed preparation reports the requested removal and concrete
obstacle without claiming completed retention. Replacement failures identify
staging leftovers where applicable; completion-delivery failures after replacement
say the layer manifest was already updated.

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

Valid saved answers under an already declared dependency's effective key are
reused unchanged when that source is explicitly requested. Saved groups without
a declaration are rejected; add cannot make an orphan group valid by adding its
source later in that invocation. An invalid saved answer to a currently requested
question, including an optional one, fails before prompts or staging; explicit
input cannot replace it. Extra saved question IDs and unrequested groups
associated with existing declarations keep their values, without cleanup or
migration, although a successful add rewrites the whole file in Hydragen's
standard layout. Add has no answer replacement or reset operation.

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
`Add ../shared-buttons (shared-buttons) to my-project`, without a logo or version
banner. Prompts lead with the question title, then show quiet
`retained-reference (local-name) · question_id` context beneath it.
The context and add results identify the same retained dependency declaration,
not a different alias supplied for this invocation. Answer keys remain separate
storage identifiers.
The entire context line is dim regular-weight text, leaving
the question visually primary and cyan for active controls. Without a distinct
title, the identifier is the main label and only the dependency label appears
beneath it, without repeating the identifier.
Descriptions provide further context.
The native layout, optional annotation, rejection, and `Skipped` presentation
follow init. There is no final confirmation step. Escape/Ctrl-C cancels the whole
collection with a nonzero exit and no changes; unexpected input/I/O failures are
reported separately.

## Prompt-free inline objects and answer files

```sh
hydragen add ../shared-buttons --answers answers.json
hydragen add ../shared-buttons --answers '{"../shared-buttons":{"button_variant":"secondary","retries":3}}'
```

Both forms supply the answer map itself, not an `answers` wrapper:

```json
{"../shared-buttons": {"button_variant": "secondary", "retries": 3}}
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

Every supplied answer key must match an effective explicitly requested dependency
in this invocation, using its retained declaration rather than a new alias
spelling. Each supplied question must exist on that source. Unknown/unrequested
keys and undefined question IDs fail, even when equivalent extra keys are preserved in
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
changing question or answer values. The
[answer-association design](../openspec/changes/associate-answers-with-dependency-references/design.md)
and [association specification](../openspec/changes/associate-answers-with-dependency-references/specs/dependency-answer-association/spec.md)
supersede the earlier name-keyed local storage/input rule and permission to save
groups before declaring their dependencies. The
[removal specification](../openspec/changes/remove-layer-dependencies/specs/layer-dependency-removal/spec.md)
defines explicit dependency-and-answer deletion; it does not add general answer
replacement or reset.
The [compatibility specification](../openspec/changes/establish-layer-compatibility/specs/layer-compatibility/spec.md)
adds the required support declaration and early version check; earlier examples
without compatibility are not complete current layer manifests.
Transitive aggregation, application/rendering, automatic defaults, answer
changes/reset, update migrations, and secret handling are separate future work.
