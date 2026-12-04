## MODIFIED Requirements

### Requirement: Accept explicit non-blank metadata without prompts

Initialisation MUST use flag-only input whenever any input flag is supplied or
interaction is unavailable. The input flags MUST be `-n`/`--name`,
`-a`/`--author`, `--author-email`, `--author-url`, `-d`/`--description`, and
`-f`/`--format`. Each short/long pair MUST identify the same option and accept
the same values. Different options MUST be usable with mixed short and long
spellings in one invocation. Contact flags and global `--non-interactive` MUST
remain long-form only.

This route MUST accept name as an optional override and author and description
as independently optional, without prompting. Contact flags MUST require author
supplied through either `-a` or `--author`. When name is not supplied, init MUST
use the current directory's final path component unchanged as the layer name.
Guided input MUST offer the same value as a displayed default accepted by Enter.
Init MUST NOT infer unsupplied metadata on the flag-only route. Only when no input
flags are supplied and interaction is available MUST init collect input through
the guided CLI interaction flow. It MUST NOT combine flags and prompt answers in
one invocation.

Layer name MUST satisfy the maintained schema's shared lowercase layer-name
definition. Author input MUST become an object with a schema-valid non-blank
name and independently optional email and URL. `-a`/`--author` MUST accept a
literal name or recognised npm shorthand through the explicit author-input
requirement. Description MUST retain its existing non-blank string rule. Flags,
guided answers, directory defaults, and complete candidates MUST use the same
maintained schema. Init MUST preserve accepted values without silently
lowercasing, trimming, or replacing invalid characters, apart from removing
recognised shorthand syntax. Init MUST NOT impose an independent content grammar
outside the schema.

Invalid flag values or flags without a value MUST error rather than start a
replacement question. Contact flags without either author spelling MUST be clap
usage failures before operational dispatch. A schema-invalid directory default
MUST fail before prompts or writes with guidance to supply `--name`; a valid
explicit name through either spelling MUST bypass that default. Absent or
interactively skipped optional fields MUST be omitted, not written as empty
strings or `null`. Existing target checks, input routes, and exclusive creation
MUST remain unchanged. Equivalent long/short invocations MUST create identical
layer manifest bytes for the same accepted values and format.

#### Scenario: Only name is supplied

- **WHEN** initialisation receives a schema-valid name flag without author or description flags, in any terminal or CI state
- **AND** all other initialisation conditions are satisfied
- **THEN** it succeeds and creates a layer manifest containing only name without prompts

#### Scenario: One optional field is supplied

- **WHEN** initialisation receives a valid name flag and either a non-blank author name or description flag, in any terminal or CI state
- **AND** all other initialisation conditions are satisfied
- **THEN** it succeeds and records the supplied author as an object or description as a string, preserving accepted component values
- **AND** it omits the other optional field

#### Scenario: All metadata is supplied

- **WHEN** initialisation receives a valid layer name, author, optional contacts, and description as flags
- **THEN** it records the accepted author components in an author object and description unchanged
- **AND** it asks no metadata questions and performs no author discovery

#### Scenario: Name override is omitted

- **WHEN** an invocation is flag-only or interaction is unavailable, and it omits both `-n` and `--name`
- **AND** the current directory's UTF-8 name satisfies the shared name definition and other initialisation conditions are satisfied
- **THEN** the command succeeds using that directory name unchanged
- **AND** it records any supplied author or description, omits unsupplied fields, and asks no questions

#### Scenario: No usable directory-name default

- **WHEN** no name override is supplied and the current directory has no final path component, has a schema-invalid name including uppercase or spaces, or its name is not valid UTF-8
- **THEN** init fails with guidance to supply `--name` explicitly before prompts or writes
- **AND** a valid explicit `-n` or `--name` bypasses directory-name derivation
- **AND** it does not invent, lowercase, or sanitise a name

#### Scenario: Metadata is blank

- **WHEN** any metadata value supplied as a flag is empty or consists entirely of whitespace
- **THEN** the command exits unsuccessfully and identifies the invalid field and flag
- **AND** it creates no files or replacement prompts

#### Scenario: Metadata includes format-sensitive characters

- **WHEN** accepted optional metadata includes quotes, backslashes, newlines, whitespace, or non-ASCII characters alongside a valid layer name
- **THEN** the created layer manifest is valid in the chosen format and decoding it recovers the original accepted component strings

#### Scenario: Uppercase name is supplied explicitly

- **WHEN** init receives `--name Shared-Config` or `-n Shared-Config`
- **THEN** it rejects the name without silently converting it to `shared-config`
- **AND** creates no file and opens no replacement prompt

#### Scenario: Invalid guided name can be corrected

- **WHEN** the directory default is valid but a guided answer violates a name constraint
- **THEN** schema-derived prompt feedback explains the correction without referring to flags
- **AND** the developer can edit the answer before any layer manifest is written

#### Scenario: Equivalent spellings produce the same file

- **WHEN** otherwise equivalent invocations supply `-n example -a "Example Author" -d "Shared setup" -f FORMAT` and their long-form equivalents in isolated supported directories
- **AND** `FORMAT` is any of `yaml`, `yml`, `toml`, `json`, or `jsonc`
- **THEN** both invocations create the same fixed filename and identical layer manifest bytes
- **AND** the generated field order and omission rules remain unchanged

#### Scenario: Short author satisfies contact requirements

- **WHEN** init receives `-n example -a "Example Author" --author-email author@example.com --author-url https://example.com`
- **AND** all other initialisation conditions are satisfied
- **THEN** it records the author name and both contacts using the existing author object representation without prompts
- **AND** `-a` also retains the existing shorthand interpretation, equal-contact deduplication, and differing-contact rejection rules

#### Scenario: Mix short and long spellings for different options

- **WHEN** init receives `-n example --author "Example Author" -d "Shared setup" --format toml`
- **AND** all other initialisation conditions are satisfied
- **THEN** it produces the same result as the equivalent all-long invocation

#### Scenario: Invalid short input does not change error handling

- **WHEN** a short input option lacks its required value, `-f` supplies an unsupported format, or a short metadata value fails the maintained schema
- **THEN** init reports the corresponding parser or content failure through the existing diagnostic path without prompts or writes
- **AND** content diagnostics continue to identify the canonical long flag
