# CLI interaction specification

## Purpose

Define when the CLI can ask questions, how guided init collects metadata and
selects a layer manifest format, and how shared presentation handles statuses,
errors, cancellation, and input failures without blocking automation or creating
unintended files.

## Requirements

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

### Requirement: Select an interaction mode without blocking automation

The CLI MUST accept global `--non-interactive` before or after the subcommand.
For init, it MUST select flag-only input whenever any of `-n`/`--name`,
`-a`/`--author`, `--author-email`, `--author-url`, `-d`/`--description`, or
`-f`/`--format` is explicitly supplied, regardless of terminal/CI state or value
validity. Otherwise, init MUST enable guided input only when all three standard
streams are terminals, the explicit non-interactive flag is absent, and CI is
disabled. A non-empty `CI` other than `0` or `false`, compared without case
sensitivity, MUST disable interaction; unset, empty, `0`, and `false` MUST NOT
disable it by themselves.

When interaction is disabled, the CLI MUST NOT prompt, read answers from standard
input, or open another terminal. Init MUST use supplied flags and documented
defaults: omitted layer name uses the validated directory-name suggestion under
the layer-initialization specification or fails with specific `--name` recovery
when unavailable; omitted author and description stay absent; omitted author
contacts stay absent unless supplied explicitly through shorthand or contact flags;
omitted format is YAML (`layer.yaml`). Contact flags without `-a` or `--author`
MUST fail usage validation, not trigger a default author or a question. The inferred format
MUST NOT count as an input flag. Prompt eligibility MUST remain separate from
compact status styling and colour preferences.

The initial add command MUST require source arguments and remain prompt-free in
every environment. Missing arguments MUST be a clap usage failure, not a guided
flow. `--non-interactive` MUST remain accepted without changing add's required
arguments or disabling otherwise eligible compact status styling.

#### Scenario: Default terminal interaction

- **WHEN** init runs without input flags, with all three standard streams attached to terminals, no `--non-interactive` flag, and CI mode disabled
- **THEN** it enables guided input, including the final format selector

#### Scenario: Metadata flags select flag-only input

- **WHEN** init receives `-n` or `--name` in an otherwise eligible interactive terminal, with or without optional input flags
- **THEN** it uses only supplied flags and documented defaults without prompts or guided-session presentation
- **AND** omitted optional metadata fields remain absent from the layer manifest
- **AND** eligible compact status styling does not turn it into a guided session

#### Scenario: Optional metadata flags without a name override

- **WHEN** init receives author or description flags through either short or long spellings without layer name, even in an eligible interactive terminal
- **THEN** it uses the validated directory-name suggestion and supplied metadata, or fails with specific `--name` recovery when no suggestion exists
- **AND** it does not ask for name, other metadata, or format

#### Scenario: Format alone selects flag-only input

- **WHEN** init receives `--format jsonc` or `-f jsonc` without metadata flags in an otherwise eligible interactive terminal
- **THEN** it uses the validated directory-name suggestion, omits author and description, and creates `layer.jsonc` if other conditions are satisfied
- **AND** it asks no questions and uses no guided-session presentation

#### Scenario: Explicitly disable interaction in a terminal

- **WHEN** `--non-interactive` is supplied before or after `init`, even with terminal streams
- **THEN** init does not prompt and uses supplied flags, the directory-name suggestion, and the YAML format default when omitted
- **AND** omitted author and description remain absent
- **AND** the flag does not independently disable eligible compact terminal styling

#### Scenario: A standard stream is redirected or closed

- **WHEN** any of standard input, output, or error is not a terminal
- **THEN** init does not prompt or attempt to read answers from another terminal

#### Scenario: CI has a terminal

- **WHEN** init runs without input flags, CI mode is enabled, including by `CI=1` or `CI=true`, and all standard streams are terminals
- **THEN** init still runs non-interactively
- **AND** it uses the directory-name suggestion and YAML default without asking questions

#### Scenario: CI is explicitly disabled

- **WHEN** `CI` is unset, empty, `0`, or `false` in any letter case
- **THEN** that value alone does not prevent otherwise eligible terminal interaction

#### Scenario: Add never asks for missing sources

- **WHEN** add runs without source arguments in an interactive terminal or automation
- **THEN** clap reports the missing arguments without prompts, layer manifest discovery, or file changes

#### Scenario: Add accepts the global interaction control

- **WHEN** valid local-source arguments are supplied with `--non-interactive` before or after add
- **THEN** add remains argument-only
- **AND** compact status styling follows the shared presentation policy independently

#### Scenario: Contact flags never start guided discovery

- **WHEN** either contact flag is supplied, with or without its required author flag through either spelling
- **THEN** the invocation never starts guided input, project/identity discovery, Git/gh probes, workers, or network requests
- **AND** missing required author is a usage error rather than an interactive completion

#### Scenario: Short input flags never start author discovery

- **WHEN** init receives any of `-n`, `-a`, `-d`, or `-f`, alone or mixed with other input flags
- **THEN** it never starts author preparation, project/identity discovery, Git/gh probes, workers, or network requests
- **AND** invalid or incomplete input fails without questions to complete it

### Requirement: Discover init short forms without changing clap defaults

Clap-generated init help MUST show `-n` with `--name`, `-a` with `--author`,
`-d` with `--description`, and `-f` with `--format`, retaining their existing
descriptions and value requirements. Contact flags and `--non-interactive` MUST
remain long-form only. Init-specific short options MUST NOT become global options
or add options.

The CLI MUST retain clap's existing automatic help and enabled version behaviour:
`-h`/`--help` for help and root `-V`/`--version` for version. It MUST NOT add
lowercase `-v` or extend version reporting to additional commands in this change.
Help and version MUST retain plain successful stdout output without operational
dispatch; invalid short options MUST use the shared parser-error presentation.

#### Scenario: Find shortcuts in init help

- **WHEN** a developer requests `hydragen init -h` or `hydragen init --help`
- **THEN** help shows all four short/long input pairs with useful descriptions and the supported format choices
- **AND** it remains readable at the established help review widths without a branded opening

#### Scenario: Retain help and version defaults

- **WHEN** a developer requests root help with `-h` or `--help`, or root version with `-V` or `--version`
- **THEN** the CLI exits successfully with plain output on stdout before operational dispatch
- **AND** `hydragen -v` remains an unsupported-option usage failure

#### Scenario: Short init options stay scoped to init

- **WHEN** a developer supplies `-n`, `-a`, `-d`, or `-f` as a root option or an add option rather than an init option
- **THEN** clap rejects the unsupported option before operational dispatch
- **AND** it does not discover or modify a layer manifest

### Requirement: Collect metadata through a guided cliclack session

Guided init MUST use cliclack to collect Name, Author, unresolved Author email,
unresolved Author URL, Description, and Layer manifest format in that order,
without input flags. Init MUST NOT combine input flags and prompt answers within
one invocation or require a final confirmation. Skipping Author MUST bypass both
contact steps. A contact supplied through recognised explicit Author shorthand
MUST skip its later prompt; no representation-choice question MUST be added.

Before the first prompt, the session MUST explain once that Enter accepts the
current selection/default or skips empty optional text. Optional metadata prompts
MUST be labelled as optional. Author, contact, and Description text inputs MUST
start empty, without helper value placeholders, discovered defaults, or editable
prefilling. The Name prompt's placeholder MUST represent its actual default value
when one exists; without a suggestion, Name MUST start empty and required without
a fabricated default or helper value.

After any bounded preparation wait and indicator cleanup, if the frozen snapshot
contains at least one distinct name, the Author step MUST use a native cliclack
single-choice selector. It MUST list every grouped name with its source hint,
then `Enter another author`, then `Skip`. Groups MUST be ordered by explicit
project attribution, corroborated repository organisation, developer identity,
then other memberships under the contextual-ranking requirement. The first group
with a project declaration, corroborated repository context, or developer-identity
source MUST be initially selected. If only uncorroborated membership groups exist,
`Enter another author` MUST be initially selected instead. Enter MUST accept the
current selection. Choosing a name MUST set the author object's name and retain
that selected group's contact evidence without opening another Author prompt.
Multiple author names MUST NOT be selected or combined. Long lists MUST remain
navigable without discarding names.

Choosing `Skip` MUST omit author and proceed directly to Description, without
opening a text input or asking for confirmation. Choosing `Enter another author`
MUST open the same empty optional Author text prompt used when discovery finds
no names. An empty answer there MUST also omit author and proceed to Description,
without restoring any discovered name or returning to the selector. If discovery
finds no names, init MUST bypass the Author selector entirely and open that shared
text prompt directly. Non-empty explicit text MUST use the shared shorthand/literal
name interpreter and MUST NOT infer suggestions by matching its name back to
discovered groups. Action identity MUST be separate from candidate name text.
Omission MUST NOT depend on special input tokens or undocumented key combinations.

Before prompts or author preparation, init MUST derive an optional directory-name
suggestion under the layer-initialization specification. A present suggestion MUST
satisfy the maintained schema; absence MUST NOT prevent guided setup. Internal
schema setup and existing target safety failures MUST still stop before prompts
or discovery. An explicit `--name` MUST bypass suggestion derivation and select
flag-only execution rather than author discovery.

The Name prompt MUST display an available schema-valid suggestion as its default
and accept it when the user presses Enter without text. Without a suggestion,
empty submission MUST receive required-Name feedback and remain at Name. A typed
name MUST override any default and satisfy the same schema definition without
silent conversion. Any schema-invalid typed name, including a whitespace-only
answer, MUST receive cause-specific inline correction feedback and another
opportunity to answer. Literal author names and description MUST remain arbitrary
non-blank strings, including Unicode and surrounding whitespace, not subject to
layer-name syntax. Author and description MUST be optional independently. An empty
text answer MUST skip the optional field, while a non-empty whitespace-only answer
MUST be rejected with inline feedback. Accepted component values MUST be preserved,
apart from recognised shorthand syntax removal; skipped fields MUST be absent
rather than empty strings or `null`. The completed Author step MUST show the
accepted name for a selected option or literal input, or the accepted explicit
shorthand when it supplied contacts, never source hints or action labels.
After an optional field is skipped through an empty answer or selector Skip,
its completed prompt MUST show a dimmed, italic `Skipped` indicator rather than a
blank answer. This is presentation only: it MUST NOT become a default or stored
value, appear before submission, or mark accepted values, cancellation, or format
choices as skips. Bypassed contact prompts MUST NOT add synthetic completed rows.

The final `Layer manifest format` question MUST be a selector with choices labelled
by the extensions `yaml`, `yml`, `toml`, `json`, and `jsonc`, without a leading dot or
`layer.` prefix, in priority order. `yaml` MUST be initially selected and accepted
by Enter. The completed prompt MUST also show the extension alone.
The selector MUST NOT allow arbitrary filenames or rename the fixed basename.
Format MUST be kept separate from metadata. No file MUST be created until all
guided answers, including format, are complete.

Guided validation feedback MUST identify the current field and explain how to
correct the answer in prompt terms, without referring to metadata flags. For an
optional field, it MUST also explain that clearing the field and pressing Enter
skips it. Guided and flag-only input MUST use the same metadata validation rules;
adapting the message MUST NOT change validation or stored values. Flag-only
validation diagnostics MUST continue to identify the relevant flag without
starting prompts. The meaning of guided feedback MUST remain clear without colour.

Prompt-specific wording MUST be derived from structured schema failures, not a
second validity check or matching human-readable validator messages. Known
non-blank failures MUST receive non-blank correction guidance; other schema rule
failures MUST retain accurate field/path and applicable rule information, including
captured author components. Known name failures MUST explain applicable causes
without dumping unrelated naming rules. Internal schema setup failures MUST stop
init before prompts or writes, without asking the user to retry valid metadata
or mislabelling them as invalid answers.

#### Scenario: Initialise through prompts

- **WHEN** an eligible terminal user runs `hydragen init` without input flags
- **THEN** cliclack asks Name, Author, unresolved Author email, unresolved Author URL, Description, and Layer manifest format in order
- **AND** only after valid answers, optional skips, and a format choice does init create the layer manifest

#### Scenario: Skip optional fields

- **WHEN** the user answers Name with a valid name and submits empty optional text or chooses selector Skip
- **THEN** that field is omitted and its completed prompt shows `Skipped`
- **AND** author omission bypasses both contact steps without preventing description, and contact omission affects only that contact

#### Scenario: Accept or override the directory-name default

- **WHEN** the directory supplies a valid suggestion such as `ht001` for `HT001`
- **THEN** Name shows that suggestion as its default and Enter without text accepts it
- **AND** typing a valid name uses that exact answer instead
- **AND** parent-path text is not part of the default

#### Scenario: One discovered name still offers visible alternatives

- **WHEN** exactly one distinct name eligible for initial selection is found and no other distinct names are found
- **THEN** the selector offers that name, Enter another author, and Skip
- **AND** the discovered name is initially selected

#### Scenario: Unusable directory suggestion does not block guided setup

