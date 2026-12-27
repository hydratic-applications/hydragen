## ADDED Requirements

### Requirement: Compile standard question schemas with only two authoring aliases

Each question MUST use an object or boolean JSON Schema, compiled as an
independent Draft 2020-12 resource with the existing `jsonschema` 0.59 library,
standard meta-validation, and shared offline configuration including format
assertions. An omitted dialect MUST mean Draft 2020-12; an incompatible declared
dialect MUST fail. Acyclic fragment-only references within a question MUST work
under the bounded support profile below;
references requiring another question, layer manifest, network, or filesystem
resource MUST fail without retrieval. No JavaScript or custom validator engine
MUST be introduced. Schema-definition failures MUST retain source/question
locations and remain distinct from bundled-validator setup failures.

Hydragen MUST recognize exactly two optional aliases at actual schema objects:
`prompt` for `title` and `choices` for `enum`. Canonical schemas MUST work without
aliases. Normalization MUST occur only on an in-memory copy, before
meta-validation/compilation. Equal decoded alias/canonical pairs MUST be harmless;
unequal pairs MUST fail with both locations. Normalization MUST recurse only
through the root; map values in `$defs`, `definitions`, `properties`,
`patternProperties`, and `dependentSchemas`; elements of `allOf`, `anyOf`,
`oneOf`, and `prefixItems`; and schemas under `additionalProperties`,
`unevaluatedProperties`, `propertyNames`, `items`, `contains`, `unevaluatedItems`,
`not`, `if`, `then`, `else`, and `contentSchema`. Traversal MUST NOT enable legacy
keyword semantics. Property-name
dictionaries MUST keep their keys; `enum`, `const`, `default`, `examples`,
`required`, and arbitrary extension data MUST NOT be recursively rewritten.
Source bytes and decoded authored documents MUST remain unchanged.

Question schema validity MUST be independent of prompt specialization. Saved,
file-supplied, inline, prompted, and final-plan answers MUST all use the same
compiled question validators and maintained required-answer policy, not separate
acceptance grammars. Standard constraints
including object `required`, composition, numeric/string rules, enum, and local
references MUST retain their meanings. `default` and `examples` MUST remain
annotations, not answer insertion or coercion instructions.

#### Scenario: Minimal aliases and canonical schemas agree

- **WHEN** one question uses `prompt`/`choices` and an equivalent question uses `title`/`enum`
- **THEN** both compile to the same validation and presentation meaning
- **AND** enum members can be any supported JSON values, not only non-blank strings
- **AND** source schemas are neither rewritten nor required to include `type` or `title`

#### Scenario: Alias and canonical spellings coexist

- **WHEN** an actual schema object contains an alias and its canonical keyword
- **THEN** equal decoded values are accepted and unequal values fail with both authored paths
- **AND** the original layer manifest remains unchanged

#### Scenario: Normalization follows schema positions rather than arbitrary objects

- **WHEN** schemas occur inside `$defs`, `properties`, `patternProperties`, `dependentSchemas`, schema-valued keywords, or schema arrays such as `allOf` and `prefixItems`
- **THEN** aliases in those schema objects normalize before compilation, including schemas reached through a local reference
- **AND** property dictionary keys named `prompt` or `choices` remain unchanged
- **AND** similarly named keys inside enum/const/default/examples payloads, required-property names, or unknown extension data remain literal data

#### Scenario: Standard meta-validation rejects invalid keyword content

- **WHEN** a question has an invalid standard keyword shape, such as numeric `type`, non-array `enum`, or non-array object `required`, including invalid values supplied through an alias
- **THEN** shared definition validation fails before prompts or staging with the source question and useful authored path
- **AND** no custom choice grammar or prompt support check substitutes for meta-validation

#### Scenario: Local definitions work offline

- **WHEN** a question refers to its own `$defs` or local anchor
- **THEN** the compiled validator resolves it within that question without external access
- **AND** every answer route enforces the same referenced constraints

