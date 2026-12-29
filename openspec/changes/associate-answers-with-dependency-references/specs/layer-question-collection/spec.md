## MODIFIED Requirements

### Requirement: Freeze questions only from verified explicit direct requests

Add MUST complete current-layer, existing-direct-dependency, and entire requested
batch verification before any question or guided opening. Requested source
documents, compiled schemas, verified identities, and effective answer keys MUST
be retained and frozen, not reread during interaction. Only explicitly requested
direct local sources MUST supply questions, including harmless repeats. Repeated
source identities MUST be deduplicated in first-appearance argument order.
Question identifiers MUST use lexical `BTreeMap` order; enum options MUST retain
authored order.

Answer identity MUST be the effective declaration-derived answer key plus exact
question identifier, never a path basename or displayed label. Declared names
MUST remain available separately for human-facing context. Alias re-add MUST use
the retained stored reference's key, and new aliases MUST use the first retained
reference. Existing unrequested dependencies remain verification prerequisites,
not questionnaires. Add MUST NOT collect the current layer's own questions or
transitive questions, fetch, copy, render, template, capture, or apply content.

#### Scenario: The whole batch precedes the first question

- **WHEN** an early source needs answers but a later source or existing dependency fails verification
- **THEN** add fails before a guided opening or question
- **AND** creates no staging file and saves no dependency or answer

#### Scenario: Ordering and deduplication are deterministic

- **WHEN** sources are B, A, and an alias of B, and B authors `zebra` then `alpha`
- **THEN** B is visited once before A with questions `alpha` then `zebra`
- **AND** enum order and answer payloads remain unchanged

#### Scenario: Only requested direct sources supply questions

- **WHEN** requested A depends on C and the consumer has unrequested B
- **THEN** only A's missing answers are collected
- **AND** B receives direct verification while C is not traversed

#### Scenario: Source edits do not change an active questionnaire

- **WHEN** source definitions change after preparation
- **THEN** the invocation uses frozen schemas, keys, and choices without rereading or reordering
- **AND** does not infer a merge or migration

### Requirement: Reuse saved values with default-required and explicit optional presence

For every defined question on a requested source, add MUST reuse a saved value
under its effective declaration-derived key and exact question ID if it passes
the compiled schema and applicable required-answer policy. Answers MUST be JSON
values, not string-only metadata. Required questions MUST have a present answer
other than the empty string after combining saved and supplied values. Root
`optional: true` MUST permit absence; omitted/false metadata and boolean question
schemas MUST mean required. Every provided optional value MUST validate. False,
zero, null, whitespace-only strings, and empty containers MUST NOT be omission or
normalized. Explicit optional `""` MUST remain a value if allowed, unlike empty
optional text submission. Required empty-string rejection MUST use the maintained
standard definition/shared API, not a new Rust grammar.

Automatic defaults remain deferred. Standard object `required` governs an answer's
properties, not question presence. Only question-root optional metadata controls
omission; nested/literal optional data MUST NOT be interpreted or rewritten.

Invalid saved values for currently requested questions MUST fail before prompts,
staging, or writes, including invalid optional values and required empty strings,
even if supplied input provides valid replacements. Valid pre-recorded values
MUST remain reusable when their declaration is already present and explicitly
requested. Extra saved question keys and unrequested associated groups MUST remain
unchanged; orphan groups MUST fail the shared document-local association check.
This MUST NOT relax known shape constraints or supplied-input membership checks.

#### Scenario: Falsy and explicit optional empty values remain answers

- **WHEN** associated saved answers contain source-valid false, zero, null, whitespace, empty containers, or an explicitly optional empty string
- **THEN** add reuses each as present without prompts or default insertion

#### Scenario: Required empty strings fail on every route

- **WHEN** a required question receives an empty string from saved/file/inline/prompted/final-plan input
- **THEN** shared presence validation rejects it with question/input attribution
- **AND** saved/explicit failures stop writes while guided input stays at the field

#### Scenario: Missing optionals do not make automation incomplete

- **WHEN** combined saved/explicit values satisfy required questions but omit optionals in an unattended or explicit-answer route
- **THEN** completeness succeeds without optional follow-up questions or invented values
- **AND** provided optional values still receive validation/conflict checks

#### Scenario: Invalid saved optionals are not silently omitted

- **WHEN** a requested optional question has an invalid saved value
- **THEN** add fails before prompts/staging rather than treating it as unanswered
- **AND** a valid explicit alternative cannot replace or bypass that failure

#### Scenario: Annotations do not complete missing answers

- **WHEN** a missing question has default/example annotations
- **THEN** it remains unanswered until supplied or accepted through input
- **AND** unattended execution fails for missing required values or permits optional absence without annotation insertion

#### Scenario: Nested required retains standard meaning

- **WHEN** a schema requires object property `host`
- **THEN** the question requires an answer unless its root is optional
- **AND** any supplied object must contain `host`, including optional answers

#### Scenario: Invalid saved current values cannot be replaced by add

- **WHEN** a saved value fails a currently requested question schema
- **THEN** add identifies its saved location and source constraint before prompting
- **AND** a valid file alternative does not permit overwrite or staging

#### Scenario: Associated saved extras and pre-recorded values are preserved

- **WHEN** saved data has extra question IDs or unrequested groups that associate with existing declarations
- **THEN** extras remain untouched and requested valid values are reused
- **AND** source evolution does not trigger cleanup, replacement, or migration

### Requirement: Keep the generic explicit-answer route entirely prompt-free

