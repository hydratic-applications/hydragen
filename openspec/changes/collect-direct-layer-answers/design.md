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

The original collection and inline-input increments are implemented. Their
completed tasks and verification results describe the earlier contract. The
approved follow-up below adds explicit optional questions and required-answer
empty-string rejection; it is not yet implemented. It preserves batch
verification, source-preserving edits, atomic replacement, and questionless
behaviour. Collection still does not apply content.

## Goals / Non-Goals

**Goals:** Let directly requested local layers declare flexible, standards-based
answer constraints and explicit omission; collect missing values through native
cliclack or one strictly separate inline-or-file argument route; reuse valid
saved values; persist references and answers together without rewriting source.

**Non-Goals:** Rendering, templates, transitive question collection, remembered
skips, automatic default insertion, coercion, secret input, answer
replacement/reset, registry sources, per-question flags, executable validators,
or a general schema-driven widget framework.

## Decisions

### Use standard per-answer schemas with two optional aliases

`questions` is an optional map from non-blank identifiers to JSON Schema object
or boolean schemas. Each entry validates one answer independently. Object entries
may include root `optional: true`; omission or `optional: false` makes the
question required. Boolean schemas are required by default. A required answer
must be present and must not be the empty string. An optional question can remain
unanswered, but any provided value still validates. False, zero, null, empty
containers, and whitespace-only strings are not omission; their acceptance is
source-schema-controlled without trimming. A schema's `required` keyword keeps
its standard meaning for properties inside an object answer, not question
presence. `default` and `examples` remain annotations; neither supplies an answer
or silently prefills one.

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

### Make required answers non-empty and optional omission explicit

The user wants empty required text to request an answer, and empty optional text
to skip rather than save an empty string. Retain the existing schema map instead
of introducing question wrappers or a new form language. `optional` is
Hydragen presence metadata, not a third alias or JSON Schema's `required`
keyword. Validate its boolean shape through the maintained layer manifest
schema only at each object question's root. Nested schema keywords, property
names, and literal data named `optional` are not interpreted or rewritten.

Keep the source schema independently compiled at its existing resource base, so
local fragments and anchors retain their meaning. Define required-answer
empty-string rejection in a maintained standard schema definition and enforce
it through the shared validator API alongside source validation, not a separate
Rust acceptance predicate. This policy rejects only an answer that is itself
`""`, not empty strings inside a schema-valid array or object. The same checks
apply to saved, file, inline, prompted, enum-candidate, and final-plan values.
Exact API/type choices belong to implementation; typed setup failures must
remain distinct from editable answer rejection.

Optional raw-text, numeric-text, and JSON-text controls interpret exactly empty
Enter as omission before parsing. Whitespace is not trimmed into omission.
Explicit optional JSON `""`, supplied in a file, inline map, JSON-valued control,
or a typed enum choice, remains an intentional value if the source permits it.
Optional enum and boolean controls add a typed Skip action, initially selected;
Skip is separate from every JSON value, including a string labelled `Skip` and
boolean false. Required controls retain their existing native paths.

No answer key, null substitute, tombstone, remembered-skip record, or otherwise
unneeded empty answer group is written for a skip. Missing optionals do not
block automation. With no remembered skip, explicitly re-adding a source can
offer its unanswered optionals again. This known tradeoff avoids adding reset
or reconfiguration machinery. This decision replaces the earlier deferral of
optional questions, without selecting automatic defaults or future update rules.

### Keep the question experience consistent with init

Use init's existing `optional_input`, `metadata_input`, `collect_ready_input`,
and author/contact selectors in `src/interaction.rs` as the presentation
reference. Reuse small suitable helpers and the shared cliclack theme rather
than create an add-only interaction language or form framework. Preserve the
same control layout and wrapping, dim `(optional)` label, native required
in-place feedback, Skip row, dimmed italic `Skipped` for accepted omissions,
cancellation, and single completion on stderr. Keep useful layer/question
attribution within that style; no new visual treatment is needed.

For optional text rejection, give the applicable schema correction followed by
init's `or clear the field and press Enter to skip.` recovery. Avoid redundant
help beside every question. Init and add proceed from a concise operation introduction directly
to the first prompt, without generic instructions about Enter, required questions
or empty-text semantics. Actual use showed that even a short shared opening hint
adds noise before it is needed. Keep optional-field placeholders and useful
correction at the affected input; do not hide necessary safety warnings. This
applies the foundations' quiet-interaction principle, not a ban on contextual help.
Do not copy init metadata's non-blank rules or name defaults into dynamic input:
whitespace remains schema-controlled, optional JSON empty strings can be values,
and schema `default` stays an annotation rather than a prefill. Keep author
discovery and init's current selector defaults untouched. The approved initial
Skip choice is specific to optional dynamic enum/boolean controls.

