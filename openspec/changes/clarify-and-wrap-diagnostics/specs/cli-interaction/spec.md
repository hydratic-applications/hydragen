## MODIFIED Requirements

### Requirement: Compose all current CLI errors through shared conventions

Root and all current command diagnostics, including init, add and remove, MUST
share concrete sentence-case punctuated problems, optional useful context/recovery,
consistent labels and block spacing, and truthful operation state. Compact
diagnostics MUST use shared structured composition rather than per-command
multiline layout strings or interpreted English `Display` text. Guided field
rejection and cancellation MUST retain cliclack interaction while following the
same clarity and terminology rules.

The compact body MUST use a two-space supporting base indent, one additional
two-space base level for source-group content, one literally empty line between
logical blocks, and `Tip:` for useful actionable correction. Wrapped labelled
values and headline continuations MUST use hanging indentation under their text.
Related rows MUST be representable within one block. Useful context MUST precede
recovery for its problem or source. Optional blocks MUST omit filler. Parser
usage/example/help MUST retain the existing parser contract and MUST NOT become
required operation sections.

Only an eligible logical headline, including all its wrapped continuation lines,
MUST use severity colour. All CLI-owned diagnostic labels MUST use the shared
neutral bold-cyan help palette in eligible terminals; escaped values and ordinary
supporting prose MUST remain normal foreground. This refines earlier
normal-supporting-text/detail wording, including `Tip:` and `Possible values:`,
only for authored labels, not data or prose. Existing trusted syntax styling MUST
remain intact. Plain output MUST preserve structure and meaning without ANSI or
decorative status icons.

This refinement MUST NOT redesign native help, prompt/control, provenance or
success/info status layouts, or change parsing, validation, source access,
filesystem lifecycle, streams, exit statuses, invocation-opening separation,
warning order/deduplication or truthful write-state reporting. Compact result
section labels MUST share the neutral label palette while preserving dim counts,
items, order, plain wording and single-result status emphasis; earlier normal
supporting-result-label wording is refined only to that extent.

#### Scenario: Parser and operational failures are reviewed together

- **WHEN** root/init/add/remove parser, prerequisite, verification, selection, edit and reporting errors are rendered
- **THEN** shared conventions govern labels, spacing, indentation, problem and recovery
- **AND** operational failures do not acquire irrelevant usage/examples/help
- **AND** existing help/version and approved missing-current-layer content remain intact, with compact prose receiving shared wrapping and native help retaining its own layout

#### Scenario: Field-local rejection remains an interaction

- **WHEN** a guided field answer fails schema validation
- **THEN** the existing field-local cliclack rejection identifies the field and a schema-appropriate correction
- **AND** optional-field skip instructions, retry, no-early-write and cancellation behaviour remain intact
- **AND** compact diagnostic block layout is not imposed on the control

### Requirement: Present single failures directly and batches by source

A single operational failure MUST lead with its concrete problem and identify
the affected source or declaration when necessary, without a generic count or
numbered group. When a failed action and concise reason are known, they MUST
appear together in one logical severity headline, not as a generic failed-action
headline followed by a neutral reason. Supporting paths, fields, opaque causes and
additional details MUST retain neutral presentation. Composition MUST use typed
facts and explicitly authored clauses, not infer sentence fragments by stripping
punctuation or changing case in a completed child message.

Multiple dependency failures MUST use a concise failure summary and separate
source-labelled groups in the existing failure order. Labels MUST distinguish
supplied sources, existing declarations, removal requests and the current layer.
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

#### Scenario: One unknown removal has a clear headline

- **WHEN** `layer-z` is the sole unknown removal selection after selection facts have been established
- **THEN** the logical headline is `Could not remove 'layer-z': it is not a dependency of this layer.`
- **AND** all wrapped headline lines retain the error role while supporting context and recovery remain neutral
- **AND** no generic “Could not remove” line demotes that reason to a separate body paragraph

#### Scenario: Independent removal problems retain attribution

- **WHEN** one removal request is unknown and another is ambiguous
- **THEN** both typed causes retain ordered request/source groups and their useful recovery
- **AND** one report-level no-change state remains without merging the causes into a single sentence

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

