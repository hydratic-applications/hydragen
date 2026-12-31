## MODIFIED Requirements

### Requirement: Compose all current CLI errors through shared conventions

Root and all current command diagnostics, including init, add and remove, MUST share concrete sentence-case punctuated problems, optional useful context/recovery, consistent labels and block spacing, and truthful operation state. Compact diagnostics MUST use shared structured composition rather than per-command multiline layout strings or interpreted English `Display` text. Guided field rejection and cancellation MUST retain cliclack interaction while following the same clarity and terminology rules. The compact body MUST use a two-space supporting indent, one additional two-space level for source-group content, one literally empty line between logical blocks, and `Tip:` for useful actionable correction. Related rows MUST be representable within one block. Useful context MUST precede recovery for its problem or source. Optional blocks MUST omit filler. Parser usage/example/help MUST retain the existing parser contract and MUST NOT become required operation sections. Only an eligible headline MUST use severity colour. All CLI-owned diagnostic labels MUST use the shared neutral bold-cyan help palette in eligible terminals; escaped values and ordinary prose MUST remain in the normal foreground. This refines earlier normal-supporting-text/detail wording, including `Tip:` and `Possible values:` lines, only for authored labels, not data or prose. Existing trusted syntax styling MUST remain intact. Plain output MUST preserve structure and meaning without ANSI or decorative status icons. This refinement MUST NOT redesign native help, prompt/control, provenance or success/info status layouts, or change parsing, validation, source access, filesystem lifecycle, streams, exit statuses, invocation-opening separation, warning order/deduplication or truthful write-state reporting. Compact result section labels MUST share the neutral label palette while preserving dim counts, items, order, plain wording and single-result status emphasis; earlier normal supporting-result-label wording is refined only to that extent.

#### Scenario: Parser and operational failures are reviewed together

- **WHEN** root/init/add/remove parser, prerequisite, verification, selection, edit and reporting errors are rendered
- **THEN** shared conventions govern labels, spacing, indentation, problem and recovery
- **AND** operational failures do not acquire irrelevant usage/examples/help
- **AND** existing help/version and approved missing-current-layer output retain their content and native layout, with diagnostic labels receiving only the bounded neutral-style refinement

#### Scenario: Field-local rejection remains an interaction

- **WHEN** a guided field answer fails schema validation
- **THEN** the existing field-local cliclack rejection identifies the field and a schema-appropriate correction
- **AND** optional-field skip instructions, retry, no-early-write and cancellation behaviour remain intact
- **AND** compact diagnostic block layout is not imposed on the control

### Requirement: Make new errors inherit the diagnostic contract

Maintained developer guidance MUST define shared composition, path context, recovery, state and display-trust rules plus a new-error checklist. New known typed variants MUST receive a deliberate presentation decision where exhaustive matching is practical, and opaque failures MUST retain a safe fallback. Family-level tests MUST distinguish universal style/security rules from parser-specific sections and retain behavioural/filesystem assertions. Review MUST include representative plain/captured and bounded actual-terminal output, deterministic rare-state failures, and related messages together. Wording review MUST assess clarity and all four DX goals rather than rely only on snapshots. The change MUST reconcile every production diagnostic/output family into a recorded migrate, already-consistent, native-layout or opaque-fallback disposition, with concrete sites, rationale, coverage and remaining actions. A family MUST NOT be declared complete while relevant production sites remain unclassified. Native and opaque exceptions MUST be explicit and narrow, not blanket exclusions of adjacent CLI-owned diagnostic content. A maintained family matrix and executable regression guard MUST cover semantic label/block construction and production delivery boundaries, including warning and error delivery into main presentation and compact result sections, with explicit native/opaque exemptions. They MUST make a representative new ad hoc diagnostic label or bypass fail a check; helper-only tests and a fixed English-label whitelist MUST NOT be the sole guard. Implementation, test and build assets MUST NOT load or embed files from `openspec/`.