Review actual init/add frames side by side, including required rejection,
optional entry/Skip/`Skipped`, cancellation, completion, and `NO_COLOR`.
Passing isolated snapshots alone does not establish the requested consistency.

### Introduce the operation without branding

Actual use showed that the logo, product name/version and uppercase operation
block add noise even in a guided session. Remove branded openings from all
commands, including basic-terminal and narrow-width fallbacks. Keep explicit
help and version output unchanged; product artwork remains available outside
the CLI. This supersedes the earlier full-branding policy rather than changing
the meaning of the icon.

Use one native cliclack informational log on stderr where the generic instruction
line used to appear, preceded by one blank line to separate the session from the
echoed shell command. Do not repeat this gap between prompts or introduce it for
compact results, errors, help or version. Init says `Initialise a layer`: its name is not chosen yet.
Add says `Add layer-a to layer-b`, using the verified destination and all explicit
requested source names after deduplication, in request order. Batch names are
comma-separated, for example `Add layer-a, layer-c to layer-b`. Do not include
unrequested existing dependencies or use directory names as layer names. This
sentence expresses the requested action, not a success claim: it also covers
re-adding a dependency to answer its questions. Keep completion's accurate
added/answer-only/no-op reporting separate.

Style names with neutral bold emphasis, escape display text, and keep ordinary
sentence text in the foreground. Native wrapping handles long introductions;
do not truncate names, add a banner or create custom terminal handling. Start
only after complete verification and only when missing questions require guided
input. Fully answered, questionless and `--answers` routes retain compact output
with no extra introduction. Prompts, validation, cancellation and single stderr
completion retain their established behaviour. New commands follow the same
no-branding principle; this does not add speculative commands.

### Put the question first and keep source context quiet

The user selected a question-first layout rather than the former single line
combining layer, identifier and title with a slash and em dash. Show the title as
the primary prompt, with lightweight `layer-name · question_id` context below.
Use dim regular-weight text for the entire context line, without filled badge
backgrounds or a different colour for every layer. Cyan remains the active-control
colour, not the layer's colour: using cyan for both made static source context
look like an active selection. An intermediate neutral-bold layer name separated
it from selection, but still competed with the bold question. The user's latest
refinement makes layer and ID equally secondary to the question. Keep the chosen
middle-dot separator instead of square brackets; plain output retains the same
readable text and separate row without relying on colour or weight. When
there is no distinct title, use the identifier as the prompt and omit its
duplicate identifier and separator, showing only the layer below. Keep the
optional annotation on the main prompt using init's existing styling.

This changes presentation, not metadata or answer values. Escape source text
before applying trusted styles. Keep a typed display context rather than
recovering layer/identifier/action information by parsing rendered labels. Use
supported cliclack theme/header hooks, retaining native input, navigation,
wrapping and cancellation handling. Plain/colour-disabled output keeps readable
source context without relying on colour. Preserve the hierarchy in active,
rejected and completed questions, with status styling still carrying its existing
meaning. Do not use em dashes in these dynamic prompt labels.

### Share offline compilation independently of prompt support

The maintained `schemas/layer-manifest.schema.json` defines question-map shape,
non-blank identifiers, object/boolean schema entries, root optional metadata,
answer-map shape, and the required-answer empty-string policy definition.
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
uses the same compiled source validator plus the shared required-answer policy
where applicable, whether saved, supplied, prompted, or checked in the final plan.
Prompt specialization never creates another acceptance grammar. For example, the
source schema `true` accepts any supported JSON value, but its required question
still rejects an empty-string answer; source schema `false` accepts none.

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
An invalid saved answer for a currently requested question, required or optional,
fails before prompts or staging; a file or inline map cannot replace or ignore it.
Preserve schema-valid extra saved question keys and unrequested groups without
interpreting or deleting them. Source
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
Reuse maintained strict JSON decoding, including duplicate decoded-key checks at
every depth. Validate
map shape through the maintained schema definitions, then each supplied
layer/question key against the verified explicit request set and each value
through its compiled question schema and applicable required-answer policy.
Reject extra keys, invalid values, and
conflicts. Equal saved/supplied values are harmless; unequal values fail with both
locations. Combine with valid saved values before checking every required
question's presence. Files remain read-only. Attribute inline decode/shape/key/
value/conflict failures to `--answers` and the relevant JSON pointer, not a
fabricated file path or a collected prompt answer. Do not echo the full raw
argument merely to label its source.