- **WHEN** guided init passes target and schema checks but the directory supplies no usable suggestion
- **THEN** init opens an empty required Name prompt without a warning, fabricated default, or `--name` error
- **AND** author preparation starts once and continues while Name is answered or retried
- **AND** empty submission remains at Name with required-field feedback and no write

#### Scenario: Reject an invalid guided name without changing it

- **WHEN** the developer types a layer name such as `Shared-Config` or `café`, whether or not a default exists
- **THEN** schema-derived inline feedback explains the applicable correction to Name without referring to flags
- **AND** the answer remains editable rather than silently converted, no file is written, and author preparation is not restarted
- **AND** uppercase-only feedback omits unrelated naming rules

#### Scenario: Preserve arbitrary accepted author and description

- **WHEN** literal author name or description contains Unicode, uppercase, or surrounding whitespace and satisfies its non-blank schema definition alongside a valid layer name
- **THEN** the accepted component is preserved unchanged rather than subjected to layer-name restrictions
- **AND** discovery normalization does not transform explicit author or description input

#### Scenario: Accept the initially selected author

- **WHEN** the user presses Enter on the initially selected author name
- **THEN** that name becomes the author object's name and the completed step shows the accepted name rather than `Skipped`
- **AND** the next prompt is Author email, using only the selected group's evidence

#### Scenario: Choose a different discovered name

- **WHEN** several distinct names are listed and the user chooses a non-initial name
- **THEN** only the selected name becomes the author object's name and the next prompt is Author email
- **AND** neither source hints nor other groups' names or contacts are stored or offered as its metadata

#### Scenario: Skip directly from the selector

- **WHEN** the user chooses Skip in the Author selector
- **THEN** author is omitted, the completed step shows `Skipped`, and the next prompt is Description
- **AND** no author text input, contact step, or confirmation is shown

#### Scenario: Enter another author through the shared text prompt

- **WHEN** the user chooses Enter another author and types `Example team` into the next prompt
- **THEN** the shared empty optional Author input collects that literal name
- **AND** empty optional email then URL inputs follow without suggestions, and the eventual author object records that name

#### Scenario: Empty custom author still skips

- **WHEN** the user chooses Enter another author and presses Enter without text in the shared Author input
- **THEN** author is omitted, the completed input shows `Skipped`, and the next prompt is Description
- **AND** no discovered name is reapplied, contact prompt opened, or selector shown again

#### Scenario: No names means direct optional text entry

- **WHEN** no usable names are discovered
- **THEN** no Author selector appears and the shared empty optional Author input opens directly
- **AND** typing a valid name supplies author, followed by unresolved empty contact inputs, while empty Author omits it and proceeds to Description

#### Scenario: Candidate names cannot trigger selector actions

- **WHEN** a usable discovered name is literally `Skip` or `Enter another author` and the user selects that name option
- **THEN** it is stored as the selected author object's name rather than interpreted as an action

#### Scenario: Correct invalid answers

- **WHEN** any typed non-empty metadata answer is whitespace-only
- **THEN** the prompt identifies the field and explains how to supply a non-blank answer without referring to a metadata flag
- **AND** it allows another attempt and creates no file while input remains invalid or incomplete

#### Scenario: Clear an invalid optional answer to skip

- **WHEN** a whitespace-only answer is submitted for Author, Author email, Author URL, or Description
- **THEN** feedback explains supplying a non-blank answer and clearing the field then pressing Enter to skip
- **AND** clearing and submitting omits that field and shows submitted-skip feedback
- **AND** clearing Author also bypasses both contact steps

#### Scenario: Flag-only validation retains flag context

- **WHEN** a metadata flag is supplied with an empty or whitespace-only value
- **THEN** its diagnostic identifies that flag and the invocation fails without asking a replacement question
- **AND** it uses compact terminal error styling or plain captured/unattended output as appropriate
- **AND** no files are created

#### Scenario: Guided validation without colour

- **WHEN** guided input is available but terminal colour is disabled and a non-empty whitespace-only answer is submitted
- **THEN** the field and correction or optional-skip instructions remain understandable from the text
- **AND** validation, retry, and no-early-write behaviour are unchanged

#### Scenario: Author choices without colour

- **WHEN** guided input is available without terminal colour and author names are discovered
- **THEN** optional labels, grouped source hints, selection, custom entry, and Skip remain understandable without colour, including contact steps

#### Scenario: Accept the default format

- **WHEN** the user completes the metadata questions and presses Enter on the initial format selection
- **THEN** init creates `layer.yaml` if exclusive creation and writing succeed
- **AND** no format property is added to the layer manifest

#### Scenario: Choose another format without renaming the layer manifest

- **WHEN** the user chooses `yml`, `toml`, `json`, or `jsonc` from the selector
- **THEN** init creates the corresponding fixed `layer.<extension>` filename in that format if creation succeeds
- **AND** the identifying name entered earlier does not alter the filename

#### Scenario: Cancel during either author input route

- **WHEN** the user cancels in an Author/contact selector, shared optional text input, or later unfinished prompt
- **THEN** init exits unsuccessfully with the existing cancellation feedback and no layer manifest is created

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

#### Scenario: Completion and other selectors remain unchanged
- **WHEN** Author is accepted, skipped or cancelled, or the format selector opens
- **THEN** completed feedback has no renderer-added categories, hints or icons
- **AND** format labels, layout, input and cancellation retain their existing behaviour

#### Scenario: Contact summaries use only actual field sources

- **WHEN** multiple project files and Git settings supply the same contact
- **THEN** its summary is `project metadata and Git` while full field-level evidence remains internal
- **AND** name-only or differently valued contact sources do not appear in that summary
- **AND** distinct Enterprise hosts and profile/organisation sources remain separate

#### Scenario: Stable contact rows and native scrolling

- **WHEN** email or URL focus moves among candidates or actions at 40, 60, or 80 columns
- **THEN** every visible candidate retains identical summary wording and wrapping on and off focus, including without colour or in basic terminals
- **AND** long lists scroll natively to their final candidates and plain actions without dropping values
- **AND** submission or Escape/Ctrl-C cancellation clears source summaries from completed feedback

#### Scenario: Contact punctuation remains literal and themes reset

- **WHEN** a contact value contains action words or parentheses and is accepted or followed by custom entry
- **THEN** its typed candidate identity remains distinct and accepting it preserves its exact value
- **AND** completed answers show accepted values, original explicit shorthand, Skipped, or cancellation without added suffixes
- **AND** later contact and format selectors retain their own labels, layout, and native input

#### Scenario: Repository context is visible only as Author evidence

- **WHEN** an organisation group is corroborated by the configured `origin` remote
- **THEN** its Author summary includes `GitHub remote` after its existing source families, with an Enterprise-host suffix when applicable
- **AND** this marker stays fixed on and off focus, including without colour or on basic terminals
- **AND** its contact summaries contain only actual contact sources, and completed metadata contains no repository marker or hint

### Requirement: Report known target problems before prompting

Before opening any prompt session, init MUST perform read-only checks for the
target directory, the existing repository-location constraints, and occupied paths
at every supported layer manifest filename. Known failures MUST produce informative
errors without asking questions or changing files. A discovery of duplicates MUST
be warned about once before existing-layer-manifest refusal, without reading contents.
Init MUST NOT read or repair an existing layer manifest or offer an overwrite
confirmation.

The initial check MUST NOT reserve the directory. The final write MUST retain
exclusive creation of its exact chosen target but MUST NOT repeat an all-format
refusal check. A different supported format appearing during the questions MUST
NOT prevent creation solely because it appeared. Duplicates observed after a
successful write MUST follow the non-fatal post-creation warning policy.

#### Scenario: Existing layer manifest before the session

- **WHEN** init finds an existing file, directory, or symlink at any supported layer manifest filename, including malformed content or a dangling symlink
- **THEN** it exits unsuccessfully with an informative message before asking for input
- **AND** all existing entries and file contents remain unchanged

#### Scenario: Invalid repository location

- **WHEN** init is run below a detected repository root or an initial target check fails
- **THEN** it reports the location or filesystem problem before asking questions
- **AND** it creates no files

#### Scenario: The chosen path is occupied during the questions

- **WHEN** another process creates an entry at the selected output filename after the initial checks but before the final write
- **THEN** init exits unsuccessfully rather than replacing that entry
- **AND** the other process's entry remains unchanged

#### Scenario: Another supported format appears during the questions

- **WHEN** the initial check finds no supported layer manifest paths, another supported filename appears during the questions, and the chosen output path remains available
- **THEN** init completes exclusive creation and writing without late all-format refusal
- **AND** it warns about duplicates found in its final observation while preserving success

### Requirement: Cancellation and input failure do not initialise a layer

During guided input, including the format selector, init MUST exit with a nonzero
status and a clear cancellation or failure message on Escape, Ctrl-C, unexpected
end of input, or a prompt I/O failure. Init MUST NOT panic, infer missing answers,
print a success message, or create files on these paths. This guarantee applies
even after some or all metadata has already been answered through prompts.
A later failure to render feedback after a successful write MUST NOT be described
as cancellation with no files changed.

Deliberate cancellation MUST use red cancellation styling when colour is enabled,
identify cancellation rather than an unexpected failure, and report that no files
were changed once. Cliclack's cancelled-field state MUST NOT cause a duplicate
application-level cancellation announcement. Unexpected input or I/O failures
MUST retain their distinct cause and red error treatment when styled.

#### Scenario: Cancel an unfinished session

- **WHEN** the user presses Escape or Ctrl-C while answering any metadata prompt or the format selector
- **THEN** init exits unsuccessfully with clear cancellation feedback and one no-files-changed report
- **AND** no layer manifest or other project file is created
- **AND** it neither prints a success nor reports cancellation as an unexpected operational error

#### Scenario: Input ends or a prompt fails

- **WHEN** input ends unexpectedly or a prompt returns an I/O failure before all input, including format, is resolved
- **THEN** init exits unsuccessfully with an informative message and no success output
- **AND** no layer manifest or other project file is created

#### Scenario: Feedback fails after creation

- **WHEN** the layer manifest write succeeds but subsequent interactive feedback fails
- **THEN** the error explains that the layer manifest was already created rather than claiming that no files changed

### Requirement: Discover guided author names

Guided init MUST start best-effort author discovery once in the background after
successful target preflight, schema readiness, and optional directory-name
suggestion derivation, before Name and without waiting for discovery to complete.
An absent suggestion MUST NOT prevent discovery or guided setup. It MUST
collect usable candidates from supported project author declarations,
`GIT_AUTHOR_NAME`, applicable Git `author.name` and `user.name` values, the current
local account's display/full name, and its login username. It MUST NOT stop after
the first usable candidate. If the account API cannot supply a usable login
username, it MUST also collect usable platform-appropriate environment usernames:
`LOGNAME` then `USER` on Unix, or `USERNAME` on Windows. Otherwise it MUST NOT add
environment username alternatives. Associated contacts MUST be collected only
through the supported contact-evidence requirement, independently of name validity.

Git values MUST be read for the init directory using Git's own configuration and
include handling, with their scopes and internal origins recorded. Distinct names
from applicable repository-local, global, and other active scopes MUST remain
available even when another scope overrides them. Inactive conditional includes
MUST NOT be scanned. The lookup MUST work without a repository or email address.
Presentation MUST put project-declared authors first, then the corroborated
repository-organisation group when present, then `GIT_AUTHOR_NAME`, Git
`author.name`, Git `user.name`, optional GitHub profile name, account display/full
name, account username, environment username fallbacks, and remaining GitHub
organisation groups. Each group MUST occupy only its strongest tier. Project
files MUST be ordered `package.json`, `Cargo.toml`, `pyproject.toml`, with entries
in declaration order. This MUST be a stable tie-break within the project tier,
not a reason to hide other project names. Remaining organisation names MUST be
sorted by normalized name and then login. Within each Git key, normal scope
precedence MUST determine ordering, with later definitions first within a scope.

Discovered candidates MUST have surrounding whitespace trimmed. Empty values,
invalid text encoding, and control characters, including embedded line breaks and
terminal escape sequences, MUST be rejected as discovery input. Remaining names
MUST satisfy the maintained schema's author-name definition. These discovery
checks MUST NOT transform explicit user answers. Content failures MUST discard
only that invalid field; internal schema setup failures MUST remain fatal before
prompting or writing.

Names MUST be grouped by exact equality after trimming, with one option per
distinct name. Grouping MUST NOT change case, internal whitespace, or spelling.
Groups MUST retain their source-priority position except for the explicit
repository-context tier change. Each group MUST retain all distinct contributing
sources in their existing order and the underlying contact-bearing source records.
Hints MUST identify project filename/field, Git key and scope, account-name/username
source, environment variable, GitHub identity/host or safe repository association
as appropriate. Typed evidence MUST distinguish project declarations,
developer-identity sources, GitHub memberships and repository corroboration without
guessing entity type from spelling. Hints MUST be safe single-line display text
and MUST NOT expose full configuration paths, remote URLs, credentials or unrelated
account details. Source hints MUST NOT become author metadata.