Recovery MUST use plain language and a concrete next action, naming the actual
selected file and useful field when known and helpful. Unexplained jargon such as
“exact stored dependency reference” MUST NOT substitute for telling a developer
to copy the entry from `dependencies` in that layer manifest. A single unknown
selection MUST NOT acquire unrelated batch/path-matching rules. Review MUST cover
current caller-authored tips across parser, content, dependency, question,
operation and removal families, not only the unknown-removal example. Simplifying
wording MUST NOT remove independently necessary recovery or security facts,
including optional omission, saved nonreplacement, inline/file no-fallback,
setup/resource failures, collisions, native paths/permissions, staging cleanup and
completed-write state. No arbitrary word limit MUST replace clarity review.

Untrusted data and opaque external/unexpected errors MUST use the existing
display-only escaping boundary without changing accepted arguments or stored
data. Meaning MUST NOT be recovered by matching completed English diagnostic
strings. Content acceptance MUST remain schema-backed; cause-specific explanations
MUST NOT introduce a second validity grammar. Policy-specific explanations MUST
be gated by approved schema evidence and fall back safely if that evidence changes
or a cause cannot be established. An uncertain cause MUST NOT be invented.

These diagnostic relevance rules MUST apply to current and future CLI commands,
including guided, flag-only, plain and styled feedback, without changing streams,
statuses, write-state reporting or safety rules. Guided controls retain native
layout; compact prose follows the shared rendering contract.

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

#### Scenario: Unknown removal points to the selected file

- **WHEN** one unknown removal is reported for the selected `layer.toml`
- **THEN** useful recovery says to check the name or copy its entry from `dependencies` in `layer.toml`
- **AND** it does not substitute `layer.yaml`, recite unrelated batch rules or recommend registry lookup, force, path normalization or source initialisation

### Requirement: Compose diagnostic context as explicit related rows and blocks

Shared compact composition MUST use explicit logical blocks containing related
rows, not an independent fields collection whose placement/grouping is inferred
separately from details and recovery. Direct diagnostics and source groups MUST
use the same row/block conventions. Context MUST precede recovery for the affected
problem/source. Related rows MUST be consecutive; distinct logical blocks MUST
have exactly one literally empty line between them. Omitted rows and blocks MUST
leave no empty labels, filler or extra separators.

Every nonempty supporting row MUST retain a two-space base indentation. Source
headings MUST use that base level; source-group content MUST use a four-space
base. Unlabelled prose continuations MUST retain that base; labelled-value and
recovery continuations MUST hang beneath their text after the label, including
semantic manual next-action lines. Thus hanging indentation can exceed the base,
but MUST NOT lose source ownership or return to column zero. Empty separators
MUST contain no indentation. Parser Usage and an available Example MUST remain
adjacent in one block, with existing subsequent help placement. Known state MUST
appear once for the whole report.

#### Scenario: Direct multi-field context with related rows

- **WHEN** a direct diagnostic has two related context rows, a separate location block and useful recovery
- **THEN** the related rows are consecutive and distinct blocks have one literally empty separator
- **AND** context precedes recovery, supporting rows retain their base and wrapped values hang under their text
- **AND** one truthful state remains after the relevant content without filler

#### Scenario: Grouped multiline correction stays owned by its source

- **WHEN** ordered source groups contain multi-field context and an authored correction spanning semantic lines or wrapping at narrow width
- **THEN** content starts at the four-space group base and Tip continuations hang beneath the recovery text
- **AND** source headings remain at two spaces, logical separators are literally empty, and each group's context precedes its recovery
- **AND** failures retain their order and source ownership with one report-level state

#### Scenario: Optional context is absent

- **WHEN** an optional label/row/block or parser example is omitted
- **THEN** remaining content has no empty labels, empty logical blocks or doubled gaps
- **AND** an available Usage and Example remain consecutive rows without a separator

## ADDED Requirements

### Requirement: Wrap authored compact diagnostic prose without changing literal data

Actual compact error and warning rendering MUST wrap explicitly authored prose
using the existing diagnostic/help width policy: available stderr terminal width,
a 100-display-cell cap, and a 100-cell fallback when size is zero or unavailable.
Tests MUST be able to provide deterministic widths independently of terminal I/O.
Colour-disabled/basic output MUST still wrap at available width; CI and redirected
plain output MUST use the same resolution/cap/fallback contract, not a colour-based
layout bypass. Display-cell measurement MUST account for wide and combining
Unicode characters and ignore renderer-added ANSI.