#### Scenario: External references and incompatible dialects do not retrieve resources

- **WHEN** a question requires an unavailable HTTP, file, relative-file, cross-question, or layer-manifest reference, or declares an incompatible dialect
- **THEN** validation fails with an attributed definition error before prompting or staging
- **AND** no network/filesystem schema retrieval, dialect download, or alternate engine is attempted

#### Scenario: Standard schemas need not match a specialized prompt

- **WHEN** a question uses object/array constraints, a union, composition, references, or a boolean schema
- **THEN** it is validated as a standard schema independently of available widgets
- **AND** source schema `true` accepts any supported JSON answer and `false` rejects every answer, with required empty-string rejection enforced separately

### Requirement: Bound the supported schema resource and validation workload

Each question MUST be one schema resource. A root `$id` and standard local
anchors MUST be permitted; nested `$id` MUST be refused explicitly in this
initial profile. `$ref` and `$dynamicRef` MUST be fragment-only, resolve within
that question, and target recognized schema positions from the normalization
traversal, not literal data or unknown extension payloads. Recursive reference
graphs, including non-progressing cycles, MUST be refused before compilation;
acyclic references MUST remain supported. Both offline configuration and a
deny-retrieval registry MUST be used, permitting only registered/intrinsic
resources without network or filesystem retrieval.

Operational maxima MUST be 256 KiB of compact UTF-8 JSON per canonical schema,
JSON tree depth 32 with root at one, 2,048 JSON value nodes including literal
schema data, and 4,096 expanded schema-position traversal nodes through acyclic
references. Repeated reference visits MUST count toward the expansion limit
without unbounded materialization.
Each answer MUST be at most 64 KiB of compact UTF-8 JSON, depth 64 with root at
one, and 4,096 JSON value nodes counting scalar, array, and object values.
The library regex backtracking limit MUST be 10,000. Schema/answer bounds MUST
be checked before expensive compilation/validation; evaluation-limit failures
MUST be explicit, never treated as a valid answer or missing suggestion.

These MUST be reported as source/answer-attributed support or resource refusals,
not claims that supported JSON Schema semantics changed. Refusals MUST identify
the applicable limit/location without truncating, coercing, skipping constraints,
or promising a cancellable wall-clock timeout. All answer routes MUST share
these limits and the same compiled validators.

#### Scenario: Root identity and acyclic local references are allowed

- **WHEN** a question has a valid root `$id` and fragment-only `$ref` or `$dynamicRef` resolving to a recognized local schema or anchor without a cycle
- **THEN** it compiles offline within the profile and validates answers through the standard library

#### Scenario: Nested resources and non-schema targets are refused

- **WHEN** a schema introduces nested `$id`, a non-fragment reference, or a pointer/anchor targeting enum/default/example/extension data rather than a recognized schema position
- **THEN** add reports the precise unsupported definition before prompts, staging, or writes
- **AND** no resource retrieval or reinterpretation of literal data occurs

#### Scenario: Recursive reference graphs fail explicitly

- **WHEN** direct, mutual, structural recursive, dynamic, or non-progressing reference edges form a cycle
- **THEN** preparation refuses the initial unsupported reference graph before compilation or prompts
- **AND** it does not call the schema invalid solely because JSON Schema supports recursion or silently ignore the reference

#### Scenario: Resource boundaries are enforced on every route

- **WHEN** canonical schema size/depth/node/expanded-reference counts or answer size/depth/node counts reach their limit or exceed it
- **THEN** exact-boundary inputs remain eligible for normal validation and over-limit inputs receive attributed resource refusals
- **AND** saved values, files, prompts, enum candidate filtering, and final-plan checks cannot bypass those bounds

#### Scenario: Regex evaluation exceeds the configured library limit

- **WHEN** the standard validator reaches its 10,000 regex backtracking limit
- **THEN** add reports the library evaluation/resource failure rather than accepting the value or weakening the pattern
- **AND** no unresolved answer is staged or persisted

