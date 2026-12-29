## MODIFIED Requirements

### Requirement: Accept explicit non-blank metadata without prompts

Generated compatibility MUST use the root `hydragen` key, not `compatibility`.
Initialisation MUST use flag-only input whenever any input flag is supplied or
interaction is unavailable. The input flags MUST be `-n`/`--name`,
`-a`/`--author`, `--author-email`, `--author-url`, `-d`/`--description`, and
`-f`/`--format`. Each short/long pair MUST identify the same option and accept
the same values. Different options MUST be usable with mixed short and long
spellings in one invocation. Contact flags and global `--non-interactive` MUST
remain long-form only. Compatibility MUST be generated automatically, not added
as an input flag or a question.

This route MUST accept `-n`/`--name` as an optional override and author and
description as independently optional, without prompting. Contact flags MUST
require author through `-a` or `--author`. When name is not supplied, init MUST
derive a best-effort suggestion from the current directory's final component
under the directory-name suggestion requirement. Flag-only input MUST use that
validated candidate or fail with specific guidance to provide `--name` when no
candidate exists. Guided input MUST display an available candidate as its
Enter-accepted default or collect a required Name without a default.
Init MUST NOT infer unsupplied author, contacts or description on the flag-only
route. Only when no input flags are supplied and interaction is available MUST
init collect input through the guided CLI interaction flow. It MUST NOT combine
flags and prompt answers in one invocation.

Layer name MUST satisfy the maintained schema's shared lowercase layer-name
definition. Author input MUST become an object with a schema-valid non-blank
name and independently optional email and URL. `-a`/`--author` MUST accept a literal
name or recognised npm shorthand through the explicit author-input requirement.
Description MUST retain its existing non-blank string rule. Flags, guided answers,
directory-derived candidates, generated compatibility, and complete candidates
MUST use the same maintained schema. Init MUST preserve explicit accepted values
without silently lowercasing, trimming, or replacing invalid characters, apart from
removing recognised shorthand syntax. Directory suggestion transformations MUST
NOT be applied to explicit answers, flags, existing layer manifests, or directory
paths. Init MUST NOT impose an independent content grammar outside the schema.

Invalid flag values or flags without a value MUST error rather than start a
replacement question. Contact flags without either author spelling MUST be clap
usage failures before operational dispatch. An unusable directory suggestion MUST
NOT prevent eligible guided input. An explicit `-n` or `--name` MUST bypass
suggestion derivation. Internal schema or executable-version setup failures MUST
remain fatal before prompts or writes.
Absent or interactively skipped optional fields MUST be omitted, not written as
empty strings or null. Existing target checks, input routes, and exclusive
creation MUST remain unchanged. Equivalent long/short invocations MUST create
identical layer manifest bytes for the same values, executable version, and format.

#### Scenario: Only name is supplied

- **WHEN** initialisation receives a schema-valid name flag without author or description flags, in any terminal or CI state
- **AND** all other initialisation conditions are satisfied
- **THEN** it succeeds with name and generated compatibility only, without prompts

#### Scenario: One optional field is supplied

- **WHEN** initialisation receives a valid name flag and either a non-blank author name or description flag, in any terminal or CI state
- **AND** all other initialisation conditions are satisfied
- **THEN** it records generated compatibility and the supplied author object or description unchanged
- **AND** it omits the other optional field

#### Scenario: All metadata is supplied

- **WHEN** initialisation receives valid layer name, author, optional contacts, and description flags
- **THEN** it records accepted values and generated compatibility
- **AND** it asks no metadata questions and performs no author discovery

#### Scenario: Name override is omitted

- **WHEN** an invocation is flag-only or interaction is unavailable, and it omits both name spellings
- **AND** the directory supplies a validated suggestion and other conditions are satisfied
- **THEN** it uses that suggestion and generated compatibility
- **AND** it records supplied author/description, omits unsupplied fields, and asks no questions

#### Scenario: No usable directory-name default

- **WHEN** no name override is supplied and the directory supplies no usable suggestion
- **THEN** eligible guided init opens required Name without a default
- **AND** flag-only init fails with cause-specific `--name` recovery without prompts, discovery or writes
- **AND** an explicit name bypasses suggestion derivation and is validated unchanged