Discovery MUST NOT require Git, `gh`, authentication, or network access to complete
init. It MUST NOT initiate authentication, read prompt answers, or change identity
settings or project files. Remote requests MUST be limited to the existing optional
GitHub source; local Git and account lookup MUST remain local. Discovery MUST NOT
infer new names from email addresses, hostnames, commit history, or remote URLs.
The contextual-ranking requirement permits remote context to corroborate an
already accepted organisation record only, without adding names or contacts.
Unavailable sources, failed reads, malformed configuration, invalid candidates,
and timeouts MUST be silent and non-fatal and MUST NOT discard names from
successful sources. If all sources are unusable, the result MUST contain no names.
Discovery MUST NOT read npm author preferences, `DEBFULLNAME`, generic `NAME`, or
Git committer identity in this increment. Git subprocesses, including optional
repository-context reads, MUST share a 500 ms execution budget, use bounded output
capture and disconnected stdin, and be terminated and reaped on timeout. Context
work MUST NOT precede identity work at its expense. Exhausting that budget MUST
skip remaining Git subprocesses without preventing the local-account fallback.

Flag-only execution MUST NOT perform author or contact discovery, including
repository-context inspection for ranking. This includes any input flag, explicit
non-interactive mode, CI mode, or any non-terminal standard stream. Omitted author
MUST remain absent on that route; explicit author input MUST use the shared
interpreter and schema without consulting machine identity. Help, version,
argument-usage failures, and failed target preflight MUST NOT perform discovery.

#### Scenario: Git author environment name leads the identity tier

- **WHEN** guided init has no usable project-declared author or corroborated repository organisation but has a usable `GIT_AUTHOR_NAME` and other usable identity sources
- **THEN** the trimmed environment author name is the first grouped option
- **AND** discovery also collects usable names from the other sources

#### Scenario: Repository and global names remain available

- **WHEN** `GIT_AUTHOR_NAME` and effective `author.name` are absent, and repository and global configuration supply different usable `user.name` values
- **THEN** guided init offers both names, with repository before global and their scopes identified
- **AND** applicable conditional includes and enabled worktree settings are read through Git, without scanning inactive includes

#### Scenario: Author-specific Git configuration wins without requiring email

- **WHEN** no usable `GIT_AUTHOR_NAME` exists and effective `author.name` and `user.name` differ, with no configured email
- **THEN** guided init offers both names with `author.name` before `user.name`

#### Scenario: Global configuration works before Git setup

- **WHEN** init runs outside a repository and global Git `user.name` is usable
- **THEN** guided init includes that name without creating a Git repository

#### Scenario: Collect account alternatives even when Git supplied a name

- **WHEN** Git supplies a name and both account display/full name and login username are usable
- **THEN** discovery collects all of them, with account values following Git values
- **AND** identical values are grouped rather than repeated

#### Scenario: Environment usernames are a last account fallback

- **WHEN** the account API cannot provide a usable login username
- **THEN** discovery collects usable platform-appropriate environment username values after other sources
- **AND** a usable account display/full name does not prevent this username fallback

#### Scenario: A successful account username lookup avoids environment alternatives

- **WHEN** the account API provides a usable login username and environment username variables differ
- **THEN** the account username is included and environment usernames are not consulted

#### Scenario: The same name from multiple sources is one choice

- **WHEN** Git local `user.name` supplies ` Alex Morgan ` and account display name supplies `Alex Morgan`, with no project or repository-context evidence supporting that group
- **THEN** the selector contains one `Alex Morgan` option whose hint identifies both sources
- **AND** it retains its Git-priority position and repeated source labels are not duplicated
- **AND** any associated contact records remain attached to that group

#### Scenario: Distinct spellings are preserved

- **WHEN** sources supply `Alex Morgan`, `alex morgan`, and `Alex  Morgan`
- **THEN** those remain separate options rather than silently rewriting the names

#### Scenario: Reject unsafe or invalid discovered values

- **WHEN** a discovery candidate is blank after trimming, has invalid encoding or control characters, or fails its field's content validation
- **THEN** it is not displayed or accepted as a suggestion
- **AND** discovery continues without warning, retaining independently valid name/contact fields

#### Scenario: Git lookup fails or stalls

- **WHEN** Git is missing, configuration cannot be read, or lookup exceeds the shared execution budget
- **THEN** discovery silently tries the local-account fallback
- **AND** a timed-out Git child is terminated and reaped without reading terminal input
- **AND** any names already found remain available

#### Scenario: No usable identity is available

- **WHEN** all discovery sources are absent, fail, or yield unusable names
- **THEN** the Author text prompt starts empty, with no author selector, warning, or invented author
- **AND** Enter omits author and bypasses both contact steps

#### Scenario: Automation does not discover or infer an author

- **WHEN** init selects flag-only execution despite project author files, discoverable local identity, and available authenticated GitHub access
- **THEN** it performs no author/contact lookup or identity questions and no project-author reads or repository-context reads for ranking
- **AND** it does not probe for `gh`, inspect authentication, or make network requests
- **AND** absent author stays absent and explicit author components are interpreted and validated without consulting local identity

#### Scenario: Non-executing and rejected invocations do not look up identity

- **WHEN** help, version, an argument-usage failure, or a failed initial target check stops init
- **THEN** no author or contact discovery occurs

#### Scenario: Missing name suggestion does not suppress author preparation

- **WHEN** guided init passes its safety and schema checks but supplies no directory-name suggestion
- **THEN** author discovery starts once before the empty required Name prompt
- **AND** it remains bounded and does not infer a layer name from author evidence

### Requirement: Prepare author suggestions during earlier input and bound visible waiting

Eligible guided init MUST start one read-only preparation attempt before displaying
Name, after interaction selection, target preflight, schema readiness, and
optional directory-name suggestion derivation. Absence of a suggestion MUST NOT
prevent preparation or the Name prompt. It MUST NOT await optional discovery before
displaying Name. Preparation MUST continue while Name is answered or retried,
without restarting work or consuming the additional Author-step wait allowance.
Local and optional GitHub source work MUST be able to progress independently;
neither lane MUST wait for the other before beginning. Resource use MUST be
bounded rather than spawning an unbounded worker for every candidate.

Preparation MUST have a 15-second lifetime from its start. Owned external source
operations MUST respect that deadline even if Name remains active. Separately,
entering the Author step MUST start a maximum 1,500 ms additional wait allowance
when preparation is still pending. Work MUST stop being awaited at completion,
the preparation deadline, or the Author deadline, whichever occurs first. Time
before Author MUST NOT count against its additional wait allowance. Requests,
pages, partial results, and Name retries MUST NOT reset either deadline. An
attempt already complete or expired before Author MUST be used immediately,
without a new lookup, artificial delay, or loading indicator. Git's 500 ms source
guard MUST remain independent and MUST NOT extend either effective deadline.

During an actual Author wait, the foreground MUST use a native cliclack loading
indicator on standard error with `Finding author suggestions…`. Its meaning MUST
remain clear without colour or animation. No indicator or background status
messages MUST compete with the active Name prompt. No minimum display duration
MUST delay ready results. The indicator MUST be cleared before displaying Author
or reporting cancellation/failure, without a synthetic completion success or
timeout warning for optional discovery.

Escape and Ctrl-C during this wait MUST cancel the whole guided invocation with
the established nonzero/no-files-changed outcome and one cancellation report,
not skip to Author or emit a duplicate generic error. Cancellation handling MUST
be provided by the foreground wait; drawing/cancelling a spinner MUST NOT be
assumed to detect keyboard cancellation. Only one foreground owner MUST read
terminal input or render prompts/progress at a time. Workers MUST NOT read
terminal answers, print output, render indicators, or change project/identity
files. Unexpected wait/terminal failures MUST remain errors rather than be
treated as unavailable names.

Usable candidates MUST be published incrementally and retained independently of
source completion order. At completion or either deadline, the foreground MUST
close collection and freeze one snapshot before opening Author. Grouping and
source priority MUST apply to this snapshot, not to worker completion order.
Late results MUST NOT add/reorder choices, change the initial selection, reopen
prompts, or alter an accepted/skipped author. Empty snapshots MUST use the shared
optional Author text prompt; partial snapshots MUST retain every already
validated name without waiting for a timed-out source.

The preparation handle MUST cancel unneeded work, prevent new calls/pages, and
terminate/reap owned subprocesses on either deadline, Name cancellation, wait
cancellation, prompt failure, or session exit. Worker shutdown MUST NOT introduce
an unbounded foreground join. Non-interruptible local platform calls MUST be
isolated from the foreground wait with bounded worker count and closed result
publication after cancellation/cutoff; their eventual completion MUST NOT restart
work, print output, or affect prompts. Internal schema setup MUST be checked
before workers or Name, preserving the existing fail-before-prompt guarantee.
Flag-only and early-exit paths MUST start no preparation, timers, or workers.

#### Scenario: Results are ready while Name is being answered

- **WHEN** discovery completes while the developer is answering Name
- **THEN** Name input is not blocked or accompanied by a spinner
- **AND** Author uses the ready snapshot immediately with no loading indicator or extra delay

#### Scenario: Fast Name entry leaves a short residual wait

- **WHEN** the developer reaches Author 200 ms after preparation starts and discovery remains pending
- **THEN** a cliclack loading indicator appears for up to an additional 1,500 ms, unless completion or the lifetime limit occurs first
- **AND** the earlier 200 ms is not deducted from that visible-wait allowance

#### Scenario: Longer background preparation is useful rather than prematurely timed out

- **WHEN** discovery completes after three seconds and the developer spends four seconds answering Name
- **THEN** those results remain available at Author without having been discarded by a 1,500 ms launch-time GitHub timer
- **AND** Author opens without a lookup wait

#### Scenario: The preparation lifetime expires before Author

- **WHEN** preparation remains unfinished for 15 seconds while Name is still active
- **THEN** owned subprocesses are stopped, already validated results are retained, and Name remains usable
- **AND** reaching Author later uses those results immediately without restarting discovery or waiting again

#### Scenario: Partial results survive a visible-wait timeout

- **WHEN** the Author allowance expires while one source remains pending and other sources have supplied names
- **THEN** the indicator is cleared and the frozen partial choices are shown without a warning
- **AND** pending work is cancelled rather than extending the wait

#### Scenario: Source completion races with the cutoff

- **WHEN** a source finishes around the snapshot cutoff
- **THEN** its candidate is included only if published before collection closes
- **AND** any later result cannot change the displayed choices or default

#### Scenario: Name validation retry does not restart preparation

- **WHEN** the developer corrects an invalid Name answer
- **THEN** the same preparation attempt continues within its original lifetime
- **AND** no duplicate lookup or timer reset occurs

#### Scenario: Cancel Name while lookups are active

- **WHEN** the developer cancels at Name with background source operations running
- **THEN** the preparation handle closes, owned subprocesses are terminated/reaped, and no Author prompt, late output, or file creation occurs
- **AND** cancellation retains its single established report and nonzero exit

#### Scenario: Cancel during the visible loading indicator

- **WHEN** the developer presses Escape or Ctrl-C while waiting at Author
- **THEN** the indicator is cleared, pending work is cancelled, and init reports cancellation once and exits nonzero
- **AND** no author fallback prompt or layer manifest is created

#### Scenario: Disabled colour or basic terminal feedback

- **WHEN** a guided Author wait occurs without colour or animation support
- **THEN** the loading message still explains the wait and cancellation remains available
- **AND** the same deadlines, snapshot rules, and cleanup apply

#### Scenario: Required Name without a default retains bounded preparation

- **WHEN** Name has no suggestion and the user submits an empty answer, retries or cancels
- **THEN** Name remains responsive and the original preparation deadline is unchanged
- **AND** cancellation cleans up owned work and creates no file

### Requirement: Read project-declared authors before identity suggestions

Guided discovery MUST read directly declared authors from the init directory's
`package.json`, `Cargo.toml`, and `pyproject.toml`, once each, after successful target
preflight and schema readiness. These candidates MUST precede all machine/account
identity and GitHub membership suggestions. All supported files present MUST be
considered; differing declarations MUST remain choices, not cause an error.

Supported author forms MUST be limited to:

- `package.json` `author`: an object with a string `name`, or npm's documented
  person string with a name and optional `<email>` and `(URL)` components.
  Retain associated object/shorthand email and URL separately from the name.
- `Cargo.toml` `[package].authors`: each string in the authors array, with an
  optional trailing `<email>` component, retained with that entry's name.
- `pyproject.toml` `[project].authors`: each entry's string `name` and optional
  string `email`, associated only within that entry. No author URL is inferred.

Documented person-string contact syntax MUST be removed when extracting the
declared name, while valid contacts remain on its source record. Explicit
object/table name fields MUST NOT be interpreted as person-string shorthand.
Missing/blank names, email-only entries, malformed or ambiguous shorthand, and
unsupported author/name types MUST contribute no candidate. Invalid optional
contacts MUST NOT remove an independently extractable valid name or other contact.
Names MUST NOT be guessed from email addresses. Each accepted author entry MUST
be a separate candidate, never concatenated with other entries. Extracted names
and contacts MUST use their corresponding maintained schema definitions, discovery
normalization, and grouping rules. Invalid array entries MUST be skipped
independently without discarding valid entries. Source hints MUST identify the
filename and field.