### Requirement: Freeze questions only from verified explicit direct requests

Add MUST complete current-layer, existing-direct-dependency, and entire requested
batch verification before any question or guided opening. Requested source
documents, compiled schemas, and verified identities MUST be retained and frozen,
not reread during interaction. Only explicitly requested direct local sources
MUST supply questions, including harmless repeats of existing dependencies.
Repeated source identities MUST be deduplicated in first-appearance argument
order. Question identifiers MUST use lexical `BTreeMap` order; enum options MUST
retain authored order.

Identity MUST be the verified layer name plus exact question identifier, never a
path basename or displayed label. Existing but unrequested dependencies remain
verification prerequisites, not questionnaires. Add MUST NOT collect the current
layer's own questions or follow targets' dependencies for transitive questions.
It MUST NOT fetch, copy, render, template, capture contributions, or apply content.

#### Scenario: The whole batch precedes the first question

- **WHEN** an early source has missing answers but a later source or existing direct dependency fails verification
- **THEN** add reports failures before any guided opening or question
- **AND** it creates no staging file and saves no dependency or answer

#### Scenario: Ordering and deduplication are deterministic

- **WHEN** sources are requested as B, A, and an alias of B, and B authors question keys `zebra` then `alpha`
- **THEN** B is visited once before A, with questions `alpha` then `zebra`
- **AND** choice order and JSON payload identity remain unchanged

#### Scenario: Only requested direct sources supply questions

- **WHEN** requested A depends on C and the current layer also has unrequested dependency B
- **THEN** only A's missing answers are collected, not B's, C's, or the current layer's own questions
- **AND** B still receives established direct verification while C is not traversed

#### Scenario: Source edits do not change an active questionnaire

- **WHEN** source definitions change on disk after preparation
- **THEN** this invocation uses its frozen loaded schemas and choices without rereading or reordering them
- **AND** it does not infer a merge or migration

### Requirement: Reuse saved values with default-required and explicit optional presence

For every defined question on a requested source, add MUST reuse a saved value
under its verified name and exact question ID if it passes that question's
compiled schema and applicable required-answer policy. Answers MUST be JSON
values, not string-only metadata. Required questions MUST have a present answer
that is not the empty string after combining saved and supplied values. Root
`optional: true` MUST permit an absent answer; omitted or false metadata and
boolean question schemas MUST mean required. Every provided optional value MUST
still validate. False, zero, null, whitespace-only strings, and empty containers
MUST NOT count as omission or be normalised. An explicit optional `""` MUST
remain a value if the source permits it, unlike an empty optional text submission.
Required empty-string rejection MUST use the maintained standard schema
definition/shared API specified for layer manifests, not a new Rust grammar.

Automatic default insertion remains deferred. Standard `required` inside an
object answer schema MUST govern that answer's properties, not question presence.
Only question-root optional metadata MUST control omission; nested and literal
`optional` content MUST NOT be interpreted or rewritten.

An invalid saved value for a currently defined requested question MUST fail
before prompts, staging, or writes, including an optional question's invalid
value or a required empty string, even when file/inline input supplies a valid
value. Saved answers for newly requested dependencies MUST be eligible for reuse.
Extra schema-valid saved question keys and unrequested groups MUST be preserved
without relationship interpretation, deletion, or migration. This tolerance
MUST NOT permit invalid known map shapes or relax supplied-file key checks.

#### Scenario: Falsy and explicit optional empty values remain answers

- **WHEN** saved answers include source-valid false, zero, null, whitespace-only strings, empty containers, or an explicitly optional empty string
- **THEN** add reuses each as present without prompting or inserting a default

#### Scenario: Required empty strings fail on every route

- **WHEN** a required question receives an empty string from saved data, file input, inline input, a prompt, or a final plan even though its source schema permits it
- **THEN** shared maintained-schema presence validation rejects it with question and input attribution
- **AND** saved/explicit failures stop before writes while guided entry stays at the field for correction

#### Scenario: Missing optionals do not make automation incomplete