Layout MUST account for severity prefixes, supporting/group base indentation,
field/source/number labels and Tip labels. One logical headline MUST retain its
typed role separately from the supporting body through final rendering; every
headline continuation MUST hang under its message and retain severity styling
when eligible. Wrapping a summary into a flattened message and treating its
subsequent lines as body MUST NOT implement this contract. Existing direct/native
presentation callers MUST retain narrow explicit boundaries, not inferred roles.

Wrappable prose and indivisible literal/opaque atoms MUST be explicit before
layout. Existing unclassified String/field values MUST default to opaque
preservation, not inferred prose. Current authored compact prose sites MUST receive
explicit adoption or a narrow native/opaque disposition in a finite production
inventory. Paths, commands, identifiers, escaped values and opaque parser/schema/
I/O details MUST NOT be split, truncated, rewritten or reparsed for word/role
boundaries, including when they contain spaces. Already-escaped leaves MUST NOT
be escaped again. Literal atoms too wide for the remaining line MUST be allowed
to overflow truthfully after useful placement; tiny widths MUST terminate.

Authored semantic line and paragraph breaks MUST be preserved. Fixed-column
sentence breaks MUST NOT be embedded as a substitute for wrapping. No quote
heuristic, English/ANSI role parsing or blanket wrapping of finished bodies MUST
be used. Native usage wrapping and example layout MUST remain owned by their
existing renderer and MUST NOT be wrapped twice.

`.body()` and plain `Display` MUST remain canonical unwrapped composition without
terminal I/O or width dependence, preserving authored semantic breaks. Actual
rendering MUST use structured text/roles and resolved width, not reconstruct them
from `.body()`. This requirement MUST NOT alter prompts, provenance, controls,
result statuses, path defaults, streams, exits, completion flushing, best-effort
warning/error delivery, opening separation, cancellation or write safety.

#### Scenario: Deterministic normal and narrow rendering

- **WHEN** one authored diagnostic is rendered at widths 40 and 80, above the cap, and with unavailable size
- **THEN** prose uses each effective budget, with cap/fallback 100 and full visible prefix/indent costs
- **AND** `.body()` remains identical across those rendering widths

#### Scenario: Wrapped headline remains a headline

- **WHEN** an action/reason headline wraps at 40 cells in eligible styled output
- **THEN** every headline continuation hangs under its message text and remains severity-styled
- **AND** supporting paths/details stay neutral and no finished-line parsing guesses their role

#### Scenario: Labelled and nested recovery

- **WHEN** authored prose wraps after a field label or a nested source-group Tip
- **THEN** continuations align under the value/recovery text, accounting for the whole label and group indentation
- **AND** paragraph separators stay literally empty and source order/state remain intact

#### Scenario: Unicode and ANSI do not distort width

- **WHEN** authored prose contains wide Unicode and combining characters and receives eligible styling
- **THEN** line placement uses display cells rather than bytes or character count
- **AND** ANSI adds no width, while the visible severity icon contributes its actual cells

#### Scenario: Literal spaces and hostile data remain intact

- **WHEN** a literal path or command contains spaces, or escaped data contains a newline escape or ANSI-looking text
- **THEN** it remains an indivisible unchanged atom and controls remain escaped exactly once
- **AND** overlong atoms may overflow without truncation, token splitting or invented lines

#### Scenario: Legacy field cause stays opaque

- **WHEN** an existing field receives an opaque library-cause String
- **THEN** its value is preserved verbatim as display data rather than assumed wrappable prose
- **AND** an explicitly authored adjacent label or explanation still follows shared layout

#### Scenario: Manual breaks and native usage retain their purpose

- **WHEN** a diagnostic contains semantic next-action/paragraph breaks and native usage/examples
- **THEN** semantic breaks remain while authored prose wraps within each segment
- **AND** usage/examples retain their own layout without a second prose wrap pass

#### Scenario: Plain and styled delivery share the layout algorithm

- **WHEN** the same diagnostic renders at a provided width under styled, NO_COLOR, basic, CI or redirected conditions
- **THEN** authored prose uses the same wrapping rules with actual visible prefix costs and the established cap/fallback
- **AND** labels, values, causes, state, streams and statuses agree; only existing decoration and its prefix width differ