#### Scenario: A future command introduces an error

- **WHEN** a new error family or known error variant is introduced
- **THEN** it uses shared conventions and supplies its problem, source/context, useful recovery and known state
- **AND** representative family coverage and a wording review accompany it
- **AND** it does not invent a competing command-local layout or alter input validity for presentation
- **AND** its production sites receive an explicit matrix disposition and the regression guard covers new authored labels without requiring an English-label whitelist update

#### Scenario: Complete the production audit without disguising gaps

- **WHEN** implementation reconciles the diagnostic production-site audit
- **THEN** every audited site has a disposition, rationale and linked coverage or explicit remaining action
- **AND** help/control/status and opaque boundaries have narrow reasoned exemptions
- **AND** unverified families or terminal conditions remain identified as unverified rather than claimed complete

#### Scenario: An ad hoc supporting label is introduced

- **WHEN** a representative command-local diagnostic bypass adds an authored label as an ordinary assembled output string
- **THEN** the maintained regression guard detects the bypass
- **AND** removing the bypass restores the guard without broadly excluding that command or file

## ADDED Requirements

### Requirement: Retain authored diagnostic label roles until rendering

Every CLI-owned diagnostic context, recovery, choice and source-group label MUST be represented with an explicit authored role through final rendering. This includes `Tip:`, `Possible values:`, `Commands:`, answer-group/key labels and other CLI-authored field/file/base/cause labels, not only a fixed list of strings. The renderer MUST apply shared help bold cyan to authored label fragments and their delimiters in eligible terminals. Values, ordinary prose, numeric data and source references MUST remain normal foreground, except established trusted syntax styling. Dynamic source headings MUST retain typed source roles, references and any necessary occurrence positions. Counted diagnostic headings MUST retain typed counts separately from authored text. Adapters/renderers MUST NOT infer labels, roles, counts, command ownership or block boundaries by parsing completed English or ANSI strings, or by treating arbitrary colons as labels. Existing colour gates MUST apply unchanged: all standard streams terminal, CI disabled, TERM not dumb, explicit disables winning over force. Non-interactive mode MUST remain independent of eligible styling.

#### Scenario: Choices and recovery share the label palette

- **WHEN** a verified parser diagnostic includes Commands or Possible values and a useful Tip
- **THEN** all authored labels use bold cyan in eligible terminal output
- **AND** their values and recovery prose remain normal foreground
- **AND** plain output preserves the same meaningful labels and choices without ANSI

#### Scenario: Typed source heading with a dynamic occurrence

- **WHEN** grouped diagnostics need a source-role heading, an escaped source reference and a position to distinguish repeated labels
- **THEN** authored heading fragments use the shared neutral label style while reference and numeric data remain normal foreground
- **AND** role, occurrence and failure-count facts come from typed input, not extraction from formatted text
- **AND** established failure order, distinguishability and lack of redundant numbering remain intact

#### Scenario: Severity and native status roles remain distinct

- **WHEN** a warning or error with authored context labels is displayed beside help, guided controls or a success/info result
- **THEN** only its headline uses its severity colour and its labels use the shared neutral palette
- **AND** native help/control/provenance and single-result status emphasis retain their existing layouts and styles
- **AND** compact result section labels share bold cyan while their counts retain dim styling and their items retain existing presentation

#### Scenario: Existing output gates still win

- **WHEN** CI is enabled, any standard stream is redirected, TERM is dumb, NO_COLOR is nonempty or CLICOLOR is zero, including with forced colour
- **THEN** compact diagnostics contain no new label ANSI or decorative icons
- **AND** their established streams, statuses and invocation-opening separation remain unchanged

### Requirement: Compose diagnostic context as explicit related rows and blocks