Reads MUST be limited to regular non-symlink files at those exact paths in the
init directory, with a maximum of 1 MiB per file. Missing, unreadable, oversized,
invalidly encoded, or syntactically malformed files MUST be skipped silently
without changing any existing file or discarding candidates from other sources.
Discovery MUST parse the files as data directly, without requiring their package
managers or validating the entire ecosystem project. It MUST NOT execute project
configuration, build backends, package managers, or build tools; search parent,
child, or dependency projects; follow symlinks or workspace references; or resolve
dynamically generated author values.

Discovery MUST NOT read contributors, maintainers, copyright notices, npm author
preferences, `[workspace.package].authors`, inherited Cargo author tables, or
tool-specific Python author fields in this increment. Directly listed Python
author entries MUST remain usable even if a backend could extend them dynamically;
discovery MUST NOT run that backend. Existing deprecated Cargo authors declarations
MUST remain usable as suggestions without updating or warning about the project.
Project homepage, repository URL, and other project-level fields MUST NOT be
treated as author contact details.

A project-declared author MUST be eligible for initial selection regardless of
whether it names a person, team, or organisation. GitHub membership alone MUST
NOT override that project's attribution. Grouping a project name with GitHub
membership or identity sources MUST retain its project-priority position and
eligibility. The developer MUST still select a single name, enter another, or skip;
discovery MUST NOT silently write every declared author or attach all its contacts
without contact selection. Flag-only execution and early-exit paths MUST perform
no project-author discovery reads.

#### Scenario: Existing project author precedes current developer identity

- **WHEN** `package.json` declares `Example team` and Git/system/GitHub profile sources name the current developer
- **THEN** `Example team` is listed first and initially selected, with its project source identified
- **AND** the current developer's names remain available as alternatives

#### Scenario: npm author object and shorthand extract names

- **WHEN** a supported `package.json` author is an object with `name` or a person string such as `Alex Morgan <alex@example.com> (https://example.com)`
- **THEN** discovery extracts the declared name separately and retains valid contacts on that declaration's record
- **AND** missing names and email-only author data are not converted into names

#### Scenario: Cargo and Python author arrays offer separate choices

- **WHEN** `[package].authors` or `[project].authors` directly lists several usable names and optional emails
- **THEN** each distinct extracted name is offered individually in declaration order within its file
- **AND** emails stay associated with their own entries, invalid entries are skipped, valid entries remain, and names are not joined into one author

#### Scenario: Multiple project files disagree

- **WHEN** `package.json`, `Cargo.toml`, and `pyproject.toml` declare different usable authors
- **THEN** all are offered before identity suggestions, in the stable project-file order
- **AND** no declaration is hidden or reported as a conflict

#### Scenario: A project name also appears in other sources

- **WHEN** the same normalized name appears in two project files, Git, and GitHub
- **THEN** one option identifies all contributing sources and retains its earliest project position
- **AND** differing valid contacts remain alternatives rather than replacing one another

#### Scenario: A project explicitly credits an organisation

- **WHEN** a project author field declares an organisation name also returned by GitHub membership lookup
- **THEN** the grouped name remains eligible for initial selection because the project explicitly credits it
- **AND** it is not treated as a membership-only suggestion

#### Scenario: Malformed or unsafe project entries are best-effort failures

- **WHEN** one project file is missing, unreadable, oversized, malformed, invalidly encoded, a symlink, or not a regular file
- **THEN** that file contributes no author and produces no warning
- **AND** other project files and identity sources are still considered without modifying existing files

#### Scenario: Inheritance and unrelated attribution do not trigger broader discovery

- **WHEN** author data exists only in Cargo workspace inheritance, Python dynamic/tool-specific metadata, contributors/maintainers, or parent/child/dependency projects
- **THEN** discovery does not use that data or search/execute anything to resolve it
- **AND** explicitly listed supported author entries remain usable

#### Scenario: Project-author discovery never invokes project tools

- **WHEN** guided init reads project author metadata
- **THEN** no package manager, build backend, project hook, or executable configuration is run
- **AND** absent package-manager executables do not prevent direct parsing or init

### Requirement: Discover optional GitHub names through existing gh authentication

Guided discovery MUST attempt optional read-only GitHub lookup through `gh` when
the executable is available, using only its existing authentication. It MUST use
one host: a non-empty `GH_HOST` when supplied, otherwise `github.com`, passed
explicitly to each request. It MUST use the account/token selected by `gh` for
that host, without enumerating other accounts or hosts, switching accounts,
extracting credentials, inferring a host from repository remotes, or launching
login or permission-refresh commands. Prompts MUST be disabled and stdin
disconnected for child processes.

A successful authenticated-user lookup MUST contribute the profile's usable
display name, falling back to its usable login when the display name is absent or
invalid. Source hints MUST identify the actual account login and host. After a
successful profile lookup, discovery MUST attempt accessible organisation names
for that same authenticated viewer, preferring each organisation's usable display
name and otherwise its usable login. If profile authentication fails, organisation
lookup MUST be skipped. Responses for a different viewer MUST be ignored rather
than mixed into the first account's choices. The free-text profile company field
MUST NOT be treated as an organisation membership.

The existing authenticated profile request MUST retain usable declared website
and profile URL and include its response headers without another request. The
GraphQL page query MUST request the matching viewer's website/profile URL and
organisations' public email, website URL, and profile URL. It MUST request viewer
public email only when the profile response's `X-OAuth-Scopes` header advertises
`user`, `read:user`, or `user:email`. Missing, empty, or unrecognised scope evidence
MUST omit only viewer email; it MUST NOT suppress organisation discovery, prompt
for permissions, launch an authentication probe, or retry a rejected query.
Credentials without advertised classic scopes MAY therefore omit viewer email
even if the field would be accessible. REST `/user` email MUST remain excluded,
and unrequested viewer email MUST NOT be attached. Organisation lookup MUST fetch
at most 100 records per page, not issue a separate detail request per organisation.
Further pages MUST be requested only while the shared budget remains. Usable
complete records from successful pages MUST survive later page failure/timeout.
Missing, null, or invalid contacts MUST NOT discard independently usable names or
other contacts. Public viewer email MUST be attached only after the viewer login
matches the earlier profile.

Profile and organisation candidates MUST use shared normalization, schema-backed
field validation, and cross-source grouping. Hints MUST distinguish profile from
organisation and identify login/host and the actual contact source field. Tokens,
raw API responses, membership records, and unrelated profile data MUST NOT be
displayed or stored. Public contact values MUST be displayed only as their own
labelled choices, and written only after explicit selection or entry. Declared
website MUST precede profile URL within a record, with both retained when distinct.
A scheme-less/invalid website MUST be discarded independently. If a profile URL
is missing, discovery MUST use a validated selected-host/login construction or
omit it, not guess an unrelated website. API resource URLs MUST NOT be offered
as profile URLs.

All `gh` subprocesses and organisation pages MUST share the preparation attempt's
15-second lifetime and, once Author is reached, its additional 1,500 ms wait
deadline. A separate 1,500 ms timer MUST NOT expire GitHub lookup while Name is
being answered. No request or page MUST reset these deadlines. Captured output
MUST be bounded. Timeouts/cancellation MUST terminate and reap the child, with no
retry or persistent response caching. Missing `gh`, missing/expired credentials,
offline operation, API errors, rate limits, insufficient permissions, and token/SSO
policy limitations MUST be silent and non-fatal. They MUST NOT discard usable
local or previously validated GitHub candidates or trigger authentication/permission
questions. An empty organisation result MUST NOT be reported as proof that the
user has no memberships. Flag-only execution MUST NOT attempt any of this lookup.

A group supported solely by GitHub membership, without corroborated repository
context, MUST NOT be the initial author selection. Membership MUST NOT be treated
as evidence of this layer's authorship or ownership. A group also supported by a
project declaration or developer-identity source MUST remain eligible on that
independent basis, including project-declared organisations. A matching repository
organisation MUST follow the contextual-ranking requirement without changing the
selected host, discovery requests or contacts. Only the selected name and
explicitly accepted contacts MUST be written as an author object;
account/membership records and hints MUST NOT be persisted. Discovery MUST NOT
enumerate private email addresses, call GitHub's email-list API, request new
permissions, construct noreply email addresses, scrape websites, or infer
email/website from names or domains.

#### Scenario: GitHub profile and Git author differ

- **WHEN** the active GitHub profile has a usable name different from the local Git author
- **THEN** both names are offered, with Git before GitHub and each source identified
- **AND** no Git setting or GitHub profile is changed

#### Scenario: GitHub profile name falls back to login

- **WHEN** the authenticated profile has no usable display name but has a usable login
- **THEN** the login is offered as the personal candidate with account and host identified
- **AND** its contacts remain associated with that record, not a guessed display-name alias

#### Scenario: GitHub and local names are grouped together

- **WHEN** the same normalized name is supplied by Git and the authenticated GitHub profile
- **THEN** it appears once with both source hints, retaining its Git-priority position and both sources' contact alternatives

#### Scenario: Accessible organisations are explicit alternatives

- **WHEN** organisation lookup returns accessible memberships
- **THEN** each usable display name or login fallback remains available with an organisation/login/host hint, ordered under the contextual-ranking requirement
- **AND** free-text company is not added as an organisation and contacts stay associated with their returned organisation

#### Scenario: Only GitHub membership names are available

- **WHEN** discovery finds usable organisation names but no project-declared or developer-identity candidate and no corroborated repository organisation
- **THEN** the selector still lists those names, Enter another author, and Skip
- **AND** Enter another author is initially selected, not an organisation

#### Scenario: A name has both personal and organisation sources

- **WHEN** an organisation name is identical after normalization to a developer-identity candidate
- **THEN** they are one choice with both sources identified and associated contacts retained
- **AND** it remains eligible for initial selection because of its developer-identity source

#### Scenario: One host and credential selection are honoured

- **WHEN** `GH_HOST` selects a host and `gh` has multiple configured accounts or hosts
- **THEN** requests explicitly target only that host using its currently selected credentials
- **AND** hints identify the returned profile rather than assuming Git identity or querying other accounts

#### Scenario: Default host is explicit

- **WHEN** `GH_HOST` is unset or empty
- **THEN** optional requests explicitly target `github.com` without inferring another host from Git remotes

#### Scenario: Viewer identity changes during lookup

- **WHEN** a GraphQL response identifies a viewer different from the earlier profile response
- **THEN** its contacts and organisations are ignored rather than mixing accounts
- **AND** earlier valid candidates are preserved

#### Scenario: Missing gh, authentication, or connectivity

- **WHEN** `gh` is unavailable, unauthenticated, has expired credentials, or cannot reach GitHub
- **THEN** init silently retains local choices or uses the shared empty Author input when none exist
- **AND** no login, permission request, warning, or authentication retry occurs

#### Scenario: Organisation access is restricted

- **WHEN** profile lookup succeeds but organisation lookup fails, lacks permissions, or returns no memberships
- **THEN** profile and local choices remain usable without requesting extra permissions
- **AND** no claim is made that the user belongs to no organisations

#### Scenario: Membership permission does not include viewer email permission

- **WHEN** existing authentication permits the parent organisation query but its profile response advertises no `user`, `read:user`, or `user:email` scope
- **THEN** discovery omits viewer email from the query and still offers accessible organisation names and their valid public contacts
- **AND** profile websites/URLs and other sources' emails remain available, with no private REST email, new requests, query retries, authentication changes, or permission prompts

#### Scenario: Token scope evidence is unavailable

- **WHEN** the profile response has no usable `X-OAuth-Scopes` header, including credentials that do not advertise classic scopes
- **THEN** discovery conservatively omits viewer email while retaining profile names/URLs and attempting organisation lookup
- **AND** accepted-scope headers and body text are not treated as evidence of granted permissions

#### Scenario: Existing token explicitly permits public viewer email

- **WHEN** the existing profile response advertises `user`, `read:user`, or `user:email`
- **THEN** the same paged query also requests public viewer email and attaches a valid value only to the matching earlier profile
- **AND** no additional request or permission change occurs

#### Scenario: A later organisation page fails

- **WHEN** earlier pages supplied usable records and a later page fails or exceeds the shared deadline
- **THEN** earlier names and validated contacts remain available and paging stops without retries
- **AND** the budget is not reset and no per-organisation detail requests are made

#### Scenario: A gh process stalls

- **WHEN** a `gh` process reaches the effective preparation or Author-wait deadline
- **THEN** it is terminated and reaped, no further GitHub processes run, and earlier usable records remain available

#### Scenario: Select an organisation without persisting its membership data

- **WHEN** the developer selects an organisation and completes its optional contact steps
- **THEN** the author object contains only the selected name and accepted contacts, without login/host hints or membership metadata
- **AND** name selection proceeds to Author email, not directly to Description

#### Scenario: Public email and alternative URLs

- **WHEN** a selected GitHub source has an accessible public email, a valid website, and a distinct valid profile URL
- **THEN** its email is offered and both URLs appear with website before profile URL
- **AND** no contact is written merely because the author name was selected

