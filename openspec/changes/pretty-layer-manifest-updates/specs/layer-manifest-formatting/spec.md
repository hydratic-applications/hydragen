## ADDED Requirements

### Requirement: Own the whole layer manifest presentation

Successful init and add MUST write the complete destination layer manifest in
one canonical native presentation for its selected format. Canonical means a
single deterministic readable output style, not a validity rule for input.
Hand-authored whitespace, comments, quoting, physical member order, directives
and source layout MUST NOT be preservation guarantees. Old compact source MUST
remain ordinary valid input, without a compatibility-output mode.

The encoder MUST preserve every decoded configuration value and array order,
including existing answers, unknown fields, author string/object representation,
question aliases and literal schema data. It MUST NOT normalize schemas, change
answers, drop extra configuration, convert formats or silently coerce data.

#### Scenario: Add a dependency to a YAML layer

- **WHEN** the destination uses YAML and a requested source supplies an answer
- **THEN** dependencies and answers use readable native block collections rather than a compact JSON-shaped answer literal
- **AND** metadata and other existing values retain their decoded meaning

#### Scenario: Normalize hand-edited input

- **WHEN** successful add reads noncanonical formatting or comments in its destination
- **THEN** it prepares the same canonical output as for equivalent compact or differently ordered input
- **AND** it does not retain an old-layout output branch or require the developer to format manually

### Requirement: Use native pretty serializers and deterministic ordering

YAML/YML MUST use native block serialization; JSON/JSONC MUST use two-space
pretty JSON, a valid JSONC subset without retained comments. TOML 1.1 MUST use
the standard document pretty serializer with native tables and its standard
array layout, not custom TOML grammar. Output MUST use LF and a final newline.
Empty containers and strings MUST retain their exact values.

Preferred logical root order MUST be `$schema`, `name`, `author`, `description`,
`dependencies`, `questions`, `answers`, then lexical additional keys. The root
author object's known fields MUST use name/email/url order, followed by lexical
extras. Other object keys MUST be lexical; arrays MUST never be sorted. TOML's
native value/table grouping MUST take precedence at every object/table level:
preferred or lexical order MUST apply within each native syntax group, not
across value/table boundaries. Description/dependencies MUST remain at the root,
not inside author.

#### Scenario: Native TOML output retains root values

- **WHEN** a complete configuration contains description, dependency array, object author and answers
- **THEN** the standard TOML pretty serializer writes native root assignments and table sections
- **AND** decoding recovers the exact original structure and values without scope drift

#### Scenario: Idempotent output

- **WHEN** canonical output is loaded and encoded again without value changes
- **THEN** the resulting bytes are identical, including order and final newline

### Requirement: Validate complete canonical candidates before persistence

Candidate preparation MUST be filesystem-read/write-free beyond its already
loaded inputs. It MUST validate the complete expected configuration through the
maintained schema, use serializer-owned value/escaping rules, reparse through the
established format decoder and prove exact decoded equality. New answers MUST
also retain frozen source-schema validation and attributed representability errors.
Unrepresentable or lossy output, including TOML null/nested-null values, MUST
fail before staging rather than omit, stringify or convert it.

#### Scenario: Unrepresentable answer

- **WHEN** an otherwise valid new answer cannot be represented in the chosen destination format
- **THEN** preparation reports that answer and format and leaves the destination unchanged

#### Scenario: Literal schema data survives formatting

- **WHEN** source questions contain aliases, nested schemas and literal annotation/enum data
- **THEN** canonical serialization retains their keys and values rather than applying in-memory schema normalization to stored content

### Requirement: Keep formatting effects on successful destination operations

Successful init/add MUST restrict canonical formatting to the selected destination
layer manifest. Help/version, usage failures, content/operational validation failure,
cancelled collection and read-only loading MUST NOT acquire formatting writes.
Dependency-source files, answer-input files and unrelated project files MUST
remain untouched. A future validate/fix policy is not selected by this requirement.

#### Scenario: Cancellation after answers

- **WHEN** guided add is deliberately cancelled after accepted or skipped values
- **THEN** neither semantic changes nor formatting changes are saved

#### Scenario: Source layer has noncanonical formatting

- **WHEN** add successfully reads a source dependency while updating its destination
- **THEN** only the destination is canonicalized and the source bytes remain unchanged
