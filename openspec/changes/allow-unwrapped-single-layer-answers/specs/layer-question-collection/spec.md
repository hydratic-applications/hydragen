## MODIFIED Requirements

### Requirement: Keep the generic explicit-answer route entirely prompt-free

Add MUST accept a long-only add-scoped `--answers <VALUE>` supplying strict JSON
inline or through a file, without a special `answers` wrapper. A dependency-name
to question/value map MUST remain accepted for any number of explicit verified
requests. Exactly one effective requested layer MUST also permit a direct
question/value object under the single-layer interpretation requirement below.
For a lossless UTF-8 argument whose first character after JSON whitespace
(space, tab, carriage return, line feed) is `{`, the original argument MUST be
decoded as inline strict JSON. All other arguments, including non-UTF-8 native
arguments, MUST be treated as unchanged native file paths. Classification MUST
NOT depend on filesystem existence or discard path whitespace.
Malformed inline JSON MUST NOT fall back to a file read or guided input.
Paths beginning with `{` MUST remain expressible through `./` or an absolute path.
The top-level answer input MUST be an object; arrays remain supported as
individual answers, not as a second top-level inline form.

Relative file paths MUST use invocation cwd, not the declaring layer manifest
directory used for dependency references. Clap help/version/usage MUST precede
argument interpretation and file reads. Files MUST remain read-only.

Use maintained strict JSON decoding, rejecting duplicate decoded keys at every
depth before values are discarded, including objects inside answer payloads.
Comments, trailing commas, JSON5 syntax, multiple values, empty input, malformed
syntax, and invalid UTF-8 MUST fail. Validate grouped outer/group/key shapes
through maintained layer manifest definitions; validate direct input through the
same maintained answer-group definition and normalize it to the grouped
in-memory representation. Answer values MUST use the same compiled source
schemas as other routes. Every supplied grouped layer key MUST match an explicit
verified request and every question key a currently defined question. Direct
input question keys MUST belong to the sole requested layer. Extra supplied
keys MUST fail, including unrequested existing layers in grouped input and stale
saved question IDs.

Equal saved and supplied JSON values MUST be harmless; unequal values MUST fail
with both locations and MUST NOT overwrite saved answers. Combine valid values
before checking completeness. Supplying the option MUST prohibit all questions,
guided frames, and branded openings in every environment. Read, decode, shape,
key, value, conflict, or completeness failures MUST exit nonzero without prompt
fallback, staging, or writes, even in an otherwise eligible terminal.
Per-question flags, positional/environment answers, and piped-answer parsing
MUST NOT be added.

Inline input MUST use the same strict decoder, maintained map definitions,
layout interpretation, membership checks, frozen validators, resource limits,
saved-answer conflict checks, completeness, atomic update and no-op rules as
file input. Diagnostics MUST identify the original file or inline `--answers`
origin and useful pointers in the supplied layout, without inventing a file path,
claiming guided collection, exposing a synthetic grouping key as supplied data,
or unnecessarily echoing the complete argument.

#### Scenario: Inline objects reuse typed validation and saved answers

- **WHEN** `--answers` supplies a supported grouped or single-layer direct object, with optional surrounding JSON whitespace, containing typed values including nested arrays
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

- **WHEN** valid explicit sources and a complete valid grouped or single-layer direct answer file are supplied with terminal streams and CI disabled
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

- **WHEN** the file root is a scalar, array, or null, a selected grouped layer group is non-object, a grouped layer key is invalid, or a question identifier is blank
- **THEN** shared map validation rejects the affected location without prompts or writes
- **AND** a correctly supplied array, object, null, empty string, number, or boolean remains a possible answer subject to its question schema and required-answer policy

#### Scenario: Extra supplied layer and question keys fail

- **WHEN** grouped input contains an unknown/unrequested layer or a spurious `answers` wrapper, or either input layout contains an undefined question key, even one preserved in saved data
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

## ADDED Requirements

### Requirement: Interpret direct answers only for one effective requested layer

Input-layout selection MUST use the fully verified add plan's deduplicated
explicit direct requests, not raw argument count, newly inserted dependencies,
missing-question count, payload group count, unrequested existing dependencies,
or transitive dependencies.

For exactly one effective requested layer, if the root contains that layer's
exact verified name, the complete input MUST use the existing grouped layout.
Otherwise, the root MUST be interpreted as that layer's direct question/value
object. For more than one effective requested layer, input MUST use the grouped
layout. Selection MUST NOT depend on answer value types or successful validation.
After selecting a layout, failures MUST NOT trigger reinterpretation, automatic
group insertion for batches, merging mixed layouts, or ignored keys.

Both layouts MUST bind to the same grouped in-memory answers. Persisted layer
manifests MUST retain their layer-name-to-question-map structure, with unchanged
value types, validation limits, conflict policy, canonical serialization,
atomic update and no-op handling. An empty direct object MUST mean no supplied
values, not implicit defaults or remembered skips.

Diagnostics MUST preserve typed input-layout provenance and JSON-pointer
escaping: a direct question's supplied location MUST omit any synthetic layer
prefix, grouped locations MUST retain the supplied layer prefix, and saved
locations MUST remain under `/answers/<layer>/<question>`.

#### Scenario: Supply either form for one layer

- **WHEN** only verified layer `ui` is requested and its question `variant` accepts `primary`
- **THEN** `{"variant":"primary"}` and `{"ui":{"variant":"primary"}}` supply the same answer through inline or file input
- **AND** both persist the value under the existing `answers.ui.variant` structure without changing source files

#### Scenario: Repeated sources still identify one recipient

- **WHEN** several source arguments deduplicate to one verified explicit layer
- **THEN** its direct question/value object is accepted under the single-layer rules
- **AND** existing unrequested or transitive dependencies do not require extra groups

#### Scenario: Multiple requests require layer groups

- **WHEN** two distinct layers are explicitly requested, even if one is already present or has no questions
- **THEN** direct ungrouped answers are not distributed or assigned to a guessed recipient
- **AND** supplied answers must use verified layer-name groups and still satisfy combined completeness

#### Scenario: A matching layer key keeps grouped precedence

- **WHEN** the sole requested layer is named `ui` and the root contains `ui`
- **THEN** the complete root is treated as grouped input even if its group is malformed or additional keys are present
- **AND** schema, unknown-key or completeness failures do not fall back to the direct layout

#### Scenario: An answer question shares its layer's name

- **WHEN** layer `ui` declares a question also named `ui`
- **THEN** `{"ui":{"ui":{"enabled":true}}}` supplies an object value to that question under the explicit grouped layout, subject to its schema
- **AND** the existing wrapper remains the unambiguous route for colliding question IDs of any value type

#### Scenario: Nested data remains literal

- **WHEN** a direct question answer contains object keys matching layer names, `answers`, or other question identifiers
- **THEN** nested values are not unwrapped or routed recursively
- **AND** a direct root key named `answers` is treated only as an ordinary declared question ID, not a new wrapper alias

#### Scenario: Attribute failures to the original input

- **WHEN** a supplied `variant` value is invalid or conflicts with a saved answer
- **THEN** direct input reports `/variant`, grouped input reports `/ui/variant`, and saved data retains `/answers/ui/variant`
- **AND** inline/file provenance and safely escaped actual identifiers remain available