#### Scenario: Public email is absent

- **WHEN** a GitHub source has no usable public email but may have private account emails
- **THEN** it contributes no email suggestion, without email-list requests or permission prompts
- **AND** URL suggestions, other sources' email choices, and empty custom entry remain available

### Requirement: Establish guided init with the Hydragen session identity

After location, occupied-path, and schema setup checks succeed, guided init MUST
show the Hydragen identity once before its questions. It MUST use the selected
dense 16-column by 8-row braille motif from a maintained implementation asset
outside `openspec/`, without stretching or adding spaces between its characters.
The motif grid MUST have no extra left indent; its two leading blank braille
cells provide the visible two-cell inset. There MUST be one ordinary space
between the motif grid and the text, which starts in column 18.

The title on motif row 3 MUST be bold `Hydragen`, followed by two spaces and a
dimmed `v`-prefixed actual executable version. Row 5 MUST show bold, accented
`INIT`. Row 6 MUST show `Initialise a layer` in the normal foreground without
bold or dimmed styling. The motif MUST use the operation accent. When terminal
width is unknown, cannot accommodate the side-by-side composition, or `TERM` is
`dumb`, the opening MUST use text-only product/version and operation context
without a distorted motif or truncated text.

Flag-only init, help, version, argument-usage failures, and preflight failures
MUST NOT show the branded session opening. A question, validation retry,
cancellation, or completion MUST NOT repeat it. A long-running foreground session
can justify this identity in a future command; this requirement MUST NOT add a
watch command or change the existing input-route policy.

#### Scenario: Guided opening at an accommodating width

- **WHEN** guided init passes its preflight checks and the terminal accommodates the selected composition
- **THEN** its stderr opening uses the selected motif, actual version, exact text positions, and styling roles once
- **AND** it proceeds to the existing guided questions without an extra generic intro

#### Scenario: Narrow or basic terminal

- **WHEN** guided init starts in a terminal too narrow for the side-by-side opening or a basic terminal
- **THEN** it uses a readable text-only product/version and operation opening
- **AND** it neither distorts the motif nor truncates the operation description
- **AND** prompt eligibility and input behaviour remain unchanged

#### Scenario: One-shot or rejected invocation

- **WHEN** init is flag-only, help/version is requested, or invocation/preflight checks reject the command
- **THEN** it does not print the branded opening
- **AND** it retains the relevant compact result or diagnostic

### Requirement: Use cliclack selectively with consistent interaction states

Guided init MUST continue using cliclack for editing, selectors, validation
retries, and cancellation rather than a replacement prompt renderer. Branding,
guided input, and output styling MUST be independent choices. Flag-only init
MUST NOT start a prompt or session frame merely to use a feedback component.

The active question MUST use a bold label and accented marker. Submitted values
and connecting rails MUST recede while remaining readable. Optional annotations
MUST be subdued and submitted skips MUST retain their dimmed italic `Skipped`
treatment. The selected format MUST be accented and other choices readable.

Rejected input MUST use the red-cross error pairing (`✕` where supported), with
a red frame and correction message rather than a red warning triangle.
Cancellation MUST use red cancellation feedback (`■` where supported).
Supported cliclack theme hooks MUST make these presentation adjustments without
changing validation, editing, input preservation, or retry behaviour.

#### Scenario: Correct rejected input in place

- **WHEN** a guided metadata answer is rejected
- **THEN** its marker, frame, and correction feedback use the red error treatment
- **AND** the current answer remains available to edit, without a separate command-level failure announcement
- **AND** correcting the answer continues the guided flow with no early layer manifest creation

#### Scenario: Colour-disabled guided interaction

- **WHEN** guided input is eligible but colour is disabled
- **THEN** labels, correction instructions, and cancellation wording retain their meaning without colour
- **AND** guided eligibility, input validation, and cancellation safety do not change

### Requirement: Present parser failures through the shared error style

Root and subcommand parser failures MUST use one shared presentation route, not
per-command style exceptions. Eligible terminal output MUST use the existing red
`✕ Error:` headline and normal-foreground details without a branded opening or
guided-session frame. Plain output MUST retain meaningful `Error:` wording,
usage, and correction information without ANSI or decorative status icons.

Eligibility MUST follow the shared policy: all standard streams are terminals,
CI is disabled, TERM is not dumb, and no nonempty NO_COLOR or CLICOLOR=0 disable
is present. Explicit disables and CI/redirect gates MUST win over forced colour.
Global `--non-interactive` MUST affect questions, not otherwise eligible styling.
Usage errors MUST use stderr and retain clap's nonzero usage status, ordinarily 2.
Operational errors MUST retain their established status and follow the shared
operational diagnostic requirements below.

#### Scenario: Parser errors share terminal presentation

- **WHEN** root, init, or add rejects a missing argument, unknown option/command, invalid value, or conflicting arguments in an eligible terminal
- **THEN** one red cross error headline is shown with readable normal-foreground details
- **AND** stderr carries the failure without prompts, branding, or a stdout result

#### Scenario: Usage failures in automation

- **WHEN** a parser failure occurs with CI, any redirected standard stream, a dumb terminal, or explicit colour disabling
- **THEN** output remains plain even when colour is forced
- **AND** stderr and the nonzero usage status remain unchanged

#### Scenario: Non-interactive terminal error

- **WHEN** a parser failure occurs in an otherwise eligible terminal with global `--non-interactive`
- **THEN** it uses shared compact error styling without asking questions

### Requirement: Explain invalid invocations using clap's command context

Clap MUST remain responsible for parsing and argument validity. The shared
presentation adapter MUST preserve useful argument names, supplied values,
allowed choices, available suggestions, usage, and help hints from its structured
diagnostics rather than replace every failure with a generic message. It MUST NOT
infer error meanings by matching human-readable parser error text or introduce a
second parser. Unsupported error-context shapes MUST still produce a safe useful
fallback rather than panic or accidentally execute the command.

An add invocation without a source MUST clearly explain that at least one source
is required, show relevant usage, one valid explicit-local-path example, and a
hint for `hydragen add --help`. This MUST remain a prompt-free usage failure,
not a full unsolicited help dump, project check, or implicit empty add operation.

#### Scenario: Add has no source

- **WHEN** add is invoked without sources, including with only a global interaction flag
- **THEN** stderr explains the missing source with usage, an example, and an add-help hint
- **AND** it exits nonzero without asking questions or performing layer discovery

#### Scenario: Invalid format retains correction context

- **WHEN** init receives an unsupported format value
- **THEN** the shared error identifies the option and invalid value and retains the supported choices
- **AND** it does not turn the error into a missing-layer or generic failure

#### Scenario: Unknown option retains a useful suggestion

- **WHEN** clap provides a spelling suggestion for an unknown option or command
- **THEN** the shared error retains that suggestion and relevant usage/help context
- **AND** no operation is executed automatically on the user's behalf

### Requirement: Parse arguments before layer discovery and preserve explicit help

All parser failures MUST be handled before current-directory layer discovery,
layer-manifest loading, schema preparation, prompts, or writes. A missing or
invalid layer manifest MUST NOT replace the argument error or produce a duplicate
warning for a command whose syntax was rejected. Only successful operational
parsing MUST allow layer prerequisites to be checked.

Supported explicit help and version invocations MUST remain successful plain
output on their established stream, with no error headline, status icon, branding,
layer discovery, validator setup, prompts, or writes. Existing width-aware help
and accepted help/version forms MUST remain unchanged. A clap help-on-missing-
input failure MUST NOT be treated as a successful explicit help request.

#### Scenario: Missing source outside a layer

- **WHEN** bare add is run where no enclosing layer manifest exists
- **THEN** the missing-source usage error is reported first without searching for a layer

#### Scenario: Valid syntax outside a layer

- **WHEN** add receives a source argument where no enclosing layer manifest exists
- **THEN** normal operational discovery reports the missing current layer manifest
- **AND** it does not report a missing-source usage error

#### Scenario: Help in a directory with invalid duplicate layer manifests

- **WHEN** supported root or subcommand help or version is requested in a directory with invalid or duplicate layer manifest paths
- **THEN** it succeeds with plain help/version output and no layer warnings or errors
- **AND** no files are changed

### Requirement: Keep untrusted parser diagnostic values inert

Untrusted option, argument, supplied-value, and suggestion/context text MUST use
the shared display-only escaping policy before being placed in diagnostic layout.
Raw terminal controls, carriage returns, line feeds, Unicode separator/bidi
controls, and other characters covered by that policy MUST NOT execute or spoof
diagnostic lines. Application-generated layout, width adaptation, and eligible
status styling MUST remain intact. Escaping MUST NOT alter parsing, accepted
argument values, filesystem input, or stored data.

#### Scenario: Unknown option contains terminal controls

- **WHEN** an invalid option or value includes control characters
- **THEN** its diagnostic shows readable escaped text rather than emitting those raw controls
- **AND** generated usage/help line breaks and the shared error style remain intact

#### Scenario: Ordinary Unicode and literal escapes

- **WHEN** a diagnostic value includes ordinary Unicode or literal backslashes
- **THEN** those characters remain understandable and are not repeatedly escaped
- **AND** valid path arguments still reach operational handling unchanged

### Requirement: Normalize parser diagnostics into one optional-block structure

Parser failures MUST use one shared body renderer, not a bespoke missing-source
body alongside framework-formatted bodies. Structured clap facts MUST populate a
presentation model without introducing another argument grammar or interpreting
human-readable framework messages to identify error meanings or command paths.
The sole command-path envelope exception MUST be a narrow match of clap-generated
`Usage: ` metadata against complete trusted canonical command-path boundaries;
semantic error-prose interpretation and hand-written argv scanning remain forbidden.

The body MUST order a consistently punctuated sentence-case headline, optional
context/correction, relevant usage with at most one useful example, and a final
command-specific help hint. Supporting text MUST use a two-space base indent,
one blank line between blocks, and consistent label capitalization including
`Possible values:`, `Tip:`, `Usage:`, and `Example:`. Choice lists MUST NOT use a
separate square-bracket style. Omitted blocks MUST leave no empty labels or filler.
The shared plain/styled routes MUST preserve the same structure and meaning.

Relevant usage and help MUST refer to the erroring command when its identity is
unambiguously verified. Current root/init/add failures MUST be covered, including
value errors for which clap omits Usage context. Unsupported future graph or
context shapes MUST retain explicit unknown ownership and safe general help,
without inventing a root origin or a scoped example. Command-context recovery MUST NOT change accepted arguments,
execute operations, perform layer discovery, or reclassify which parser failure
occurred. Untrusted fields MUST retain the established display escaping. Unknown
context/fallback failures MUST preserve safe useful information without exposing
framework debug names as the ordinary user interface.

Explicit help MUST retain its own plain documentation layout. Operational
failures MUST retain existing safety/state information and MUST NOT acquire
irrelevant parser usage/examples merely to fill a template.

#### Scenario: Missing source and invalid format share organization

- **WHEN** bare add and init with an invalid format produce different error facts
- **THEN** both use the same section order, indentation, punctuation, and label conventions
- **AND** invalid format shows normal `Possible values:` and `Tip:` lines before usage/example and init-specific help
- **AND** missing source omits unnecessary context while retaining its useful add example and add-specific help

#### Scenario: Command context is retained for value failures

- **WHEN** a parser error lacks framework-generated usage context
- **THEN** current supported root/init/add cases still receive the correct command-specific usage/help
- **AND** a value resembling a command or a later command token cannot redirect the diagnostic context
- **AND** ambiguous or unsupported future cases retain unknown ownership and safe general help rather than inventing an origin

#### Scenario: Future error kinds follow the shared contract

- **WHEN** another command or parser failure is added
- **THEN** it uses the same shared layout and family-level style checks
- **AND** content-specific choices, suggestions, or examples do not introduce another rendering template

### Requirement: Explain a missing current layer directly

When add's ancestor search finds no current layer manifest, CLI output MUST use
`No layer manifest found in this directory or its parents.` as the problem, followed
by the tip `Run this command from an existing layer directory, or run 'hydragen init'
in the directory you want to use as a layer.` and `No files were changed.` in
separate blocks. The tip MUST use the `Tip:` label and two supporting lines, with
the second beginning `'hydragen init'`. Supporting text MUST retain the shared
two-space indent and normal foreground.

This single prerequisite diagnostic MUST omit the absolute invocation path,
counted generic add headline, numbered current-layer group, and separate search
paragraph. It MUST remain a nonzero operational stderr failure, without prompts,
writes, or irrelevant usage/examples. Match structured error facts, not prose.

Search behaviour, parser-first priority, shared plain/styled controls, and other
failures' source groups, actionable paths, warning order, and write-state meaning
MUST remain unchanged. The underlying structured missing-current error MUST retain
its invocation path even though this CLI diagnostic omits it.

#### Scenario: Source supplied outside any layer

