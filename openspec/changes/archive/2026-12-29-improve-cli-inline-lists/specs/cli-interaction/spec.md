## ADDED Requirements

### Requirement: Choose list layout deliberately across CLI output

Current and future application-owned CLI output MUST select a list layout for
readability before applying inline punctuation. Short, simple items forming part
of a sentence or compact annotation MUST use the shared inline grammar.
Lists needing individual scanning, comparison, outcome counts/grouping, or
per-item explanation MUST use an appropriate newline/vertical layout.
Natural terminal wrapping MUST NOT substitute for deliberate vertical structure.

Existing counted dependency result groups, source-grouped failures, native
selector options, and help layouts MUST retain their vertical structure.
This rule MUST NOT flatten them into sentences. Existing answer-only completion
MUST retain its single-sentence contract, and source summaries MUST retain their
compact native annotations. No universal item-count or width-based layout switch
is introduced by this requirement.

Contributor guidance in `AGENTS.md` MUST document layout selection and inline
grammar as standing rules, including their application to future commands.
The current implementation audit MUST classify affected list sites by meaning
and layout, not mechanically replace every string join.

#### Scenario: Individual outcomes remain easy to scan

- **WHEN** add reports several added and already-present dependencies
- **THEN** it retains separate counted groups with one dependency per line
- **AND** it does not replace those groups with an Oxford-comma sentence

#### Scenario: Failure groups retain their explanations

- **WHEN** verification reports independent failures for several sources
- **THEN** each source retains its ordered diagnostic group and actionable details
- **AND** a new inline-list rule does not combine the failures into one inventory

#### Scenario: A future command needs a list

- **WHEN** a contributor designs output with long entries or per-item explanations
- **THEN** standing guidance requires an appropriate vertical layout
- **AND** short sentence-like lists instead follow shared inline grammar

### Requirement: Compose grammatical application-owned inline lists

Application-owned inline enumerations MUST use `a and b` for two items and an
Oxford comma before the final conjunction for three or more: `a, b, and c`.
Alternative choices MUST use `a or b` and `a, b, or c` instead.
One item MUST remain unchanged; an empty collection MUST contribute no list text,
leaving the caller responsible for omission of its surrounding section.
These rules MUST cover sentences, labelled inline inventories, and compact
annotations in current and future commands, in styled and plain output.

Shared separator logic MUST preserve supplied order, quoting, escaped text,
existing deduplication, and individual item emphasis. Separators MUST NOT acquire
name-only bold emphasis. It MUST NOT parse rendered English to infer list
meaning, normalise payloads, sort items, or introduce output side effects.

Machine-oriented output, persisted values, command/input syntax, path delimiters,
priority notation, vertical lists, and opaque third-party diagnostic text MUST NOT
be rewritten as English inline lists. Alternative choices MUST NOT be presented
as a requirement to select every item.

#### Scenario: Detected filenames form an inline inventory

- **WHEN** a duplicate-layer-manifest warning names `layer.yaml` and `layer.toml`
- **THEN** the inline inventory uses `layer.yaml and layer.toml`
- **AND** three detected filenames use an Oxford comma before `and`
- **AND** the priority chain retains its ` > ` notation

#### Scenario: Accepted values are alternatives

- **WHEN** an application-owned diagnostic lists `yaml`, `toml`, and `json` as alternatives
- **THEN** its inline list reads `yaml, toml, or json`
- **AND** quoting and the actual accepted values remain unchanged

#### Scenario: Styling does not change grammar or item identity

- **WHEN** the same inline list is rendered with and without eligible styling
- **THEN** removing styling yields the same words, separators, and order
- **AND** conjunctions remain distinct from bold item emphasis

#### Scenario: Empty and single-item collections do not gain punctuation

- **WHEN** the shared formatter receives zero items or one item
- **THEN** it returns empty list text or the unchanged rendered item respectively
- **AND** it adds no conjunction, comma, sentence ending, or newline

## MODIFIED Requirements

### Requirement: Present concise author sources and quiet provenance labels

Active Author, email, and URL choices MUST retain native radio indicators without
added candidate or action icons. Raw labels and actions MUST start at the same
display column. Every visible candidate MUST append the same dimmed parenthesised
source-family summary whether focused or not. Focus MUST change only the radio
indicator and label styling, not row wording, suffix, spacing, or line wrapping.
No category suffix MUST replace or duplicate source summaries. Names MUST NOT be
interpreted as evidence of a person's or company's identity.

