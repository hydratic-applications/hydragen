## MODIFIED Requirements

### Requirement: Accept explicit non-blank metadata without prompts

Initialisation MUST use flag-only input whenever any input flag is supplied or
interaction is unavailable. The input flags MUST be `--name`, `--author`,
`--author-email`, `--author-url`, `--description`, and `--format`. This route MUST
accept `--name` as an optional override and author and description as independently
optional, without prompting. Contact flags MUST require `--author`. When name is
not supplied, init MUST derive a best-effort suggestion from the current directory's
final component under the directory-name suggestion requirement. Flag-only input
MUST use that validated candidate or fail with specific guidance to provide
`--name` when no candidate exists. Guided input MUST display an available candidate
as its Enter-accepted default or collect a required Name without a default.
Init MUST NOT infer unsupplied author, contacts or description on the flag-only
route. Only when no input flags are supplied and interaction is available MUST
init collect input through the guided CLI interaction flow. It MUST NOT combine
flags and prompt answers in one invocation.

Layer name MUST satisfy the maintained schema's shared lowercase layer-name
definition. Author input MUST become an object with a schema-valid non-blank
name and independently optional email and URL. `--author` MUST accept a literal
name or recognised npm shorthand through the explicit author-input requirement.
Description MUST retain its existing non-blank string rule. Flags, guided answers,
directory-derived candidates, and complete candidates MUST use the same maintained
schema. Init MUST preserve explicit accepted values without silently lowercasing,
trimming, or replacing invalid characters, apart from removing recognised shorthand
syntax. Directory suggestion transformations MUST NOT be applied to explicit
answers, flags, existing layer manifests, or directory paths. Init MUST NOT impose
an independent content grammar outside the schema.

Invalid flag values or flags without a value MUST error rather than start a
replacement question. Contact flags without `--author` MUST be clap usage failures
before operational dispatch. An unusable directory suggestion MUST NOT prevent
eligible guided input. An explicit `--name` MUST bypass suggestion derivation.
Internal schema setup failures MUST remain fatal before prompts or writes.
Absent or interactively skipped optional fields MUST be omitted, not written as
empty strings or `null`. Existing target checks, input routes, and exclusive
creation MUST remain unchanged.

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

- **WHEN** an invocation is flag-only or interaction is unavailable, and it omits `--name`
- **AND** the directory supplies a validated suggestion and other initialisation conditions are satisfied
- **THEN** the command succeeds using that suggestion, including any documented directory-only transformation
- **AND** it records any supplied author or description, omits unsupplied fields, and asks no questions

#### Scenario: No usable directory-name default

- **WHEN** no name override is supplied and the directory supplies no usable suggestion
- **THEN** eligible guided init opens a required Name prompt without a default
- **AND** flag-only init fails with cause-specific `--name` guidance without prompts, author discovery or writes
- **AND** an explicit `--name` bypasses suggestion derivation and is validated unchanged

#### Scenario: Metadata is blank

- **WHEN** any metadata value supplied as a flag is empty or consists entirely of whitespace
- **THEN** the command exits unsuccessfully and identifies the invalid field and flag
- **AND** it creates no files or replacement prompts

#### Scenario: Metadata includes format-sensitive characters

- **WHEN** accepted optional metadata includes quotes, backslashes, newlines, whitespace, or non-ASCII characters alongside a valid layer name
- **THEN** the created layer manifest is valid in the chosen format and decoding it recovers the original accepted component strings

#### Scenario: Uppercase name is supplied explicitly

- **WHEN** init receives `--name Shared-Config`
- **THEN** it rejects the name with uppercase-specific correction without silently converting it to `shared-config`
- **AND** creates no file and opens no replacement prompt
- **AND** it omits unrelated naming rules when uppercase letters are the only failure

#### Scenario: Invalid guided name can be corrected

- **WHEN** a guided answer violates a name constraint, whether or not a suggestion exists
- **THEN** schema-derived prompt feedback explains the applicable correction without referring to flags
- **AND** the developer can edit the answer before any layer manifest is written

## ADDED Requirements

### Requirement: Derive a conservative directory-name suggestion

Init MUST derive a directory-name suggestion only from the current directory's
native final path component, decoded without replacement characters. The complete
path, parent directory names, author identities and project names MUST NOT become
fallback names. A missing component or unusable encoding MUST mean no suggestion.