- **WHEN** add receives a source but no supported layer manifest exists in the invocation directory or any parent
- **THEN** it reports the concise missing-layer headline, the two recovery options, and one no-files-changed statement
- **AND** neither a path paragraph nor a numbered failure wrapper is printed
- **AND** it exits with the existing operational failure status on stderr without creating files

#### Scenario: Other operational failures still identify the affected source

- **WHEN** a selected layer manifest is invalid or supplied dependencies fail verification
- **THEN** their source groups when multiple failures occur, useful diagnostic paths, warning order, and no-change information remain available

### Requirement: Compose all current CLI errors through shared conventions

Root, init and add diagnostics MUST share concrete sentence-case punctuated
problems, optional useful context/recovery, consistent labels and block spacing,
and truthful operation state. Compact diagnostics MUST use shared structured
composition rather than per-command multiline layout strings or interpreted
English `Display` text. Guided field rejection and cancellation MUST retain
cliclack interaction while following the same clarity and terminology rules.

The compact body MUST use a two-space supporting indent, one additional two-space
level for source-group content, one blank line between blocks, and `Tip:` for
actionable correction. Optional blocks MUST omit filler. Parser usage/example/help
MUST retain the existing parser contract and MUST NOT become required operation
sections. Only an eligible headline MUST use error colour; plain output MUST
preserve structure and meaning without decorative status icons.

#### Scenario: Parser and operational failures are reviewed together

- **WHEN** root/init/add parser, prerequisite, verification, edit and reporting errors are rendered
- **THEN** shared conventions govern labels, spacing, indentation, problem and recovery
- **AND** operational failures do not acquire irrelevant usage/examples/help
- **AND** existing help/version and approved missing-current-layer output remain unchanged

#### Scenario: Field-local rejection remains an interaction

- **WHEN** a guided field answer fails schema validation
- **THEN** the existing field-local cliclack rejection identifies the field and a schema-appropriate correction
- **AND** optional-field skip instructions, retry, no-early-write and cancellation behaviour remain intact

### Requirement: Present single failures directly and batches by source

A single operational failure MUST lead with its concrete problem and identify
the affected source or declaration when necessary, without a generic count or
numbered group. Multiple dependency failures MUST use a concise failure summary
and separate source-labelled groups in the existing failure order. Labels MUST
distinguish supplied sources, existing declarations and the current layer.

Groups MUST NOT use redundant outer numbering or ordinary positional prefixes.
An occurrence position MUST be retained only when needed to distinguish otherwise
ambiguous labels. Every independent failure MUST remain represented. The summary
MUST count failures without claiming they are all new dependency additions.

#### Scenario: One supplied directory has no layer manifest

- **WHEN** add verifies a supplied existing directory `../layer-b` with no supported layer manifest
- **THEN** the headline is `No layer manifest found in '../layer-b'.`
- **AND** the tip offers choosing an existing layer directory or running `hydragen init` in `../layer-b`
- **AND** no generic counted headline, numbered source wrapper or redundant absolute path is printed
- **AND** one no-files-changed result is retained

#### Scenario: Existing and supplied failures form one ordered report

- **WHEN** direct existing declarations and supplied sources independently fail
- **THEN** all failures retain their established order and distinct source roles
- **AND** one concise summary and source groups replace redundant numbering
- **AND** duplicate visible labels remain distinguishable without merging failures

### Requirement: Display concise paths without losing source context

CLI diagnostics MUST prefer original supplied or stored reference spelling when
it unambiguously identifies a dependency source. Resolved directory identity MUST
remain separate from reference spelling. Relative sources MUST remain based on
the selected declaring layer manifest's directory, not invocation cwd.

The CLI MUST explain the declaring base when needed to interpret references,
using existing context only. Formatting MUST NOT add filesystem/network work,
rewrite accepted/stored paths, blindly reduce paths to basenames, or edit opaque
error text to shorten paths. Actionable file/field/line locations, conflict
identities, symlink refusal paths, and exact staging/cleanup paths MUST remain.

#### Scenario: Nested invocation uses the declaring directory

- **WHEN** add is invoked below the declaring directory and reports a relative-source failure
- **THEN** the supplied spelling is retained and the resolution base is made clear
- **AND** lookup, storage and discovery rules remain unchanged

#### Scenario: Aliases and genuine conflicts retain identity

- **WHEN** different spellings or symlink aliases name one resolved directory
- **THEN** presentation does not imply they are distinct identities or change no-op handling
- **AND** a duplicate-existing-declaration diagnostic explains the shared identity without repeating the same resolved path
- **WHEN** a genuine name/source conflict is reported
- **THEN** both relevant references and enough resolved context to distinguish them remain available

#### Scenario: Current and dependency symlinks retain their different policies

- **WHEN** the selected current layer manifest is symlinked
- **THEN** refusal retains its actionable path and regular-file guidance
- **WHEN** a dependency layer manifest is a symlink to a regular file
- **THEN** this presentation change does not introduce a refusal

### Requirement: Tailor recovery to typed error facts

Known typed errors MUST provide a concrete problem, relevant cause/location, and
cause-appropriate recovery where useful. Missing layer manifests, nonexistent
directories, decoding errors, schema content failures, internal schema setup,
permission/I/O errors, name conflicts, unsafe edits and replacement failures MUST
NOT all receive one generic recovery paragraph. Internal setup failures MUST NOT
blame valid input or suggest retrying it as correction.

Adapters MUST preserve useful field/instance paths, parser line/column facts,
flags, applicable schema-derived constraints and underlying causes. They MUST
explain the actual known cause rather than list every possible constraint on the
field. An uppercase-only name failure MUST identify uppercase letters and
lowercase correction, without unrelated punctuation, digits, scope or length
advice. Multiple established causes MUST remain actionable without implying that
one correction fixes independent problems. A name or suggestion problem MUST
identify its actual candidate or final directory component rather than imply the
complete absolute path was submitted as a name; genuine filesystem errors MUST
retain useful path context.

Untrusted data and opaque external/unexpected errors MUST use the existing
display-only escaping boundary without changing accepted arguments or stored
data. Meaning MUST NOT be recovered by matching completed English diagnostic
strings. Content acceptance MUST remain schema-backed; cause-specific explanations
MUST NOT introduce a second validity grammar. Policy-specific explanations MUST
be gated by approved schema evidence and fall back safely if that evidence changes
or a cause cannot be established. An uncertain cause MUST NOT be invented.

These diagnostic relevance rules MUST apply to current and future CLI commands,
including guided, flag-only, plain and styled feedback, without changing shared
layout, streams, statuses, write-state reporting or safety rules.

#### Scenario: Invalid source contents need correction rather than initialisation

- **WHEN** a dependency directory contains a selected layer manifest with invalid syntax or content
- **THEN** its file and useful decoder/schema location or constraint are reported
- **AND** recovery addresses that failure rather than recommending initialisation or a fallback file

#### Scenario: Unknown error payload remains safe and useful

- **WHEN** a failure is opaque or outside the known adapter shapes
- **THEN** a clear generic problem preserves useful escaped cause information
- **AND** controls cannot create terminal actions or spoof diagnostic structure

#### Scenario: Uppercase-only name rejection

- **WHEN** a user explicitly supplies `HT001` as Name or `--name` and the maintained schema rejects its uppercase letters
- **THEN** the diagnostic identifies uppercase letters and lowercase correction, retaining prompt or flag context as appropriate
- **AND** it does not imply the digits are invalid, print unrelated naming rules, or rewrite the value

#### Scenario: More than one established cause

- **WHEN** a rejected name has both uppercase letters and spaces under the approved schema policy
- **THEN** feedback addresses both applicable causes without adding unrelated rules or claiming only one change is needed

#### Scenario: Schema policy changes

- **WHEN** schema evidence no longer approves the known name-policy explanation
- **THEN** content validity still comes from the maintained schema
- **AND** feedback preserves structured failure details instead of using a stale specific explanation

### Requirement: Preserve truthful mutation and reporting state

Diagnostic state MUST come from typed facts and control flow, not message text.
The CLI MUST distinguish no write, possible partial newly created files, failed
replacement with possible staging leftovers, completed creation/replacement, and
completed work whose established fallible completion path returned a write/flush
error. A generic no-files-changed footer MUST NOT be applied to all failures.
Primary and secondary cleanup causes and exact staging paths MUST remain available
with inspection-before-removal guidance.

Deliberate cancellation MUST retain one cancellation report and nonzero exit;
unexpected interrupted I/O MUST NOT be silently suppressed as cancellation.
Warnings MUST retain deduplication and precede dependent failures. Parsing,
validation, filesystem lifecycle, source order, stream/status and terminal/plain
controls MUST remain unchanged. Completion write/flush errors returned by the
established fallible reporting path MUST remain fatal/stateful. Warning/error
diagnostic delivery MUST retain existing best-effort handling without new
propagation or status changes; warning delivery failure MUST NOT change
completed-write status. Successful output calls MUST NOT imply guaranteed receipt.
No descriptor precheck, terminal reopening or rollback is introduced.

#### Scenario: Creation can leave a partial new file

- **WHEN** an init write fails after exclusive creation
- **THEN** the diagnostic does not claim that no files changed
- **AND** it identifies the affected file and preserves the actual failure

#### Scenario: Replacement and cleanup both fail

- **WHEN** replacement fails and staging cleanup also fails
- **THEN** the selected layer manifest is reported as not replaced
- **AND** both causes and the exact staging path are preserved with safe inspection advice
- **AND** the message does not imply no filesystem changes or unconditional deletion safety

#### Scenario: Feedback fails after a completed write

- **WHEN** creation or replacement completes but the established fallible completion write/flush path returns an error
- **THEN** the command exits nonzero and attempts a diagnostic stating that the layer manifest was already created or updated
- **AND** it retains the delivery cause without claiming cancellation or no changes, even if stderr delivery is unavailable

### Requirement: Make new errors inherit the diagnostic contract

Maintained developer guidance MUST define shared composition, path context,
recovery, state and display-trust rules plus a new-error checklist. New known
typed variants MUST receive a deliberate presentation decision where exhaustive
matching is practical, and opaque failures MUST retain a safe fallback.

Family-level tests MUST distinguish universal style/security rules from parser-
specific sections and retain behavioural/filesystem assertions. Review MUST
include representative plain/captured and bounded actual-terminal output,
deterministic rare-state failures, and related messages together. Wording review
MUST assess clarity and all four DX goals rather than rely only on snapshots.

#### Scenario: A future command introduces an error

- **WHEN** a new error family or known error variant is introduced
- **THEN** it uses shared conventions and supplies its problem, source/context, useful recovery and known state
- **AND** representative family coverage and a wording review accompany it
- **AND** it does not invent a competing command-local layout or alter input validity for presentation

### Requirement: Present neutral outcomes using shared informational styling

Compact presentation MUST support informational messages as a reusable shared
style, using blue `ℹ` in eligible terminals without an automatic `Info:` prefix.
Supporting lines MUST remain in the normal foreground. Plain output MUST preserve
the existing meaningful wording without colour, an icon or a new label.

Info MUST represent neutral observations rather than imply a new change. It MUST
NOT by itself change an operation's exit status or output channel. Actual
affirmative results MUST retain success styling; warning/error styling and guided
interaction MUST remain unchanged. Existing terminal, CI, redirection,
colour-disable-over-force and `--non-interactive` rules MUST govern info too.

#### Scenario: Neutral compact message in a terminal

- **WHEN** an informational result is rendered in an eligible terminal
- **THEN** it uses the shared blue info icon and headline, without `Info:`
- **AND** supporting lines remain uncoloured and unbranded

#### Scenario: Informational output in automation

- **WHEN** informational output is captured, redirected, in CI, or explicitly colour-disabled
- **THEN** its text remains unchanged without ANSI, status icon or added label
- **AND** its established stream and status are unchanged even when colour is forced

### Requirement: Use literally empty compact diagnostic separators

Compact diagnostic block separators MUST contain no spaces or tabs in both plain
and styled routes. Supporting and source-group indentation MUST remain intact on
nonempty lines. Presentation MUST NOT trim or rewrite user data to obtain empty
separators, and regression assertions MUST NOT normalise away whitespace-only gaps.

#### Scenario: A compact diagnostic has multiple blocks

- **WHEN** a parser or operational diagnostic separates context, guidance or operation-state blocks
- **THEN** each separating line is empty rather than indentation-only
- **AND** nonempty content retains the shared hierarchy and escaped display data

### Requirement: Bound completion reporting guarantees to the established fallible path

The CLI MUST retain fatal/stateful handling of completion write/flush errors
returned by the established fallible reporting path, including the actual cause.
Warning/error diagnostic delivery MUST retain its existing best-effort behaviour;
warning delivery failure MUST NOT change completed-write status. This clarification
MUST NOT introduce new propagation or status changes for diagnostic writes.
A successful output call MUST NOT be represented as proof that a recipient
received the report; the runtime can accept an unavailable standard stream
without returning an error.

This boundary MUST NOT introduce descriptor prechecks, another terminal, mutation
preflight refusal, output rollback or suppression of completion errors returned
by the established fallible path. Existing stream assignments, warning meanings
and nonzero error statuses MUST remain unchanged.