Shared compact composition MUST use explicit logical blocks containing related rows, not an independent fields collection whose placement/grouping is inferred separately from details and recovery. Direct diagnostics and source groups MUST use the same row/block conventions. Context MUST precede recovery for the affected problem/source. Related rows MUST be consecutive; distinct logical blocks MUST have exactly one literally empty line between them. Omitted rows and blocks MUST leave no empty labels, filler or extra separators. Every nonempty supporting line MUST retain two-space base indentation. Source headings MUST use that base level; all nonempty source-group content lines MUST use four spaces, including authored multiline recovery and renderer-generated wrapped continuations. Empty separators MUST contain no indentation. Parser Usage and an available Example MUST remain adjacent in one block, with existing subsequent help placement. Known state MUST appear once for the whole report.

#### Scenario: Direct multi-field context with related rows

- **WHEN** a direct diagnostic has two related context rows, a separate location block and useful recovery
- **THEN** the related rows are consecutive and distinct blocks have one literally empty separator
- **AND** context precedes recovery and all supporting continuations keep the base indentation
- **AND** one truthful state remains after the relevant content without filler

#### Scenario: Grouped multiline correction stays owned by its source

- **WHEN** ordered source groups contain multi-field context and an authored correction spanning several lines or wrapping at narrow width
- **THEN** every nonempty content/continuation line stays indented four spaces within its group
- **AND** source headings remain at two spaces, logical separators are literally empty, and each group's context precedes its recovery
- **AND** failures retain their order and source ownership with one report-level state

#### Scenario: Optional context is absent

- **WHEN** an optional label/row/block or parser example is omitted
- **THEN** remaining content has no empty labels, empty logical blocks or doubled gaps
- **AND** an available Usage and Example remain consecutive rows without a separator

### Requirement: Preserve structured error and warning bodies through actual delivery

CLI-owned error and warning content MUST preserve authored label, escaped-data and explicit block/row roles through actual main delivery into final styled/plain presentation. A flattened plain `.body()` string MUST NOT be the intermediate source for reconstructing styled roles. Direct model rendering alone MUST NOT count as proof of correct production delivery. Compact warnings MUST use shared diagnostic body conventions; an existing native guided warning wrapper MUST remain native without a new guided session. Warnings MUST retain yellow warning headlines where eligible, stderr, deduplication, ordering before dependent failures and existing best-effort delivery. Warning delivery failure MUST NOT change completed-write status or introduce new error propagation. Presentation MUST NOT reclassify errors as warnings or implement operation-specific validation policy.

#### Scenario: A warning contains labelled facts

- **WHEN** a warning includes typed context labels and escaped data
- **THEN** the final eligible terminal delivery retains neutral bold-cyan labels with normal-foreground data
- **AND** plain delivery preserves labels, block structure and meaning without styling
- **AND** neither route recovers roles from flattened warning text

#### Scenario: An operational error reaches main presentation

- **WHEN** a real command returns an operational error with labelled context to main delivery
- **THEN** final eligible terminal output retains neutral label styling and escaped normal-foreground data
- **AND** roles survive diagnostics-to-presentation delivery rather than being lost through a plain body string
- **AND** the existing nonzero exit, stderr and known state remain intact

#### Scenario: Warning before a dependent failure or after creation

- **WHEN** duplicate discovery or a failed observation produces a warning before a dependent error or after successful creation
- **THEN** established ordering, deduplication and best-effort stderr handling remain intact
- **AND** the error or success retains its actual exit and write state without duplicate opening separation

### Requirement: Construct diagnostic display data with explicit trust boundaries

Diagnostic construction MUST explicitly distinguish authored labels/layout, raw external data and already-escaped display data through constructors or an equally reviewable convention. Raw arguments, paths, values, keys, question IDs, suggestions and causes MUST cross the existing display-only escaping boundary exactly once before layout. Already-escaped data MUST NOT be escaped again. User-controlled data MUST NOT become trusted label/style/layout fragments. Ordinary Unicode, literal backslashes, quoted spelling and accepted/stored payloads MUST remain unchanged by presentation. Controls covered by the existing escape policy MUST remain inert visible text, not terminal commands or invented rows/blocks. Authored multiline prose MUST remain separate from hostile data line breaks. Opaque library/external/unexpected details MUST remain useful escaped data without internal role interpretation or rewriting library `Display` output.