- **WHEN** saved and explicit values satisfy every required question but leave optional questions absent in CI, redirected execution, non-interactive mode, or file/inline input
- **THEN** combined completeness succeeds without optional follow-up prompts or invented values
- **AND** provided optional values still receive full validation and conflict checks

#### Scenario: Invalid saved optionals are not silently omitted

- **WHEN** a requested optional question has an invalid saved answer
- **THEN** add fails before prompts or staging rather than treating it as an unanswered optional
- **AND** supplying a valid file/inline alternative cannot ignore or replace the invalid saved value

#### Scenario: Annotations do not complete missing answers

- **WHEN** a missing question has `default` or `examples` annotations
- **THEN** it remains unanswered until supplied or explicitly accepted through input
- **AND** an ineligible interaction route fails for a required question or permits optional absence, never silently inserting an annotation

#### Scenario: Nested required retains its standard meaning

- **WHEN** a question schema requires object property `host`
- **THEN** the question requires an answer unless its root has `optional: true`
- **AND** any provided object must contain `host`, even for an optional question

#### Scenario: Invalid saved current values cannot be replaced by add

- **WHEN** a saved answer fails its currently requested question schema
- **THEN** add identifies the saved value location and source constraint before prompting
- **AND** a valid file alternative does not override it or permit staging/writes

#### Scenario: Saved extras and pre-recorded values are preserved

- **WHEN** schema-valid saved data contains extra question keys, unrequested groups, or valid answers for a newly requested layer
- **THEN** extras remain untouched and relevant valid answers are reused
- **AND** source evolution is not treated as a cleanup or replacement instruction

### Requirement: Keep the generic explicit-answer route entirely prompt-free

Add MUST accept a long-only add-scoped `--answers <VALUE>` supplying a strict
JSON dependency-name to question/value map inline or through a file, without an
`answers` wrapper. For a lossless UTF-8 argument whose first character after JSON
whitespace (space, tab, carriage return, line feed) is `{`, the original argument
MUST be decoded as inline strict JSON. All other arguments, including non-UTF-8
native arguments, MUST be treated as unchanged native file paths. Classification
MUST NOT depend on filesystem existence or discard path whitespace.
Malformed inline JSON MUST NOT fall back to a file read or guided input.
Paths beginning with `{` MUST remain expressible through `./` or an absolute path.
The top-level answer map MUST be an object; arrays remain supported as individual
answers, not as a second top-level inline form.

Relative file paths MUST use invocation cwd, not the declaring layer manifest
directory used for dependency references. Clap help/version/usage MUST precede
argument interpretation and file reads. Files MUST remain read-only.

Use maintained strict JSON decoding, rejecting duplicate decoded keys at every
depth before values are discarded, including objects inside answer payloads.
Comments, trailing commas, JSON5 syntax, multiple values, empty input, malformed
syntax, and invalid UTF-8 MUST fail. Validate outer/group/key shapes through the
maintained layer manifest definitions; answer values MUST use the same compiled
source schemas as other routes. Every supplied layer key MUST match an explicit
verified request and every question key a currently defined question. Extra
supplied keys MUST fail, including unrequested existing layers and stale saved
question IDs.

Equal saved and supplied JSON values MUST be harmless; unequal values MUST fail
with both locations and MUST NOT overwrite saved answers. Combine valid values
before checking completeness. Supplying the option MUST prohibit all questions,
guided frames, and branded openings in every environment. Read, decode, shape,
key, value, conflict, or completeness failures MUST exit nonzero without prompt
fallback, staging, or writes, even in an otherwise eligible terminal.
Per-question flags, positional/environment answers, and piped-answer parsing
MUST NOT be added.

Inline input MUST use the same strict decoder, maintained map definitions,
membership checks, frozen validators, resource limits, saved-answer conflict
checks, completeness, atomic update and no-op rules as file input. Its diagnostics
MUST identify `--answers` and useful pointers without inventing a file path,
claiming guided collection or unnecessarily echoing the complete argument.