#### Scenario: The completion path returns BrokenPipe after an update

- **WHEN** replacement succeeds and the established fallible completion write/flush path returns BrokenPipe
- **THEN** the command fails and attempts a diagnostic retaining the updated state and delivery cause
- **AND** it does not roll back or claim that no files changed

#### Scenario: Completion reporting fails after creation or a no-op

- **WHEN** the established fallible completion write/flush path returns an error after creation or an all-repeat add
- **THEN** the command exits nonzero and attempts a diagnostic retaining the actual cause
- **AND** that diagnostic distinguishes already-created from unchanged state without claiming cancellation

#### Scenario: Warning delivery fails after completed creation

- **WHEN** creation completes and best-effort warning delivery encounters a stderr write error
- **THEN** warning delivery does not change completed-write status or introduce new error propagation
- **AND** any completion-reporting failure retains its separate established fallible handling

#### Scenario: The runtime silently accepts an unavailable stream

- **WHEN** the output API returns success despite the standard stream being unavailable
- **THEN** the CLI makes no guaranteed-delivery or rollback claim
- **AND** it does not add platform-specific descriptor checks or an alternative terminal

### Requirement: Select optional author contacts from associated source records

After a discovered Author group is selected, each unresolved contact step MUST
use only that group's frozen records. Distinct emails and URLs MUST be grouped
independently by exact equality after discovery trimming, retaining all distinct
actual contact-source hints in stable existing source/declaration order. Grouping
MUST NOT case-fold emails, normalise URI spelling, or merge different name groups.
Equal names with different contacts MUST retain every distinct valid choice.
The email decision MUST NOT filter the group's URL choices.

A field with suggestions MUST use a native cliclack single-choice selector labelled
`Author email (optional)` or `Author URL (optional)`. It MUST list all suggestions,
then `Enter another email` or `Enter another URL`, then `Skip`, initially selecting
the first suggestion even when only one exists. Accepting a suggestion MUST proceed
without a second text/confirmation step. Custom entry MUST open a shared empty
optional text input without default, suggestions, or return to the selector.
With no suggestions, that text input MUST open directly. Empty submission or Skip
MUST omit only that contact. Invalid input MUST receive schema-derived correction
and optional clear-and-Enter guidance; it MUST NOT be silently trimmed or omitted.

Custom author input MUST have no inferred contact suggestions even if its name
equals a discovered name. Contacts already captured from explicit shorthand MUST
be considered supplied and bypassed. Author omission MUST bypass both contact
steps. Cancellation at any displayed step MUST cancel init with its established
single nonzero/no-files-changed report, not become an optional skip.

Contact selectors MUST use the author selector's stable compact comma-separated
source-family summaries on every visible candidate, focused or not, without added
icons or changed wrapping during navigation. Summaries MUST derive only from
structured records supplying that exact contact; full actual field-level hints
MUST remain internal. Native scrolling, wrapping, basic-terminal text, and colour
controls MUST remain intact, without truncation or separate detail rows.
Completed steps MUST show accepted values or `Skipped`, without added suffixes or
action labels. Typed actions and scoped theme state MUST prevent candidate text
from triggering actions or changing later fields/format presentation.

#### Scenario: Equal name with multiple contacts

- **WHEN** project, Git, and GitHub records share an author name but supply different emails and URLs
- **THEN** one author name choice leads to all its distinct valid emails and URLs in their respective steps
- **AND** repeated equal contact values combine only their actual contact-source hints

#### Scenario: One contact suggestion

- **WHEN** one email or URL suggestion is available for the selected group
- **THEN** its selector still offers the suggestion, custom entry, and Skip
- **AND** Enter explicitly accepts that initial suggestion

#### Scenario: Custom name matches a suggestion

- **WHEN** Enter another author is chosen and a discovered name is typed manually
- **THEN** no inferred contact choices/defaults are restored
- **AND** only unresolved empty optional contact inputs appear

#### Scenario: Contact omission and custom entry are independent

- **WHEN** email is skipped or supplied through custom entry for a selected discovered author
- **THEN** URL still offers all the selected name group's valid URL choices
- **AND** empty custom contact submission omits only that contact without reopening its selector

#### Scenario: Missing or invalid contacts degrade independently

- **WHEN** some records have no contact fields or an invalid contact and no valid suggestions remain for a field
- **THEN** that field uses the empty optional text input without warning or invented default
- **AND** independently valid names and the other field's suggestions remain usable

#### Scenario: Contact selectors preserve presentation boundaries

- **WHEN** a contact selector is active, completed, cancelled, scrolled, or followed by another selector
- **THEN** every visible candidate shows the same compact summary on and off focus, using only its actual structured contact evidence
- **AND** completed values contain no sources/icons, action text is not stored, and later selectors retain their proper presentation

### Requirement: Associate contact evidence conservatively within the existing preparation

Supported contact evidence MUST be limited to same-declaration npm email/URL,
same-entry Cargo/Python email, paired `GIT_AUTHOR_NAME`/`GIT_AUTHOR_EMAIL`, matching
Git configuration name/email, and the selected GitHub host/account/organisation's
public profile contacts. System account and environment username sources MUST
remain name-only. Generic `EMAIL`, committer email, OS address books, commit
history, remotes, project URLs, and guessed `username@host` MUST NOT be used.

Git MUST retain NUL-framed key/scope/origin data from its own include-aware query.
A name/email association MUST be made only within the same scope, origin, and
`author` or `user` key family when the bucket has exactly one distinct usable
name. Every distinct valid email in that bucket MUST be retained; repeated equal
names MUST remain unambiguous. A bucket with distinct names MUST retain those
name choices without attaching its emails. Different scopes/origins/families or
environment/configuration records MUST NOT be zipped or cross-paired. Origins
MUST stay internal rather than appear as full filesystem paths in source hints.

Discovered contacts MUST be trimmed, checked for safe display, and validated with
their maintained nested definitions. Invalid contact input MUST discard only that
contact; an internal schema setup failure MUST remain fatal. Name/contact data
MUST be published within the existing bounded preparation and frozen together
before Author. Existing 15-second lifetime, at most 1,500 ms additional Author
wait, 500 ms Git budget, output bounds, independent local/GitHub lanes, foreground
input/render ownership, cancellation, and child cleanup MUST remain unchanged.
Email and URL steps MUST NOT initiate lookups, workers, spinners, or additional
wait allowances. Late results MUST NOT alter displayed or future contact choices.

Written contacts MUST require explicit entry or selection. Usage guidance MUST
explain that locally declared email may be private and written contacts may become
public when sharing the layer manifest. Source records, credentials, and membership
details MUST NOT be persisted as author metadata.

#### Scenario: Git work and personal identities

- **WHEN** local and global Git configurations each contain the same name with a different associated email
- **THEN** the grouped name retains both email alternatives in normal source-priority order
- **AND** a differently named configuration's email is not attached to it

#### Scenario: Git association is ambiguous

- **WHEN** one scope/origin/key-family bucket contains different names and one or more emails
- **THEN** all usable names remain available without that bucket's email suggestions
- **AND** other unambiguous buckets still contribute their associated emails

#### Scenario: Git values are split across unrelated origins or families

- **WHEN** a name and email occur only in different scopes, origins, or author/user families
- **THEN** discovery does not manufacture a pair from those independent values
- **AND** the name remains usable with optional empty contact entry

#### Scenario: Environment and system account boundaries

- **WHEN** `GIT_AUTHOR_NAME` and `GIT_AUTHOR_EMAIL` are explicitly available
- **THEN** their record can contribute that email
- **AND** a system-only name, generic `EMAIL`, or email-only environment value does not trigger guessed contact association

#### Scenario: Contacts freeze with names

- **WHEN** preparation reaches completion or either existing deadline
- **THEN** names and their already validated contacts freeze in one snapshot and pending owned children enter cleanup
- **AND** Email/URL introduce no new lookup or wait and ignore later contact results

#### Scenario: Responsive Name and bounded cleanup remain intact

- **WHEN** enriched GitHub/contact discovery is delayed or cancelled while Name or Author wait is active
- **THEN** Name remains promptly available, only the actual Author wait shows the existing loading indicator, and the established deadlines still apply
- **AND** cancellation cleans up without unbounded foreground joining, late output, new prompts, or file creation

### Requirement: Rank author suggestions by explicit attribution and repository context

Guided Author suggestions MUST prefer directly declared project attribution over
corroborated repository context, repository context over developer-wide identities,
and identities over unrelated membership suggestions. This MUST change ordering
and initial eligibility only, not remove candidates, override explicit answers,
claim verified authorship, or redefine author as repository owner or publisher.
An individual explicitly credited by the project MUST remain ahead of a different
repository organisation, as MUST a project-declared organisation. All project
authors MUST retain their established relative order.

Repository corroboration MUST require an init directory confirmed as the root of
a Git working tree, including supported linked worktrees. Global
remote settings alone outside a repository MUST NOT establish this context. The
collector MUST inspect effective `origin` fetch URLs read-only through Git and
require a single unambiguous repository identity. Equivalent conventional HTTPS,
SSH and SCP-style forms MUST be recognized without executing a transport. Different
repository identities MUST NOT be resolved by choosing the first URL. Other remote
names and push-only URLs MUST NOT provide ranking evidence.

The remote host MUST match the already selected GitHub host. The owner login MUST
match a previously accepted organisation record on that host. Host/login matching
MUST be case-insensitive for identity comparison only, without changing display
names, exact-name grouping or metadata values. A usable match MUST promote the
group containing that exact organisation identity, not another group with a
similar display name. An owner path without a matching accepted organisation MUST
NOT create a candidate, infer account type, or establish authorship.

Unsupported, unsafe, ambiguous, unavailable or unmatched context MUST leave the
baseline ordering/eligibility intact. The collector MUST NOT expand shell/home
syntax, execute remote text, resolve SSH aliases, invent host/port mappings, accept
embedded HTTPS credentials, query/fragment suffixes, traversal or encoded path
separators, or contact a host selected by a remote. It MUST NOT request different
credentials/permissions, fetch repository details, enumerate additional
organisations, fetch Git refs, open a transport, or mutate Git/project files.

Corroboration MUST be typed evidence separate from contact-bearing source records.
Ranking groups MUST preserve existing contact alternatives, contact-source order,
field-specific hints, and exact values. It MUST NOT add a contact, turn a repository
URL into an author website, or move remote evidence into email/URL summaries.
Custom entry, Skip, shorthand, field omission, and safe-write behaviour MUST remain
unchanged. Only explicitly accepted metadata MUST be written.

All context work MUST remain within existing preparation lifetime, Author-wait,
Git subprocess, capture and cleanup bounds. It MUST NOT delay Name, restart work,
reset a budget, or add waiting at a contact step. The collector MUST freeze names,
contacts and context together before Author; late context MUST NOT change visible
order or initial selection. Context failures MUST be silent and preserve useful
identity/project/membership results.

#### Scenario: Declared individual outranks the repository organisation

- **WHEN** package.json declares an individual author and `origin` corroborates a different discovered organisation
- **THEN** the declared individual remains first and initially selected, with the organisation ahead of general identities
- **AND** all other project-declared authors keep their source/declaration order before the organisation

#### Scenario: Declared team remains first without entity-type guessing

- **WHEN** a supported project author declaration names a team or organisation
- **THEN** it remains in the explicit project tier regardless of whether its name resembles a person or matches the repository owner
- **AND** a corroborated equal-name organisation group appears once, retaining all real source/contact records

#### Scenario: Repository organisation precedes general operator identity

- **WHEN** there is no usable project author, `origin` identifies an already discovered organisation on the selected host, and Git/account names are available
- **THEN** that organisation is first and initially selected, with identity and other organisation choices retained in their established relative order
- **AND** accepting it opens contacts from its selected group, rather than inheriting an unrelated operator's email

#### Scenario: Only the repository organisation is an eligible suggestion

- **WHEN** a matching organisation and unrelated membership names exist but no project or identity name is usable
- **THEN** the matching organisation is initially selected, while all other names, Enter another author and Skip remain available

#### Scenario: Membership alone remains insufficient for a default

- **WHEN** only membership names exist and no usable repository context corroborates one
- **THEN** their established ordering remains and Enter another author is initially selected
- **AND** no extra ownership request is started to manufacture an eligible default

#### Scenario: Origin distinguishes a personal fork from organisational upstream

- **WHEN** `origin` points to a personal fork and `upstream` points to a known organisation
- **THEN** upstream does not promote that organisation and existing project/identity precedence remains

#### Scenario: Missing or ambiguous primary remote is neutral

- **WHEN** origin is missing, its fetch URLs identify different repositories, or its URL form is unsupported
- **THEN** no repository boost occurs and other remotes are not substituted
- **AND** existing suggestions remain without warning

#### Scenario: Equivalent remote forms identify one repository

- **WHEN** effective origin fetch URLs use accepted HTTPS and SSH forms for the same selected-host owner/repository, differing only in accepted syntax or GitHub identity case
- **THEN** they provide one corroboration rather than duplicated choices or conflicting defaults
- **AND** accepted author/contact values remain unchanged