Supplying `--answers` always selects prompt-free execution, including in an
eligible terminal. Malformed input, invalid or conflicting values, and missing
required answers fail without cliclack fallback, guided opening, staging, or
writes. Absent optionals do not make the combined set incomplete. No
per-question flags, positional answers, environment shortcuts, or piped answers.

### Use a small native cliclack adapter, not a form engine

Without `--answers`, use shared eligibility: all standard streams are terminals, CI
disabled, and no `--non-interactive`. Source arguments do not disable questions.
If required answers are missing and input is ineligible, fail with layer/question
attribution and terminal/explicit-answer recovery. Missing optional answers do not
block unattended completion. When interaction is eligible, offer unanswered
optional questions as well as required ones; explicit `--answers` never prompts.

Choose only a small presentation specialization from the normalized top-level
schema, in this priority order:

1. A top-level `enum`: validate every candidate through the whole compiled source
   schema, required-answer policy where applicable, and resource limits. Present
   only admissible values in their declared order, with typed indices retaining
   original JSON values. Initially highlight the first required option or the
   distinct Skip action for an optional question; only acceptance supplies an
   answer or omission decision. Display strings readably and other values as JSON,
   never recover payloads from labels.
2. An unambiguous single top-level `type: string`: native text, keeping raw text
   without JSON parsing, trimming, or coercion. Required empty submission stays
   at the field with correction; optional empty Enter skips.
3. An unambiguous `type: boolean`: required questions use native confirm; no value
   exists until explicit acceptance. Optional booleans use a native choice control with typed true,
   false, and Skip actions rather than overloading false as skip/cancel.
4. An unambiguous `type: integer` or `type: number`: native text, parsed as one
   strict JSON value then checked with the compiled schema, never a bespoke
   numeric grammar. Optional empty Enter skips before parsing.
5. Everything else, including object/array/union schemas, boolean schemas, and
   constraints expressed through composition or references without a clear
   top-level specialization: native JSON text input with strict parse and schema
   validation. Optional empty Enter skips before parsing; explicit JSON `""`
   remains a value, subject to schema validation.

For every text control, required empty Enter receives in-place required-field
feedback before parsing; it is not a JSON syntax error or permission to skip.
Specialized values still pass the same source and required-presence checks.
Fail before prompts for a required literal `false` schema or required enum with
no admissible candidates. An optional enum with no admissible candidates offers
Skip only, not an unanswerable error or retry loop. This never suppresses malformed
definitions, setup/reference failures, or resource/evaluation failures, including
failures during candidate filtering. Do not attempt general schema satisfiability
analysis. Ordinary parse/constraint rejections remain editable; processing failures
are fatal. No arbitrary nested widgets, inferred defaults, or final confirmation.

Display layer name and stable question ID, plus `title` when usable (otherwise
the ID), with useful `description` context. Do not require title for validity.
Escape all external text at the display boundary, including labels, completed
answers, and validator causes; retain original values for validation/storage.
Use native wrapping/scrolling and supported shared theme/session hooks. Remove
the session-wide quoted empty-string instruction. Label optional prompts locally
and explain clear-and-Enter for text omission; required rejection gives
field-specific correction, not skip guidance.

Collect missing questions in one guided session with a single session opening;
guided completion/errors use stderr and no duplicate stdout success. No missing
questions means no guided frame or opening. Escape/Ctrl-C yields one nonzero
no-files-changed cancellation report; unexpected prompt/EOF/I/O failures stay
operational errors. Never reopen terminals or let workers read input.

### Insert references and arbitrary answer values in one atomic update

Keep new values and optional omission decisions in memory until all required
answers are valid and eligible collection is complete. Extend the existing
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
answers can produce answer-only updates. Skipping missing optionals does not
count as saving answers or force staging; existing references with no accepted
new values remain a no-op, even after a guided session. A new reference with all
optionals skipped is a reference-only update.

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

For the approved optionality follow-up, preserve completed groups 1–7 and their
verification as historical evidence, and track pending work in group 8. Review
this reconciled contract before backend work, then review the shared presence,
planning, and typed API before CLI implementation. Native controls, focused
captured/PTY coverage, documentation, and final admitted validation/review follow.
Do not describe optionality as delivered until those implementation gates pass.
No new external-demo edits or broader validate work are part of this follow-up.

The following sequence records the original increment's plan:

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

Transitive aggregation, remembered skips, automatic defaults, explicit ordering,
secret handling, reconfiguration/migrations, rendering semantics, and richer
presentation remain separate work. This increment does not settle them.