#### Scenario: Inline objects reuse typed validation and saved answers

- **WHEN** `--answers` supplies an object, with optional surrounding JSON whitespace, containing typed values including nested arrays
- **THEN** add combines it with valid saved answers and uses the existing validation and combined persistence
- **AND** no temporary input file, prompt, guided opening or second option is required

#### Scenario: Malformed inline objects never become paths

- **WHEN** an argument starts with `{` after JSON whitespace but contains malformed or duplicate-key JSON, including when a same-spelled file exists
- **THEN** add reports the inline decoder failure attributed to `--answers`
- **AND** it does not read that file, prompt, stage or write

#### Scenario: Inline relationship and completeness failures remain prompt-free

- **WHEN** inline answers have invalid groups, unknown keys, invalid values, conflicts or missing required answers
- **THEN** add reports the attributed inline failure without prompts or writes, including in an otherwise eligible terminal

#### Scenario: Literal brace-prefixed and native paths remain available

- **WHEN** a path beginning with `{` is supplied with `./` or an absolute prefix, or another native file path is supplied
- **THEN** add reads that original path from the invocation directory without trimming or sanitising it
- **AND** non-object tokens such as `[]`, `null`, and `false` remain paths rather than new inline input forms

#### Scenario: A complete file in an eligible terminal never enters cliclack

- **WHEN** valid explicit sources and a complete valid answer file are supplied with terminal streams and CI disabled
- **THEN** add performs the verified combined update with compact completion only
- **AND** no prompt, guided frame, or branded opening appears

#### Scenario: A partial file is complete after combination

- **WHEN** saved answers supply some required values and the file supplies the rest
- **THEN** the combined valid set completes add without prompting
- **AND** equal supplied/saved values add no insertion

#### Scenario: Incomplete files cannot fall back to prompts

- **WHEN** a valid file, including `{}`, still leaves required answers missing after combination in an eligible terminal
- **THEN** add reports the missing layer/question keys and fails without cliclack, staging, or writes

#### Scenario: Strict JSON syntax failures do not fall back

- **WHEN** an eligible-terminal file contains malformed syntax, comments, trailing commas, JSON5 forms, multiple top-level values, empty input, or invalid UTF-8
- **THEN** add reports the useful file/decoder cause without prompts, staging, or writes

#### Scenario: Duplicate decoded keys are rejected at every depth

- **WHEN** a file repeats a layer, question, or nested answer-object key, including a JSON-escaped equivalent spelling
- **THEN** decoding rejects the duplicate rather than retaining first or last value
- **AND** an eligible terminal receives no fallback question, staging, or writes

#### Scenario: Wrong map shape is rejected without narrowing answer types

- **WHEN** the file root is a scalar, array, or null, a group is non-object, a layer key is invalid, or a question identifier is blank
- **THEN** shared map validation rejects the affected location without prompts or writes
- **AND** a correctly nested array, object, null, empty string, number, or boolean remains a possible answer subject to its question schema and required-answer policy

#### Scenario: Extra supplied layer and question keys fail

- **WHEN** a file contains an unknown/unrequested layer, an `answers` wrapper, or an undefined question key, even one preserved in saved data
- **THEN** add identifies the unused supplied key rather than ignoring it
- **AND** it creates no prompt, staging file, or update even if required answers are otherwise complete

#### Scenario: Schema-invalid values and conflicts fail without prompts

- **WHEN** a supplied value fails its compiled question schema, including an invalid enum value, or differs from an existing valid saved value
- **THEN** add reports the answer/source constraint or both conflicting locations
- **AND** an eligible terminal receives no replacement prompt, staging, overwrite, or write

#### Scenario: An unreadable file fails at its input location

- **WHEN** the supplied file cannot be read
- **THEN** add reports its path and cause without starting cliclack or modifying it or any layer manifest

#### Scenario: File and dependency paths have distinct bases

