## ADDED Requirements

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
