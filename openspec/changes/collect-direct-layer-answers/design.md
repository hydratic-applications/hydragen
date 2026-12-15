## Context

The user selected layer manifests for source questions and consumer answers,
native cliclack for interaction, and one validated answer file as a separate
automation route. They then selected standard JSON Schema with two readable
aliases instead of the initial custom choice-only format. Before merging this
change, they also selected inline JSON through the same `--answers` option,
with deterministic detection rather than a second flag or parse-and-file fallback.

Yargs' option objects are its JavaScript API, not a portable validation standard.
Hydragen already uses `jsonschema` 0.59 with default features disabled. Reusing
its Draft 2020-12 validator avoids adding JavaScript or a second validation
language. Relevant primary sources:

- [Yargs API](https://github.com/yargs/yargs/blob/main/docs/api.md)
- [`jsonschema` 0.59](https://docs.rs/jsonschema/0.59.0/jsonschema/)
- [JSON Schema annotations](https://json-schema.org/understanding-json-schema/reference/annotations)
- [Draft 2020-12 validation](https://json-schema.org/draft/2020-12/json-schema-validation)

Add currently verifies local relationships and updates references without
prompts. This increment deliberately extends that interaction while preserving
batch verification, source-preserving edits, atomic replacement, and legacy
questionless behaviour. It collects inputs; it does not apply content.

## Goals / Non-Goals

**Goals:** Let directly requested local layers declare flexible, standards-based
answer constraints; collect missing values through native cliclack or one
strictly separate inline-or-file argument route; reuse valid saved values; persist references
and answers together without rewriting existing source.

**Non-Goals:** Rendering, templates, transitive question collection, optional
questions, automatic default insertion, coercion, secret input, answer
replacement/reset, registry sources, per-question flags, executable validators,
or a general schema-driven widget framework.

## Decisions

### Use standard per-answer schemas with two optional aliases

`questions` is an optional map from non-blank identifiers to JSON Schema object
or boolean schemas. Each entry validates one answer independently. Every declared
question requires a present answer at add; `false`, `0`, `""`, and `null` are
present values, not omission. A schema's `required` keyword retains its standard
meaning for properties inside an object answer. It does not control whether a
question is asked. `default` and `examples` remain annotations; neither supplies
an answer or silently prefills one.

Support exactly two Hydragen authoring aliases: `prompt` → `title` and
`choices` → `enum`. Encourage these readable spellings in usage examples while
showing that canonical standard schemas work unchanged:

```yaml
name: layer-a
questions:
  button_variant:
    prompt: Which button variant should this project use?
    choices: [primary, secondary]
  retries:
    title: Retry count
    type: integer
    minimum: 0
```

```yaml
name: layer-b
dependencies: ["../layer-a"]
answers:
  layer-a:
    button_variant: secondary
    retries: 3
```

Normalize a copy in memory before meta-validation and compilation. At a schema
object, replace an alias with its canonical keyword; if both exist with equal
decoded values, keep the canonical value, otherwise report a conflict with both
locations. Validate canonicalized keyword values through the standard
meta-validator, not custom rules such as non-blank titles or string-only enums.
Unrecognized extension keywords remain annotations, not new Hydragen aliases.

Walk only these schema-bearing positions: root; schema values in `$defs`,
`definitions`, `properties`, `patternProperties`, and `dependentSchemas`;
schema-array members of `allOf`, `anyOf`, `oneOf`, and `prefixItems`; and the
single-schema positions `items`, `contains`, `additionalProperties`, `unevaluatedProperties`,
`unevaluatedItems`, `propertyNames`, `not`, `if`, `then`, `else`, and
`contentSchema`. Do not rename dictionary keys themselves or descend into
`enum`, `const`, `default`, `examples`, `required`, or arbitrary extension data.
Thus a property literally named `choices` stays named `choices`, while a schema
describing that property's value can use the aliases.
Traversing `definitions` supports normalization/reference targets, not a legacy
dialect or legacy keyword behaviour.

Keep original documents and source bytes untouched. Aliases are Hydragen
extensions: an external validator must receive the normalized schema to enforce
`choices`; the authored alias is not itself a standard validation keyword.

### Share offline compilation independently of prompt support

The maintained `schemas/layer-manifest.schema.json` defines question-map shape,
non-blank identifiers, object/boolean schema entries, and answer-map shape.
Reusable library validation also normalizes, meta-validates and compiles every
declared question schema using `jsonschema` 0.59, Draft 2020-12, and the existing
offline validator configuration, including format assertions. All supported
formats and library callers share this path. Root-schema shape validation alone
must not accept malformed nested schemas.

Fix the initial dialect to Draft 2020-12; an omitted `$schema` uses it and an
explicit incompatible dialect fails without retrieval. Compile each question
as its own schema resource, not as part of the layer manifest schema. Allow a
root `$id` and standard local anchors, but refuse nested `$id` in this initial
profile. Only fragment-only `$ref` and `$dynamicRef` may resolve within the
question; their pointer/anchor targets must be recognized schema positions.
Refuse recursive reference graphs, including non-progressing cycles, before
compilation; acyclic local references work. This is an explicit initial support
limit, not a claim that recursive schemas violate JSON Schema.

Use both offline configuration and a deny-retrieval registry, with only
registered/intrinsic resources. Never retrieve cross-question, layer manifest,
network, or filesystem resources or run JavaScript validators. Unresolvable,
unsupported, or recursive references produce attributed source-definition
failures; bundled validator setup failures remain distinct.

Apply explicit dynamic validation limits: each canonical schema is at most
256 KiB, depth 32, 2,048 JSON value nodes, and 4,096 expanded schema traversal nodes
through acyclic references; each answer value is at most 64 KiB, depth 64, and
4,096 JSON value nodes. Use the library's regex backtracking limit of 10,000.
Measure bytes as compact UTF-8 JSON, root depth as one, and tree nodes as every
scalar/array/object value in the schema or answer, including literal schema data.
Expanded traversal counts visits at the listed schema positions.
Count repeated referenced traversal against the expansion budget without
materializing an unbounded expansion. Check bounds before expensive compilation
or value validation. Refusals name the source/question or answer, limit, and
observed boundary; they do not truncate values or weaken constraints. These
operational bounds are not a custom validation grammar or a promise of a
cancellable wall-clock timeout.

Represent answers as `serde_json::Value`. The outer `answers` map is keyed by
valid layer name and each group by non-blank question ID; values are any supported
JSON data, not only non-blank strings. Completeness, source identity, and
saved/file conflicts are relationship checks; actual value acceptance always
uses the same compiled question validator, whether saved, supplied, prompted, or
checked in the final plan. Prompt specialization never narrows schema validity.
For example, `true` accepts any supported JSON value and `false` accepts none.

### Verify and freeze the full batch before collecting

Complete current-layer, existing-direct-dependency, and requested-batch checks
before opening a session. Retain already-loaded requested source documents and
verified identities; do not reread definitions during prompts. Deduplicate
sources in first-appearance argument order; use an explicit `BTreeMap` for
lexical question-ID order. Enum order remains authored array order.

Only explicitly requested direct local sources supply questions, including
already-present sources. Existing but unrequested dependencies remain verification
prerequisites, not questionnaires. Never traverse a source's dependency chain.

Match saved values by verified layer name and exact question ID. Reuse valid
values unchanged, including saved answers predating a dependency declaration.
An invalid saved answer for a currently requested question fails before prompts
or staging; a file cannot replace it. Preserve schema-valid extra saved question
keys and unrequested groups without interpreting or deleting them. Source
evolution, cleanup, and reconfiguration remain deferred.

### Keep explicit answer input entirely separate from interaction

Add one long-only `--answers <VALUE>`, scoped to add. It accepts a strict JSON
layer-name to question/value map either inline or through a file, without an
`answers` wrapper. Retain a native argument rather than require all file paths
to be UTF-8.

For a losslessly UTF-8 argument, ignore only leading JSON whitespace (space,
tab, carriage return and line feed) for detection. If the next character is `{`,
parse the original, unchanged argument as inline strict JSON. Otherwise treat the
original argument as a native file path, including non-UTF-8 paths. Do not trim
paths, probe file existence to select a route, or fall back to a file after a JSON
error. A path beginning with `{` can be supplied as `./{...}` or an absolute path.
The top-level map is always an object; arrays can be individual answer values,
not top-level inline answer maps. Tokens such as `[]`, `null` and `false` are
paths, not extra inline syntaxes.

Relative file paths use invocation cwd, unlike dependency paths which use the
declaring layer manifest directory. Inline input needs no temporary file, but is
subject to shell quoting, operating-system argument-size limits, shell history
and process-list exposure. Neither route is a secret-input facility.

Handle clap help/version/usage before interpreting the value or reading a file.
Reuse maintained strict
JSON decoding, including duplicate decoded-key checks at every depth. Validate
map shape through the maintained schema definitions, then each supplied
layer/question key against the verified explicit request set and each value
through its compiled question schema. Reject extra keys, invalid values, and
conflicts. Equal saved/supplied values are harmless; unequal values fail with both
locations. Combine with valid saved values before checking every required
question's presence. Files remain read-only. Attribute inline decode/shape/key/
value/conflict failures to `--answers` and the relevant JSON pointer, not a
fabricated file path or a collected prompt answer. Do not echo the full raw
argument merely to label its source.

Supplying `--answers` always selects prompt-free execution, including in an
eligible terminal. Missing, malformed, invalid, conflicting, or incomplete input
fails without any cliclack fallback, guided opening, staging, or writes. No
per-question flags, positional answers, environment shortcuts, or piped answers.

### Use a small native cliclack adapter, not a form engine

Without `--answers`, use shared eligibility: all standard streams are terminals, CI
disabled, and no `--non-interactive`. Source arguments do not disable questions.
If answers are missing and input is ineligible, fail with layer/question
attribution and terminal/file recovery. Valid saved answers permit unattended use.

Choose only a small presentation specialization from the normalized top-level
schema, in this priority order:

1. A nonempty top-level `enum`: validate every candidate through the whole
   compiled schema and present only admissible values in their declared order,
   with typed indices retaining original JSON values. Initially highlight the first
   entry; only acceptance supplies an answer. Display strings readably and other
   values as JSON, never recover payloads from labels.
2. An unambiguous single top-level `type: string`: native text, keeping raw text
   without JSON parsing, trimming, empty-as-skip, or coercion.
3. An unambiguous `type: boolean`: native confirm; no value exists until explicit
   acceptance.
4. An unambiguous `type: integer` or `type: number`: native text, parsed as one
   strict JSON value then checked with the compiled schema, never a bespoke
   numeric grammar.
5. Everything else, including object/array/union schemas, boolean schemas, and
   constraints expressed through composition or references without a clear
   top-level specialization: native JSON text input with strict parse and schema
   validation.

Specialized input still passes through the same compiled validator on submission.
Fail explicitly before prompts for a literal `false` schema or an enum with no
admissible candidates. Do not attempt general schema satisfiability analysis.
Parsing/validation failures remain editable with cause-specific feedback and no
writes. No arbitrary nested widgets, inferred defaults, skip choices, or final
confirmation.

Display layer name and stable question ID, plus `title` when usable (otherwise
the ID), with useful `description` context. Do not require title for validity.
Escape all external text at the display boundary, including labels, completed
answers, and validator causes; retain original values for validation/storage.
Use native wrapping/scrolling and supported shared theme/session hooks.

Collect missing questions in one guided session with a single session opening;
guided completion/errors use stderr and no duplicate stdout success. No missing
questions means no guided frame or opening. Escape/Ctrl-C yields one nonzero
no-files-changed cancellation report; unexpected prompt/EOF/I/O failures stay
operational errors. Never reopen terminals or let workers read input.

### Insert references and arbitrary answer values in one atomic update

Keep new values in memory until every answer is resolved. Extend the existing
format-aware editor to insert absent groups/keys alongside dependency appends.
Retain bytes, order, comments, and existing values; never normalize authored
schemas or overwrite answers. Support ordinary JSON/JSONC objects, YAML block
and flow maps/collections, and TOML inline/table/dotted layouts. Missing root
fields follow established tail-insertion rules without moving existing entries;
when both are absent, insert dependencies then answers. Extend existing maps in
place. Preserve unrelated YAML scalar and collection-boundary safeguards.

Encode values only when the selected format can represent the exact JSON data.
For example, TOML has no null, including nested nulls: refuse specifically before
staging, naming the answer and format, not transform it to text, omit it, convert
formats, or insert an empty substitute. The same rule covers any unsupported
value or source arrangement. Prompt support and schema validity do not promise
representability in every format; explain how to use a suitable layer manifest
format without automatically performing a conversion. Base representability on
actual lossless encoding and established-parser roundtrip; do not blanket-refuse
mixed arrays that TOML can represent.

Before staging, reparse with the established decoder, validate the complete
candidate, recheck planned answers through the frozen validators, and prove the
only decoded changes are intended reference appends and absent-answer insertions.
Retain insertion-only verification plus independently specified byte/comment
regressions. Use one hidden sibling staging file, original permissions, sync,
close, and atomic replacement for the whole candidate. No staging while prompting.
Existing cleanup, reporting, file-identity and concurrency limitations remain:
no locks, stale-content checks, merge, power-loss guarantee, or metadata expansion.

### Distinguish additions, answer-only updates, and true no-ops

No-op means neither new dependency references nor new answers. Fully answered
repeats retain byte/metadata/no-staging guarantees. Repeated sources with missing
answers can produce answer-only updates.

Preserve existing questionless single/grouped text and compact stdout behaviour.
For a single answer-only update use `Saved answers for <dependency> in
<destination>.`; for multiple sources retain destination/outcome groups and add
one counted `Answers saved` group naming sources receiving new values. With
reference additions and answer insertions, retain the existing addition outcome
and add the answer summary. Groups preserve request order, omit empties and
unrequested names, and do not list answer payloads. Blue info is only for true
no-ops; any persisted reference or answer addition uses green success. Guided
sessions report the same facts once on stderr within the session.

Keep warning/error streams, escaping, colour gates, and source-group diagnostics.
Completion errors returned by the established fallible reporting path after
replacement must say the layer manifest was already updated, including answer-only
updates; no-op reporting failures must retain unchanged state. Warning/error
delivery stays best effort, with no descriptor prechecks or rollback.

## Risks / Trade-offs

- **Aliases can accidentally change data:** Walk only known schema positions;
  test nested schemas, property names, annotations, and equal/conflicting pairs.
  Preserve source and explain the external-validator boundary.
- **Flexible schemas exceed simple prompts:** A generic strict-JSON text fallback
  keeps standard validity independent of widget support without a form framework.
- **Not every valid JSON value fits TOML:** Fail specifically without mutation;
  do not weaken schemas or silently transform data.
- **Known fields tighten earlier extra-data acceptance:** Reject malformed schema
  definitions consistently and provide useful authored locations.
- **Nested insertion is subtle:** Extend existing source facts and both
  preservation proofs, retaining independent expected-output regression oracles.
- **Sources can change:** Freeze this invocation's definitions; reject invalid
  saved current answers without inventing migrations or concurrency guarantees.

## Migration Plan

Reconcile specs/tasks and obtain the updated coverage review before runtime work.
Implement schema/model/compiler/file decoding/edit preparation first, then
independent backend review and API handoff. Implement CLI and deterministic
captured/PTY tests only after that gate, followed by independent interaction/DX
review. The oracle accepted the revised schema direction and phased ownership
subject to the concrete profile/resource gates above; implementation coverage
remains a pending gate, not tested behaviour.

Finally update concise user/contributor documentation, current-status context,
and the authorised `HT001/layer-a` and `layer-b` example without changing its
button content or rendering it. Encourage the two aliases while documenting plain
standard schemas and annotation-only defaults. Keep prior philosophy artifacts
separate. Runtime schemas/fixtures stay outside `openspec/` and the external demo.

## Open Questions

Transitive aggregation, optional questions, automatic defaults, explicit ordering,
secret handling, reconfiguration/migrations, rendering semantics, and richer
presentation remain separate work. This increment does not settle them.