#### Scenario: Hostile data resembles diagnostic structure

- **WHEN** a path, key, suggestion or external cause contains ANSI/OSC, carriage returns, newlines, Unicode separators/bidi controls or the text `Tip:`
- **THEN** controls become visible escapes under the existing policy and cannot create styling, labels or new rows
- **AND** authored labels/layout still render normally without changing argument, storage or file semantics

#### Scenario: Data already escaped by an adapter

- **WHEN** existing display adapters supply escaped text containing ordinary Unicode and literal backslashes
- **THEN** composition preserves it without another escaping pass
- **AND** raw-data construction still escapes controls exactly once

#### Scenario: Unknown library error retains safe fallback

- **WHEN** a library or external error has no trustworthy structured context roles
- **THEN** its useful cause is shown as escaped data within the shared fallback
- **AND** label-like English or ANSI-looking text is not interpreted to invent fields, command ownership or a precise cause

### Requirement: Omit generic orphan migration advice while preserving useful recovery

An unassociated saved answer-group diagnostic MUST retain its affected group, useful location and available declaration-derived answer keys. `Answer group:` and `Available answer keys:` MUST be separate context blocks with the shared authored-label style and escaped normal-foreground values. The generic answer-key-migration tip MUST be omitted, without introducing an automatic repair, guessing a replacement key or suppressing the association failure. Other useful cause-specific tips MUST remain available and follow relevant context. Scoped review of other generic recovery candidates MUST remove only clearly redundant/noisy advice, retaining useful correction and independent facts, including saved nonreplacement, optional presence/omission, inline/file no-fallback, setup/resource failures, collisions, native paths/permissions, syntax, staging cleanup and completed state. Manual migration documentation, schema validity, association policy, source-independent checking and no-write behaviour MUST remain unchanged.

#### Scenario: A saved group has no matching declaration

- **WHEN** current validation reports an unassociated saved answer group
- **THEN** the diagnostic retains the group/location and available keys in explicitly spaced context blocks
- **AND** it omits the generic migration tip without changing the failure or performing a repair

#### Scenario: A different error has actionable correction

- **WHEN** typed facts establish a useful missing-layer or exact-reference-selection recovery
- **THEN** the cause-specific Tip remains after its useful context
- **AND** the shared label rule does not suppress all recovery or add a migration paragraph

### Requirement: Share neutral labels across compact result sections

CLI-authored compact result section headings, including Added, Already present, Removed and recorded-answer groups, MUST use the shared help bold-cyan label palette in eligible terminals. Counts MUST remain typed independently from authored text and preserve their existing dim styling and punctuation; they MUST NOT be extracted from English/ANSI. Items, item order, result wording and grouping, single-result status-name emphasis, success/info classification, streams, exits and plain output semantics MUST remain unchanged. The shared palette MUST NOT impose compact diagnostic block layout on results or style entire count/reference/value strings as authored labels. Native status headlines and single-result sentences MUST retain their established presentation.

#### Scenario: Multiple added and existing layers

- **WHEN** a verified compact result includes Added and Already present sections
- **THEN** their authored headings use bold cyan and counts remain dim under existing style gates
- **AND** names and order, mixed-result success versus no-change info classification and plain wording remain unchanged

#### Scenario: Removed or recorded-answer groups

- **WHEN** a compact completion includes a Removed count or an answer-result group
- **THEN** its authored section label shares the same neutral palette, with typed dim counts and unchanged items
- **AND** it does not claim a new dependency, a no-op or a different write state merely because presentation changed

#### Scenario: One effective result

- **WHEN** a compact operation produces its established single-result sentence instead of sections
- **THEN** status-name emphasis and single-result layout remain unchanged without invented section labels or counts