#### Scenario: Metadata is blank

- **WHEN** a metadata flag is empty or entirely whitespace
- **THEN** the command exits unsuccessfully and identifies the invalid field/flag
- **AND** creates no files or replacement prompts

#### Scenario: Metadata includes format-sensitive characters

- **WHEN** accepted optional metadata includes quotes, backslashes, newlines, whitespace, or non-ASCII characters
- **THEN** decoding created output recovers the accepted strings and generated compatibility exactly

#### Scenario: Uppercase name is supplied explicitly

- **WHEN** init receives `--name Shared-Config` or `-n Shared-Config`
- **THEN** it rejects uppercase without silently converting it
- **AND** creates no file, opens no replacement prompt, and omits unrelated naming advice

#### Scenario: Invalid guided name can be corrected

- **WHEN** a guided answer violates a name constraint
- **THEN** schema-derived prompt feedback explains applicable correction without flags
- **AND** correction happens before writing

#### Scenario: Equivalent spellings produce the same file

- **WHEN** equivalent short/long input invocations use the same executable and selected format
- **THEN** they create the same filename and identical canonical bytes including compatibility
- **AND** optional omission rules remain unchanged

#### Scenario: Short author satisfies contact requirements

- **WHEN** init receives `-n example -a "Example Author" --author-email author@example.com --author-url https://example.com`
- **THEN** it records the existing author object representation without prompts
- **AND** shorthand interpretation, contact deduplication/conflicts, and generated compatibility remain consistent

#### Scenario: Mix short and long spellings for different options

- **WHEN** init receives `-n example --author "Example Author" -d "Shared setup" --format toml`
- **THEN** it produces the same result as its all-long equivalent

#### Scenario: Invalid short input does not change error handling

- **WHEN** a short input lacks a value, format is unsupported, or metadata fails the schema
- **THEN** existing parser/content diagnostics apply without prompts or writes
- **AND** content diagnostics retain the canonical long flag

### Requirement: Write a minimal readable layer manifest in the selected format

Init MUST use the same canonical whole-file encoder as add. It MUST emit name,
generated compatibility, and supplied author/description only, keeping optional
omissions and accepted strings unchanged. It MUST NOT invent `$schema`,
dependencies, questions, answers, a layer release version, or extra metadata.

YAML/YML MUST use native readable block output, JSON/JSONC two-space pretty JSON,
and TOML the standard native document pretty serializer. TOML object authors MUST
remain correctly scoped even when represented as a table after root assignments.
Known root/author ordering and native syntax-group exceptions MUST follow the
canonical output policy, independent of input flag order; compatibility MUST
follow identifying metadata and precede dependencies in the logical root order,
skipping absent fields.

Output MUST use LF and a final newline, and roundtrip through the established
decoder with exactly the accepted/generated values. Schema-invalid, unsupported,
lossy or unrepresentable candidates MUST fail before exclusive target creation.
Existing occupied-path checks, exact-target creation, duplicate warnings,
cancellation, and truthful created-file reporting MUST remain unchanged.

#### Scenario: Native init output

- **WHEN** init completes with a name and supplied author/description
- **THEN** it emits those values and generated compatibility canonically in the selected format
- **AND** decoding recovers exactly that complete candidate

#### Scenario: TOML author does not capture root metadata

- **WHEN** author is an object and description is supplied
- **THEN** compatibility and description remain root fields with contacts inside author
- **AND** encoding decoded output again produces identical bytes

## ADDED Requirements

### Requirement: Automatic compatibility does not change the interaction contract

Guided init MUST retain its existing Name, Author/contact, Description and format
flow without a compatibility question. Flag-only init MUST remain discovery-free
for author and require no additional input. Help MUST briefly explain generated
compatibility and point to focused maintenance guidance without adding a new
option. Completion MUST retain its existing single result without an extra version
banner or compatibility status line.

#### Scenario: Existing init workflow

- **WHEN** a developer runs guided init or `hydragen init --name example`
- **THEN** compatibility appears in the created file automatically
- **AND** no new question, lookup, flag requirement, or completion line appears