- **WHEN** invocation is `/work/app/src`, the current layer manifest is `/work/app/layer.yaml`, source is `../shared`, and answer file is `answers.json`
- **THEN** source resolution uses `/work/app` and file resolution uses `/work/app/src`
- **AND** accepted path spellings remain unchanged

### Requirement: Keep collection in memory until one validated atomic update

New answers and optional omission decisions MUST remain in memory during
collection. After all required answers and every provided optional answer validate
and eligible collection is complete, add MUST prepare insertion-only reference
and answer additions, validate the complete candidate, prove intended decoded
changes, and commit both
through one existing atomic replacement. It MUST NOT stage while prompting or
write references and answers separately. A format-unrepresentable value, including
TOML null at any depth, MUST cause a specific answer/format refusal before staging,
not conversion, omission, stringification, or automatic format change.

Escape/Ctrl-C MUST cancel the whole collection with nonzero exit, one
no-files-changed cancellation report, no success, and no staging or update.
Unexpected EOF, prompt I/O, and interrupted I/O MUST retain distinct failure
causes. Already-declared dependencies with missing answers MUST support
answer-only updates. Only an operation with neither reference nor answer
additions MUST count as a no-op. Post-replacement completion failures MUST retain
already-updated state, not cancellation or no changes.

Skipping an optional MUST NOT insert an answer key, sentinel, null substitute,
remembered-skip record, or otherwise unneeded empty answer group/root. It MUST NOT
count as an answer insertion or force staging. An optional left unanswered MAY
be offered again when that source is explicitly re-added; no remembered-skip or
reset workflow is introduced. Definition/setup/reference/resource/evaluation
failures MUST remain fatal rather than be converted into optional omissions.

#### Scenario: Skip-only repetition is a true no-op

- **WHEN** requested references and required answers already exist, no new values are provided, and missing optionals are skipped in guided input or omitted in unattended input
- **THEN** no answer or skip record is inserted and editing/staging are bypassed
- **AND** existing bytes/metadata remain unchanged and feedback reports no changes, not answers saved

#### Scenario: New dependency with only optional omissions

- **WHEN** a new source has no unanswered required questions and its optionals are omitted or skipped
- **THEN** the reference can be added through one reference-only update
- **AND** no answers root/group is created solely to record those skips

#### Scenario: Optional skip is not remembered

- **WHEN** a source with previously skipped unanswered optionals is explicitly re-added in eligible guided mode
- **THEN** those questions may be offered again, without a new skip/reset command or stored marker

#### Scenario: Cancel after several accepted answers

- **WHEN** a user accepts answers and skips optionals, including for an earlier layer, then presses Escape or Ctrl-C at a later question
- **THEN** all new references and answers are discarded with one cancellation/no-change report and nonzero exit
- **AND** original bytes/permissions remain unchanged, no staging file exists, and stdout has no success

#### Scenario: Input failure after progress is not cancellation

- **WHEN** a prompt fails unexpectedly after some accepted answers
- **THEN** the actual failure is reported and no answer or dependency is staged or persisted

#### Scenario: Answers-only and true no-op outcomes differ

- **WHEN** requested sources are already declared but new answers are accepted
- **THEN** one answer-only update occurs and feedback reports saved answers, not no changes
- **WHEN** all requested references and valid answers were already present
- **THEN** editing/staging are bypassed and bytes, metadata, and reference spelling remain unchanged

#### Scenario: The selected format cannot represent a valid answer

- **WHEN** a schema-valid answer contains null at any depth and the destination is TOML
- **THEN** add identifies the answer and TOML limitation before staging and leaves the original unchanged
- **AND** it does not stringify null, drop the key, convert formats, or report successful collection as persistence

#### Scenario: Combined replacement or subsequent reporting

- **WHEN** valid reference and answer additions are committed
- **THEN** one replacement exposes the complete candidate, never an intermediate dependency-only or answer-only state
- **AND** an error returned by subsequent fallible completion reporting retains the already-updated state and delivery cause without rollback