Before lowercase and separator conversion, init MUST remove supported Latin accents
where canonical Unicode decomposition yields an ASCII Latin letter and attached
accent marks. Equivalent supported precomposed letters and decomposed accent
spellings MUST produce the same candidate.
Supported accents MUST be combining marks that maintained Unicode composition data
can combine with an ASCII Latin letter. A supported precomposed letter MUST
canonically decompose to an ASCII letter and one or more supported accents and
canonically recompose to that original character. An original combining mark MUST
be attached to an ASCII or supported precomposed Latin letter, possibly through
other supported accents, and MUST decompose entirely into supported accents.
Digits, dots, spaces, underscores and hyphens MUST break that attachment.
Original-character and attachment evidence MUST be retained; whole-string
canonical decomposition followed by blanket mark removal MUST NOT be used.
It MUST NOT remove standalone combining marks, discard unsupported letters or
symbols, use compatibility decomposition for character substitutions, or
transliterate arbitrary scripts.

After that step, supported transformation input MUST contain only ASCII letters,
digits, dots, underscores, hyphens and ordinary ASCII spaces. Any remaining
unsupported character MUST mean no suggestion for the entire component, not
deletion of that character to salvage a partial name. Init MUST remove surrounding
ordinary spaces, lowercase ASCII letters, and replace each consecutive run of
underscores and ordinary spaces with one hyphen. Existing dots, hyphens and digits
MUST otherwise remain unchanged. It MUST NOT split CamelCase, perform broader
transliteration, remove other characters, strip forbidden prefixes, truncate to a
limit, invent a name or infer a scope.

A candidate MUST contain at least one ASCII letter or digit to be offered as a
useful suggestion and MUST pass the maintained schema's complete layer-name
validation. Unsupported input or candidate content failure MUST yield no
suggestion, not an operation failure on the guided route. Internal schema
preparation failures MUST remain errors. These usefulness rules MUST NOT restrict
the validity of explicit layer names or replace schema-backed content validation.

The same deterministic candidate MUST be used in guided and flag-only routes
when no explicit name is supplied. Suggestion derivation MUST NOT rename the
directory, perform author discovery or network access, or write files.

#### Scenario: Reported uppercase directory with digits

- **WHEN** init runs in `/Users/Leyton/Developer/Personal/hydragen-tests/HT001` without an explicit name
- **THEN** the candidate is `ht001`, retaining the digits and excluding every parent-path component
- **AND** guided init offers it as an editable default rather than failing before Name

#### Scenario: Separators become hyphens

- **WHEN** directory names are `My_Project`, `My Project`, or ` My__ Project `
- **THEN** each supplies the candidate `my-project`
- **AND** a separately supplied valid `--name my_project` is preserved as `my_project`

#### Scenario: Numeric and already suitable directory names

- **WHEN** directory names are `123`, `ht001`, `my--project`, or `my.project`
- **THEN** they supply those exact strings as candidates if schema-valid
- **AND** digits do not cause rejection or removal

#### Scenario: Uncertain transformation is omitted

- **WHEN** a directory has no final component, invalid UTF-8, remaining unsupported text such as `東京-project` or `straße`, control characters, unsupported punctuation, only separators, or a transformed result that fails schema validation such as `.hidden` or an overlong name
- **THEN** no suggestion is offered
- **AND** init neither guesses a replacement nor treats the missing suggestion as a guided-init failure

#### Scenario: Straightforward Latin accents are removed

- **WHEN** directory names are `Café`, `Crème_Brûlée`, or `São Paulo`
- **THEN** they supply `cafe`, `creme-brulee`, or `sao-paulo` respectively
- **AND** those candidates are still validated through the maintained schema
- **AND** the directory spelling is unchanged

#### Scenario: Canonically equivalent accent spellings agree

- **WHEN** a directory component spells `café` using either precomposed `é` or `e` followed by a combining acute accent
- **THEN** both spellings supply `cafe`
- **AND** standalone combining marks or unsupported characters do not disappear to manufacture an otherwise usable name

#### Scenario: Accent removal remains suggestion-only

- **WHEN** `café` is supplied explicitly through `--name` or typed into Name
- **THEN** the maintained schema validates that exact value without accent removal
- **AND** directory suggestion conversion does not change explicit-input acceptance or stored spelling

#### Scenario: Original characters and accent attachment bound conversion

- **WHEN** a component contains a standalone accent, an accent after a digit or separator, a variation selector, an enclosing/keycap mark, an unrelated script mark, a compatibility letter/ligature, or original Kelvin (`K`) or Angstrom (`Å`) signs
- **THEN** the entire component supplies no suggestion rather than deleting or substituting that character
- **AND** supported multi-accent letters such as `ǜ` and their decomposed letter-and-accent spellings still supply the same ASCII candidate

#### Scenario: Automation uses the same candidate

- **WHEN** `hydragen init --format json` runs in `HT001` or `My_Project`
- **THEN** it uses `ht001` or `my-project` respectively without any question or author discovery
- **AND** it writes only after the existing target and complete-candidate checks succeed

#### Scenario: Explicit name bypasses unusable directory spelling

- **WHEN** a schema-valid name is explicitly supplied in a directory with no usable suggestion
- **THEN** init validates and uses that explicit value unchanged without attempting to repair the directory name