#### Scenario: Host and login identity determine the match

- **WHEN** the remote owner matches one accepted organisation's host/login but display names collide with or resemble another candidate
- **THEN** only the group containing the matched organisation identity gains context evidence
- **AND** a remote on another host does not switch hosts or reuse a same-login organisation from the selected host

#### Scenario: Non-member or unavailable organisation evidence stays neutral

- **WHEN** the remote appears to identify an organisation but no matching accepted membership record was collected
- **THEN** no candidate or account-type claim is invented and no extra request or permission prompt occurs
- **AND** baseline names and custom entry remain available without implying that the owner is not an organisation

#### Scenario: A directory without a repository does not inherit remote context

- **WHEN** init runs outside a Git working tree but global configuration includes an origin URL
- **THEN** that URL cannot promote an organisation, while ordinary global identity suggestions still work

#### Scenario: Linked worktree context uses Git's repository interpretation

- **WHEN** init is allowed at a linked worktree root with a .git indirection file
- **THEN** supported repository context can be read through Git without assuming .git is a directory or modifying its files

#### Scenario: Unsafe remote text cannot cause execution or disclosure

- **WHEN** remote text contains credentials, terminal controls, traversal, encoded separators, query/fragment suffixes, shell syntax or an unsupported transport
- **THEN** it provides no repository promotion, is not executed, and is absent from display, diagnostics and layer manifest metadata
- **AND** independently valid names and contacts remain usable

#### Scenario: Optional context respects identity and cleanup budgets

- **WHEN** remote context is slow, fails, or exhausts the remaining shared Git allowance
- **THEN** useful identity results and local-account fallback remain available without extra wait or restarted budgets
- **AND** owned children are stopped and reaped under existing cleanup bounds

#### Scenario: Context and contacts freeze together

- **WHEN** corroboration arrives before the frozen Author snapshot
- **THEN** it affects the initial frozen ranking and eligibility
- **AND** corroboration arriving after the selector opens cannot reorder rows, change focus, alter contacts, or start contact-step waiting

#### Scenario: Promoting an author does not reorder its contacts

- **WHEN** the repository-corroborated name group has several distinct emails and URLs from existing records
- **THEN** author promotion leaves each contact pool's established order, exact values and actual source hints unchanged
- **AND** choosing email Skip/custom entry does not filter URL choices, while custom author entry gains no inferred contacts

### Requirement: Keep long membership-only Author selections visible

Guided init MUST keep selected options visible in a long membership-only Author
selector. When the frozen choices contain only GitHub organisation memberships
without project attribution or corroborating repository context and exceed the
native selector's visible row limit, the initially selected
`Enter another author` action MUST be visible. Native
scrolling MUST keep the selected name or action visible as the user navigates.
The CLI MUST retain every candidate in its established order, followed by
`Enter another author` and `Skip`, without changing the membership-only default
to an organisation name to achieve visibility.

Accepting a name MUST show the accepted name in completed Author feedback and
preserve it as the author object's name, without renderer-added source text or
action labels. Accepting `Enter another author` MUST open the shared empty
optional Author text input without substituting any membership name.
Selection visibility and completed-value meaning MUST remain understandable
when colour is disabled.

#### Scenario: Initial custom action is visible beyond the first rows

- **WHEN** a membership-only Author selector opens with twenty distinct organisation names, more than its visible row limit
- **THEN** `Enter another author` is selected and visible before the user sends any navigation or acceptance input
- **AND** every organisation remains available in its established order, followed by the custom-entry and Skip actions
- **AND** pressing Enter opens the empty optional Author text input rather than accepting an organisation
- **AND** submitting that input empty omits author and proceeds to Description without contact prompts

#### Scenario: Moving Up shows the preceding name and its accepted feedback

- **WHEN** `Enter another author` is initially selected after twenty membership-only names and the user presses Up followed by Enter, including when both keys are already queued
- **THEN** the preceding final organisation name is visibly selected before acceptance
- **AND** completed Author feedback shows that accepted name without source summaries or action labels
- **AND** the author object's name equals that selected name and the existing unresolved-contact flow follows

#### Scenario: Long-list selection remains meaningful without colour

- **WHEN** the same membership-only selector runs with terminal colour disabled
- **THEN** its initial custom action and navigated selected name remain visible
- **AND** accepting a name shows readable completed feedback with the same name
- **AND** candidate order, default selection, contact handling, and stored author data are unchanged

### Requirement: Use direct natural wording throughout the CLI

Application-authored CLI text MUST use plain, natural wording suited to a
developer using a tool. This includes help, prompts, validation feedback,
progress, results, warnings, errors, and tips.
Messages MUST state the useful action, result, problem, or next
step without ceremonial introductions, inflated language, repetitive caveats,
unnecessary reassurance, or chatbot-style enthusiasm.

Structure MUST follow the message's content and existing output contracts, not
force optional headings, symmetrical lists, or repeated explanations into every
message. Concision MUST NOT remove relevant uncertainty, safety information,
source attribution, actionable recovery, or truthful write-state information.
Natural wording MUST NOT require slang, jokes, contractions, punctuation bans,
word blacklists, or automated AI-authorship judgements.

A maintained `docs/cli-writing.md` guide linked from `AGENTS.md`, the help guide,
and the diagnostic reference MUST define this voice standard with concrete
examples and editorial review criteria. Existing application-authored text MUST
be reviewed across all implemented commands, with targeted corrections to
identified problems rather than a compulsory rewrite of already-clear text.
Reviewed families and remaining gaps MUST be recorded during verification.
External diagnostics, source-authored questions, literal data, command syntax,
machine-readable contracts, and protected required wording MUST NOT be rewritten
by a blanket tone transformation.

#### Scenario: Write a prompt or progress message

- **WHEN** a contributor adds or revises an application-authored prompt or progress message
- **THEN** it asks for the needed input or names the work in familiar language without a ceremonial explanation or filler
- **AND** it preserves required meaning, interaction behaviour, and applicable native controls

#### Scenario: Write results and diagnostic guidance

- **WHEN** a contributor adds or revises a result, warning, error, validation message, or tip
- **THEN** it states the actual outcome or known problem and useful action directly, without unnecessary formal phrasing or repeated caveats
- **AND** it preserves uncertainty, escaped values, source context, output roles, and whether changes were made
- **AND** required diagnostic structure and established result contracts remain intact

#### Scenario: Review voice without guessing authorship

- **WHEN** this change's CLI-wide wording review is completed
- **THEN** its record identifies reviewed message families, targeted edits, deliberately retained clear wording, and any unreviewed conditions
- **AND** it assesses complete messages for natural wording and unnecessary structure rather than relying on an AI detector or word blacklist
- **AND** root help remains unchanged and protected or externally supplied text is not rewritten merely to satisfy a stylistic preference

### Requirement: Keep command help focused on invocation and effects

Current command help for init, add, and remove MUST explain the developer's task
in simple action-focused language, with useful examples and essential inputs,
defaults, input-route rules, path bases, and important effects available offline.
Option and positional descriptions MUST explain their effect or expected value.
The root overview's existing wording and layout MUST remain unchanged.

Help MUST NOT reproduce exhaustive validation rules, discovery internals,
historical migration commentary, or unrelated exclusions merely because those
details exist in implementation or specifications. Durable reference detail
removed from help MUST remain covered by focused maintained documentation.
The generic init contact-publication sentence identified in this change MUST
be removed from help, not paraphrased elsewhere in that page. This MUST NOT alter
contact consent, privacy controls, or operational behaviour.

This requirement refines earlier help-content preservation: preserve essential
usage and meaningful safety guidance locally, not every historical sentence.

#### Scenario: Understand init without reading discovery internals

- **WHEN** a developer reads `hydragen init -h` or `hydragen init --help`
- **THEN** help explains creation in the current directory without overwriting, the guided versus input-flag routes, when prompts are unavailable, directory-derived name defaults and explicit-name preservation, optional metadata, author input and contact-flag requirements, and format choices with the YAML default
- **AND** it does not require reading discovery ranking, contact-selector mechanics, old-binary representation history, or a generic contact-publication warning to find those instructions

#### Scenario: Understand add inputs and path bases

- **WHEN** a developer reads add help, including before invoking it from a nested directory
- **THEN** help explains explicit local sources, enclosing-layer discovery, source paths based on the current layer, and the recorded dependency relationship rather than file copying
- **AND** it explains saved-answer reuse, missing required answers and eligible prompting, optional omission, and the prompt-free JSON-object/file route
- **AND** a quoted grouped JSON example and concise retained-path-key guidance make the answers input usable without reading migration history
- **AND** answer-file paths based on the invocation directory, brace-prefixed-file disambiguation, and concise large-input and secret-input advice remain available

#### Scenario: Understand removal and write effects

- **WHEN** a developer reads remove help
- **THEN** help explains names versus exact dependency entries, enclosing-layer discovery, exact path spelling, exact-entry recovery when source/name lookup is unavailable, and batch failure without changes for unknown or ambiguous requests
- **AND** it explains prompt-free operation, removal of declarations and exclusively owned saved answers, retention of shared or uncertain data, and preservation of content/source files without an ownership-proof tutorial
- **AND** add and remove help concisely disclose destination layer manifest reformatting and comment removal rather than imply source-layout preservation

#### Scenario: Keep the root overview concise

- **WHEN** command-specific help is revised
- **THEN** root short and long help keep their existing introduction, synopsis, help hint, command list, options, and documentation footer without acquiring command-specific tutorials

### Requirement: Group authored help into paragraphs and aligned lists

Authored command help MUST use explicit shared paragraph, heading, list, and
example structure rather than per-command manual spacing or interpretation of
rendered English. Distinct paragraphs and transitions between content block
kinds MUST have one empty line. A heading MUST sit directly above its first
content block. Closely related sentences MUST be allowed in one short paragraph;
each sentence MUST NOT automatically become a separate block.

Authored section contents MUST use a two-space base indentation. Parallel rules,
choices, or steps presented as a list MUST use `- ` bullets after that indent,
with wrapped continuations aligned beneath the item text. Adjacent short items
within one list MUST use consecutive lines. Separate example invocations MUST
have one empty line between them, while deliberate continuations within an
invocation MUST remain together with original argument boundaries and quoting.
Lists MUST NOT be required for ordinary explanatory prose.

Shared styling, native clap argument/option layout, word-boundary wrapping,
100-column maximum/fallback, intact long tokens, and next-line option descriptions
MUST remain. At a given width, removing styles MUST produce identical words,
whitespace, and grouping to plain output.

#### Scenario: Distinct ideas remain visibly separate

- **WHEN** two authored paragraphs occur under the same command-help heading
- **THEN** one empty line separates them in plain and styled short and long help
- **AND** a sentence wrapping onto another line is not mistaken for a paragraph break

#### Scenario: Parallel input routes remain scannable at narrow widths

- **WHEN** a command-help list wraps at 40, 80, or 100 columns
- **THEN** each bullet is visible, continuation text aligns beneath its item text, and the next section is visibly separate
- **AND** stripping ANSI styling yields the same layout, without changing list meaning or introducing a new wrapping policy for diagnostics

#### Scenario: Copy examples without changing arguments

- **WHEN** a help page contains several example invocations, including quoted JSON or a continued command
- **THEN** distinct invocations are separated by an empty line while each invocation retains its quoting and continuation structure
- **AND** native usage, available flags, and required argument grammar remain authoritative

### Requirement: Maintain and verify a shared command-help authoring standard

`AGENTS.md` MUST direct contributors and agents to a focused maintained help
reference at `docs/cli-help.md`, integrated with its existing clarity guidance.
The reference MUST define content selection, paragraph/list/example layout,
representative concise examples, and a short first-time-reader review checklist.
Guidance MUST apply to current and future commands without requiring identical
headings, arbitrary word counts, or irrelevant exclusions.

Review MUST cover affected command pages together with the root overview,
including `-h` and `--help`, plain/styled output, and 40-, 80-, and 100-column
layouts. It MUST assess whether a first-time reader can find the task, inputs,
defaults, and effects without prior discussions or source inspection, and
explicitly assess beauty, enjoyment, functionality, and ease of use.
Automated tests MUST protect shared grouping, essential facts, width/style
equivalence, and unchanged syntax-first help behaviour; verbose historical
sentence assertions MUST NOT substitute for those checks.

#### Scenario: An agent adds or revises help

- **WHEN** an agent follows the maintained CLI guidance
- **THEN** it is directed to select task-relevant content, use shared help composition, and review whole rendered pages in plain as well as styled output
- **AND** meaningful usage rules remain local while reference-level details do not accumulate in terminal help

#### Scenario: Complete the help refinement with credible evidence

- **WHEN** implementation is reported complete
- **THEN** maintained tests and bounded actual-terminal review cover root, init, add, and remove help, with colour-disabled output and representative widths
- **AND** verification records actual conditions, streams/statuses, observations against all four experience goals, and unverified environments rather than claiming tests prove readability
- **AND** explicit help still succeeds on stdout before current-directory resolution, discovery, schema preparation, prompts, or writes, while parser errors and version retain their existing routes