Add MUST accept long-only add-scoped `--answers <VALUE>` with a strict JSON
answer-key to question/value map inline or in a file, without an `answers` wrapper.
For lossless UTF-8 arguments, a leading `{` after JSON whitespace (space, tab,
carriage return, line feed) MUST select inline decoding of the unchanged argument.
Everything else, including non-UTF-8 native paths, MUST be an unchanged file path.
Classification MUST NOT depend on existence or discard whitespace. Malformed
inline JSON MUST NOT fall back to a file or prompt. Literal brace-prefixed paths
MUST remain expressible using `./` or an absolute prefix. Top-level input MUST be
an object; arrays remain individual answers, not another inline route.

Answer-file relative paths MUST use invocation cwd, unlike dependency paths.
Clap help/version/usage MUST precede interpretation and file reads. Input files
MUST remain read-only. Strict decoding MUST reject duplicate keys at every depth,
including nested answer payloads, before losing values. Comments, trailing commas,
JSON5, multiple values, empty/malformed input, and invalid UTF-8 MUST fail.

Outer/group/key shapes MUST use maintained definitions. Every supplied answer key
MUST match an effective explicitly requested declaration-derived key, and each
question key MUST be currently defined. Extra supplied keys MUST fail, including
unrequested existing dependencies, alias spellings other than the retained key,
and stale question IDs. Values MUST use the same frozen schemas as other routes.

Equal saved/supplied values MUST be harmless; differing values MUST fail with
both locations and no overwrite. Valid values MUST combine before completeness
checks. The option MUST prohibit questions, guided frames, and branded openings
in all environments. Read/decode/shape/key/value/conflict/completeness failures
MUST exit nonzero without fallback, staging, or writes. No per-question flags,
positional/environment answers, or piped-answer parsing MUST be added.

Inline input MUST share file input's strict decoder, maintained definitions,
membership checks, frozen validators, resource limits, conflicts, completeness,
atomic updates, and no-op rules. Diagnostics MUST identify inline `--answers`
and useful pointers without inventing file paths, claiming guided collection,
or unnecessarily echoing the complete argument.

#### Scenario: Inline objects reuse typed validation and saved answers

- **WHEN** inline input has optional surrounding JSON whitespace and typed nested values under effective requested keys
- **THEN** add combines saved/supplied values through shared validation/persistence
- **AND** creates no temporary input file, prompt, or guided opening

#### Scenario: Malformed inline objects never become paths

- **WHEN** brace-selected input is malformed or has duplicate keys even if a same-spelled file exists
- **THEN** add reports the inline decoder failure without reading that file, prompting, staging, or writing

#### Scenario: Inline relationship and completeness failures remain prompt-free

- **WHEN** inline answers have bad groups, unknown keys, invalid values, conflicts, or missing required answers
- **THEN** add fails without prompts or writes even in an eligible terminal

#### Scenario: Literal brace-prefixed and native paths remain available

- **WHEN** brace-prefixed paths use `./`/absolute prefixes, or other native paths are supplied
- **THEN** add reads the original path without trimming or sanitizing
- **AND** `[]`, `null`, and `false` remain paths rather than new inline forms

#### Scenario: A complete file in a terminal never enters cliclack

- **WHEN** explicit sources and a complete valid answer file are supplied in an eligible terminal
- **THEN** add performs a compact combined update without prompts, frames, or branding

#### Scenario: A partial file is complete after combination

- **WHEN** saved answers provide some required values and the file provides the rest under effective keys
- **THEN** valid combined values complete add without prompts
- **AND** equal saved/supplied values do not add insertions

#### Scenario: Incomplete files cannot fall back to prompts

- **WHEN** a valid file including `{}` leaves required values missing
- **THEN** add reports missing answer/question keys without cliclack, staging, or writes

#### Scenario: Strict JSON syntax failures do not fall back

- **WHEN** a file contains malformed JSON, comments, trailing commas, JSON5, multiple values, empty input, or invalid UTF-8
- **THEN** add reports the file/decoder cause without prompting, staging, or writing

#### Scenario: Duplicate decoded keys fail at every depth

- **WHEN** file input repeats an answer, question, or nested object key, including equivalent escaped spellings
- **THEN** decoding rejects it instead of retaining first/last values
- **AND** there is no fallback prompt or update

#### Scenario: Wrong shape does not narrow answer types

- **WHEN** file input has non-object root/groups, invalid answer-key syntax, or blank question IDs
- **THEN** maintained definitions reject the affected location without prompts/writes
- **AND** valid nested JSON types remain potential answers subject to source/presence constraints

#### Scenario: Extra supplied keys fail

- **WHEN** input includes an unknown/unrequested key, an `answers` wrapper, or an undefined question ID
- **THEN** add identifies the unused key rather than ignoring it
- **AND** does not prompt, stage, or write even if required answers are complete

#### Scenario: Schema failures and conflicts remain prompt-free

- **WHEN** supplied values fail frozen schemas or differ from saved valid values
- **THEN** add reports source constraints or both conflicting locations
- **AND** does not prompt for replacements, stage, overwrite, or write

#### Scenario: Unreadable file identifies its input location

- **WHEN** an answer file cannot be read
- **THEN** add reports its path/cause without cliclack or file mutation

#### Scenario: File and dependency paths have distinct bases

- **WHEN** invocation is `/work/app/src`, current layer manifest is `/work/app/layer.yaml`, source is `../shared`, and answer file is `answers.json`
- **THEN** source paths resolve from `/work/app` and the answer file from `/work/app/src`
- **AND** accepted spelling remains unchanged and the answer key is the effective stored source reference