Summaries MUST derive from accepted structured sources, deduplicating families
in first-source order: `project metadata`, `Git`, `GitHub`, `local account`, and
`GitHub organisation`. Git settings/environment share `Git`, project files share
`project metadata`, and local-account/username sources share `local account`.
A corroborated repository-context marker MUST append `GitHub remote` after the
matched Author group's existing families, independently of focus. Contacts MUST
use only records supplying that exact contact, not every source of the name or
the Author-only repository marker. No summary MUST be derived by parsing English
hints. Project filenames, Git keys/scopes, account logins and raw remote URLs MUST
remain out of display summaries. Non-public GitHub hosts MUST retain `on <host>`
independently per source family, including the marker; public-host matching MUST
remain case-insensitive. Unsafe login/host components MUST still be rejected.
Families MUST follow shared inline grammar: one unchanged family, two joined
with `and`, and three or more with an Oxford comma before the final `and`.

Full detailed hints, contact-field provenance, record identities, ordering,
eligibility, and provenance distinctions MUST remain internal even when display
families collapse. The repository-context hint MUST identify the `origin`
association without exposing remote URLs, repository paths, credentials, or
configuration paths. Visible summaries MUST NOT claim verified ownership or
authorship. This rule supersedes visible full-hint references in other
author-discovery requirements only in the picker. Presentation MUST preserve
grouping, typed actions, accepted values, omission, and cancellation; name ordering
and default eligibility MUST follow the contextual-ranking requirement without
reordering underlying contact evidence. Actions MUST have no summary.
Submitted/cancelled answers MUST omit renderer-added suffixes. Basic and
colour-disabled terminals MUST retain the same meaningful text. Literal labels
containing action text, parentheses, or icons MUST remain unchanged candidates,
without shorthand reinterpretation.

The renderer MUST preserve native scrolling and wrapping without truncation,
extra detail rows, or expansion input. Theme state MUST reset between fields and
before format selection. Unrelated prompts MUST remain unchanged.

#### Scenario: Source summaries stay fixed while focus moves
- **WHEN** focus moves among names supported by different source families
- **THEN** every visible candidate keeps its same compact parenthesised summary
- **AND** only the radio marker and name styling change, without rewrapping rows
- **AND** actions remain plain

#### Scenario: Repeated settings collapse without losing evidence
- **WHEN** the same name comes from multiple Git settings, GitHub profile and local-account sources
- **THEN** its summary is `Git, GitHub, and local account`
- **AND** all distinct detailed hints, ordering and eligibility remain unchanged

#### Scenario: Two source families use a conjunction without a comma
- **WHEN** the same name or contact has only Git and GitHub source families
- **THEN** its summary is `Git and GitHub`

#### Scenario: Project files share one family
- **WHEN** three supported project files declare the same author
- **THEN** the picker shows one `project metadata` summary family

#### Scenario: Organisation and Enterprise context remain distinct
- **WHEN** profile and membership evidence support one name on an Enterprise host
- **THEN** the summary retains separate GitHub and GitHub organisation families with the host
- **AND** those same source distinctions remain visible without focusing the name
- **AND** unsafe login/host components remain rejected

#### Scenario: Project metadata does not establish entity type
- **WHEN** only project declarations support a company-like or person-like name
- **THEN** its summary says `project metadata`, not an inferred entity type

#### Scenario: Colour-disabled and basic terminals preserve text
- **WHEN** NO_COLOR is set or TERM is dumb
- **THEN** summaries stay readable without emoji, added icon slots or category separators
- **AND** the same source text remains visible regardless of focus or colour settings

#### Scenario: Names and actions remain aligned and literal
- **WHEN** a name contains Skip, parentheses, emoji or a category-like suffix
- **THEN** its complete raw name remains aligned with the plain actions
- **AND** accepting it stores only that unchanged name

#### Scenario: Long rows wrap and clear naturally
- **WHEN** a 40-, 60- or 80-column terminal displays a long name or Enterprise host
- **THEN** all summary text wraps naturally without truncation or extra detail rows
- **AND** moving focus within the same visible choices preserves all row text and wrapping
- **AND** submission and cancellation clear the picker summaries from completed feedback
