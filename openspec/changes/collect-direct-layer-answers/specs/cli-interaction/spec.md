## ADDED Requirements

### Requirement: Introduce guided operations without branded banners

Commands MUST NOT display a logo, product/version banner or uppercase operation
block. Explicit help/version output MUST retain its established behaviour.
Guided init MUST open with one native informational sentence on stderr:
`Initialise a layer`. Guided add MUST use `Add <requested names> to <destination>`
with verified names, deduplicated explicit request order and comma-separated
batch names. Names MUST be escaped for display and use neutral bold emphasis
when styling is enabled. The introduction describes intent, not success.
Guided init/add MUST emit exactly one leading blank line on stderr before that
introduction. Compact results, errors, help and version MUST NOT gain a leading
blank line, and prompts within the session MUST retain existing spacing.
Questionless, fully answered, `--answers` and other one-shot routes MUST NOT gain
an extra introduction. Native controls, safety checks and completion semantics
MUST remain unchanged.

#### Scenario: Introduce a verified single or batch addition

- **WHEN** verified requested sources require guided questions
- **THEN** add shows its operation sentence once before the first question
- **AND** it names only requested layers and the verified destination, not paths or unrequested dependencies
- **AND** narrow, basic and colour-disabled terminals retain the sentence without a banner
- **AND** one blank line separates the echoed shell command from the introduction

#### Scenario: Keep explicit version separate from routine output

- **WHEN** a developer explicitly requests version
- **THEN** existing plain version output is preserved
- **AND** ordinary guided operations do not display that version or a logo

### Requirement: Give dynamic questions a clear title-first hierarchy

Dynamic prompts MUST show the question title as the primary line and quiet
layer/identifier context underneath as `layer-name · question_id`, using supported cliclack theme
hooks and typed display context. The entire context line (layer, separator and ID)
MUST use dim regular-weight text, not the question's bold styling or the active
controls' cyan, when styling is enabled; plain output
MUST retain the same context text. When the title is missing or identical to the
question ID, the ID MUST be the primary label with only the layer underneath, without a separator or duplicate ID. Optional markers and native
controls MUST retain init-consistent presentation. Rendered labels MUST NOT use
an em dash, determine typed payload/action identity, or alter stored values.

#### Scenario: Read a titled optional question with source context

- **WHEN** a source question has a distinct title and is optional
- **THEN** the title leads with the shared optional annotation, followed by the layer, a middle-dot separator and question ID on a separate row
- **AND** required feedback, Skip/Skipped, navigation and completion retain the native shared interaction conventions

#### Scenario: Plain narrow prompts retain context and safe rendering

- **WHEN** a narrow or colour-disabled terminal displays long or control-bearing source labels
- **THEN** escaped layer/ID context remains readable without colour or payload changes
- **AND** native redraw, correction and cancellation remain bounded and do not use custom cursor/input handling

## REMOVED Requirements

### Requirement: Establish guided init with the Hydragen session identity

**Reason:** Logos and product/version banners add noise rather than useful
operation context.
**Migration:** Use the concise operation introductions specified above. Preserve
explicit help/version and native guided controls; there is no branded fallback
for narrow, basic or colour-disabled terminals.

## MODIFIED Requirements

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
MUST fail usage validation, not trigger a default author or a question. The inferred
format MUST NOT count as an input flag. Prompt eligibility MUST remain separate
from compact status styling and colour preferences.

Add MUST require source arguments in every environment. Missing arguments MUST
be a clap usage failure, not a guided source-selection flow. `--non-interactive`
MUST remain accepted without changing required sources or disabling otherwise
eligible compact styling. Source arguments alone MUST NOT disable guided
collection of missing answers after full batch verification.

For add, a supplied long-only `--answers <VALUE>` MUST select prompt-free input in
every environment, irrespective of validity or completeness. Missing required
answers and invalid provided answers MUST fail without prompt fallback; missing
optional answers MUST NOT make the input incomplete. Without the option, add
MUST enable missing-answer collection only under the shared terminal/CI/non-interactive
eligibility above, offering unanswered optional questions as well as required
ones. If ineligible and required answers are missing, it MUST fail without
reading piped answers or opening another terminal. Optional absence MUST NOT
block unattended completion. No unanswered questions to offer MUST mean
compact execution without a guided session. Valid saved answers MUST be reusable
on every route. No per-question flags or positional/environment answer shortcuts
MUST be added.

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
- **THEN** init and add do not prompt or attempt to read answers from another terminal
- **AND** add fails without writes if required answers remain missing after saved/file input

#### Scenario: CI has a terminal

- **WHEN** init runs without input flags, CI mode is enabled, including by `CI=1` or `CI=true`, and all standard streams are terminals
- **THEN** init still runs non-interactively
- **AND** it uses the directory-name suggestion and YAML default without asking questions

#### Scenario: CI is explicitly disabled

- **WHEN** `CI` is unset, empty, `0`, or `false` in any letter case
- **THEN** that value alone does not prevent otherwise eligible terminal interaction

#### Scenario: Add never asks for missing sources

- **WHEN** add runs without source arguments in an interactive terminal or automation, including with only `--answers`
- **THEN** clap reports the missing arguments without prompts, answer-file reads, layer manifest discovery, or file changes

#### Scenario: Add accepts the global interaction control

- **WHEN** valid local-source arguments are supplied with `--non-interactive` before or after add
- **THEN** add never prompts and either uses complete valid saved/file answers or fails without writes
- **AND** compact status styling follows the shared presentation policy independently

#### Scenario: Contact flags never start guided discovery

- **WHEN** either contact flag is supplied, with or without its required author flag through either spelling
- **THEN** the invocation never starts guided input, project/identity discovery, Git/gh probes, workers, or network requests
- **AND** missing required author is a usage error rather than an interactive completion

#### Scenario: Short input flags never start author discovery

- **WHEN** init receives any of `-n`, `-a`, `-d`, or `-f`, alone or mixed with other input flags
- **THEN** it never starts author preparation, project/identity discovery, Git/gh probes, workers, or network requests
- **AND** invalid or incomplete input fails without questions to complete it

#### Scenario: Answer files are an alternative in a real terminal

- **WHEN** an otherwise eligible terminal supplies `--answers` with complete, incomplete, malformed, unknown-key, schema-invalid, or conflicting answers
- **THEN** add never opens a question, guided frame, or branded opening
- **AND** only fully valid complete combined answers permit an update; failures produce no staging or writes

#### Scenario: Source arguments do not disable question interaction

- **WHEN** add has missing answers, no answer file, eligible terminal streams, no non-interactive flag, and CI disabled
- **THEN** it starts native guided answer collection only after complete verification
- **AND** sources with no missing answers retain compact output without a guided session

### Requirement: Use cliclack selectively with consistent interaction states

Guided init MUST continue using cliclack for editing, selectors, validation
retries, and cancellation rather than a replacement prompt renderer. Eligible
add answer collection MUST use native cliclack controls through the small
schema-to-input adapter. Guided input and output styling MUST remain independent
choices; neither permits branded banners. Flag-only init, answer-file add, and add without missing
answers MUST NOT start a prompt or session frame merely to use feedback.

The active question MUST use a bold label and accented marker. Submitted values
and connecting rails MUST recede while remaining readable. Optional annotations
MUST be subdued and submitted init skips MUST retain their dimmed italic
`Skipped` treatment. The selected format or answer option MUST be accented and
other choices readable. Only add questions with root `optional: true` MUST offer
the explicit omission semantics specified below; required questions MUST NOT
offer Skip. This decision MUST NOT change init or other controls' defaults.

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

#### Scenario: Invalid schema-constrained answer remains editable

- **WHEN** a native add text input fails strict parsing, required-answer presence policy, or the whole compiled answer schema
- **THEN** shared guided feedback identifies the question and applicable required/parse/schema cause
- **AND** ordinary rejection remains editable without staging or writes, with Skip available only for declared optional questions

### Requirement: Parse arguments before layer discovery and preserve explicit help

All parser failures MUST be handled before current-directory layer discovery,
layer-manifest loading, answer-file reading, schema preparation, prompts, or
writes. A missing or invalid layer manifest or answer file MUST NOT replace the
argument error or produce a duplicate warning for a command whose syntax was
rejected. Only successful operational parsing MUST allow layer prerequisites
or answer-file contents to be checked.

Supported explicit help and version invocations MUST remain successful plain
output on their established stream, with no error headline, status icon, branding,
layer discovery, answer-file reads, validator setup, prompts, or writes. Existing
width-aware help and accepted help/version forms MUST remain unchanged. A clap
help-on-missing-input failure MUST NOT be treated as a successful explicit help
request.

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

#### Scenario: Help and usage precede a bad answer file

- **WHEN** add help or a rejected invocation includes `--answers` naming a missing or malformed file
- **THEN** the parser outcome is produced without reading the file or preparing schemas
- **AND** no prompt, duplicate warning, or write occurs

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
by the established fallible path. Existing stream assignments, including guided
add completion on stderr without duplicate stdout, warning meanings and nonzero
error statuses MUST remain unchanged.

#### Scenario: The completion path returns BrokenPipe after an update

- **WHEN** reference and/or answer replacement succeeds and the established fallible completion write/flush path returns BrokenPipe
- **THEN** the command fails and attempts a diagnostic retaining the updated state and delivery cause
- **AND** it does not roll back or claim that no files changed

#### Scenario: Completion reporting fails after creation or a no-op

- **WHEN** the established fallible completion write/flush path returns an error after creation or a fully answered all-repeat add with no new references or answers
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

## ADDED Requirements

### Requirement: Adapt flexible answer schemas to a small set of native prompts

Eligible add collection MUST use one guided cliclack session, after complete
verification and preparation, with one opening and no final confirmation.
Each prompt MUST identify verified source layer and exact question identifier,
plus the normalized `title` when usable and useful `description` context.
Missing title MUST fall back to the identifier without making the schema invalid.
No session MUST open if no answers remain missing.
The session-wide instruction that empty text is always a string answer MUST be
removed. Optional prompts MUST be labelled optional and give local omission
guidance; required empty rejection MUST give field-specific correction.

The adapter MUST specialize only from normalized top-level schema information,
in this priority order:

1. A finite top-level `enum` MUST use native select with original JSON value
   payloads and typed indices independent of displayed labels. Each enum member
   MUST first pass the whole compiled question validator, applicable shared
   required-answer policy, and resource limits;
   only admissible members MUST be displayed in their original relative order.
   For required questions the first admissible member MUST initially be
   highlighted, not persisted until acceptance. Optional questions MUST add a
   distinct typed Skip action and initially select it, without changing candidate
   order or converting a payload named `Skip` into that action.
2. An unambiguous single top-level string type MUST use native raw text input.
   Required empty submission MUST remain at the field with required-answer
   correction, even when the source schema permits an empty string. Optional
   empty Enter MUST omit the answer. Non-empty text MUST remain raw and untrimmed.
3. A required unambiguous single top-level boolean type MUST use native confirmation.
   Both true and false MUST be checked by the whole compiled schema, with no
   value supplied until explicit acceptance. Required questions MUST retain the
   existing native confirmation path; optional booleans MUST use a native choice
   control with typed true, false, and Skip, initially selecting Skip. False MUST
   remain an answer, not cancellation or omission.
4. An unambiguous single integer or number type MUST use native text input,
   parse one strict JSON value, and validate it through the shared checks.
   Optional empty Enter MUST skip before parsing.
5. Complex or ambiguous schemas, including object/array/union/composition,
   reference-only and boolean schemas without a specialized top-level form,
   MUST use native JSON text input with maintained strict parsing and the same
   whole-schema and required-answer validation. Optional empty Enter MUST skip
   before parsing; explicit JSON `""` MUST remain an intentional optional value
   if its source schema permits it.

Required literal `false` schemas and required top-level enums with no admissible
members MUST produce an attributed refusal before prompts, not an endless
unanswerable flow.
Optional top-level enums with no admissible members MUST offer only Skip.
Malformed definitions, setup/reference/resource/evaluation failures, including
failures filtering optional candidates, MUST remain fatal and MUST NOT become
skip-only flows or editable retries.
Other schemas MUST NOT require general satisfiability analysis. Every submitted
answer, including enum payloads and boolean confirmation, MUST use the same
compiled source validator and required-answer policy as file/inline/saved/final-plan
values. Prompt classification MUST NOT be a second acceptance grammar, coerce
values, silently insert defaults, or interpret `default`/`examples` as answers.
JSON text parsing MUST reject duplicate
decoded keys at every depth. No nested-widget framework, custom-entry enum
action, per-question flags, remembered skips, reset command, or secret widget
MUST be introduced.

Required empty Enter at any text control MUST stay at the field with required
feedback before parsing, not a JSON syntax error or skip. An explicitly decoded
required empty-string value MUST fail the shared required-answer rule too.
Empty optional text submission MUST mean genuine omission, not a saved empty
string, null, tombstone, or skip marker. Clear-and-Enter guidance MUST be local to
optional text controls, including numeric/JSON input. Whitespace MUST NOT be
trimmed into omission. Accepting an optional JSON empty string or typed enum
empty string MUST remain different from skipping; all provided values still
validate. Omission decisions MUST remain in memory until collection finishes,
and MUST NOT create an otherwise unneeded empty answer group or count as saved
answers. An unanswered optional MAY be offered on explicit re-add because no skip
is remembered.

External prompt/description/ID text, choice labels, completed answers, paths, and
validator causes MUST use shared display-only escaping. Controls, newlines,
Unicode separators, and bidi controls MUST be inert without changing actual
values. Typed payloads MUST NOT be reconstructed from escaped labels. Native
wrapping, scrolling, cancellation, and readable colour-disabled states MUST
remain available.

#### Scenario: Enum values retain JSON types and whole-schema filtering

- **WHEN** an enum contains string, boolean, numeric, null, array, or object values and other schema keywords exclude some members
- **THEN** select displays only members accepted by the full validator and applicable required-answer policy, in original relative order
- **AND** accepting an option submits its original JSON payload through that same validator, not a label or stringified substitute

#### Scenario: A required finite schema has no admissible answer

- **WHEN** a requested missing required question uses literal false or an enum whose every member fails the whole schema and required-answer policy
- **THEN** add fails with source/question attribution before any question, staging, or update
- **AND** it does not silently choose a member, weaken constraints, or loop forever

#### Scenario: Required empty text stays at its native field

- **WHEN** empty Enter is submitted at any required raw-text, numeric-text, or JSON-text control
- **THEN** native required-field feedback keeps the user at the field before parsing, without saving or skipping

#### Scenario: An explicit required JSON empty string is rejected

- **WHEN** a required raw-text or JSON-valued control submits an empty-string answer that the source schema would allow
- **THEN** required-answer feedback identifies the field and requests a non-empty answer, with no writes or skip
- **AND** correcting it continues through the existing native control and shared validation

#### Scenario: Optional empty Enter omits raw numeric and JSON answers

- **WHEN** empty Enter is submitted at an optional raw-text, numeric-text, or JSON-text control
- **THEN** the question is skipped before parsing or value validation, without saving an empty-string answer or skip record
- **AND** the prompt is labelled optional with local clear-and-Enter guidance, not a session-wide quoted instruction

#### Scenario: Whitespace and intentional JSON empty strings are distinct from skip

- **WHEN** text contains only whitespace, or an optional JSON control receives the explicit JSON text `""`
- **THEN** whitespace is not trimmed into skip and non-empty JSON text follows strict parsing
- **AND** an intentional optional empty-string value is accepted if schema-valid, while raw non-empty string input remains unchanged

#### Scenario: Optional typed Skip never collides with answer payloads

- **WHEN** an optional enum contains a string labelled `Skip`, false, or an empty string, or an optional boolean asks for true/false
- **THEN** native choices include a separate typed Skip action, initially selected
- **AND** selecting a value validates and retains that original value while selecting Skip omits the answer; false is not cancellation

#### Scenario: Optional finite enum permits skip even with no admissible value

- **WHEN** an optional top-level enum is empty or every candidate is ordinarily rejected by its schema
- **THEN** the native optional choice offers Skip only without an unanswerable error or infinite retry
- **AND** any definition/setup/reference/resource/evaluation failure still stops the operation instead of being suppressed

#### Scenario: Boolean confirmation is still schema-constrained

- **WHEN** a boolean schema also has a constraint allowing only one boolean value
- **THEN** the submitted true or false value is checked against the entire schema
- **AND** a disallowed result is rejected rather than accepted because the control was boolean

#### Scenario: Numeric text uses the maintained strict decoder

- **WHEN** numeric input contains a valid JSON number, a quoted numeric string, a leading-zero form, or text failing a numeric bound
- **THEN** parsing and the whole schema determine acceptance without coercion or a separate numeric acceptance grammar
- **AND** rejected input stays editable without staging or writes

#### Scenario: Complex answers use one generic JSON input

- **WHEN** an object/array/union/reference/composed schema cannot select a clear top-level specialization
- **THEN** native JSON text input accepts any strictly decoded value that passes its full compiled schema, required-answer policy where applicable, and limits
- **AND** nested object required-properties retain standard meaning without a custom form engine

#### Scenario: Defaults and examples are not answers

- **WHEN** a missing question declares default or example annotations
- **THEN** input is not silently filled or completed from them
- **AND** an answer exists only after explicit valid submission or saved/file reuse

#### Scenario: Display controls remain inert while values remain exact

- **WHEN** question text, IDs, enum data, descriptions, completed answers, or diagnostic causes contain escape controls, line separators, bidi controls, or literal backslashes
- **THEN** display uses the shared escaping boundary without terminal execution or spoofed layout
- **AND** accepted payloads and source bytes remain unchanged

#### Scenario: Native long-list and narrow-terminal behaviour survives

- **WHEN** a long enum or large label is displayed in a bounded narrow or colour-disabled terminal
- **THEN** native scrolling and wrapping retain all admissible choices and readable attribution/selection
- **AND** no truncation-based data change or replacement prompt renderer is used

#### Scenario: Skipping repeated optionals leaves the layer manifest untouched

- **WHEN** existing references and required answers need no change and the user skips all unanswered optionals
- **THEN** guided completion reports a true no-op without answer insertions, staging, or a duplicate stdout result
- **AND** a later explicit re-add may offer those unanswered optional questions again

#### Scenario: Supplied optional answers never bypass validation or route isolation

- **WHEN** file/inline input omits optional answers but supplies every required answer, or supplies an invalid optional value
- **THEN** omission is allowed and a provided invalid value fails, both entirely without prompts in an eligible terminal
- **AND** required empty strings and missing required answers fail while inline/file detection and no-fallback rules remain unchanged

### Requirement: Match init presentation without importing metadata constraints

Add question presentation MUST follow init's `optional_input`, `metadata_input`,
`collect_ready_input`, and author/contact-selector patterns in
`src/interaction.rs`. It MUST use the same cliclack theme/control layout, dim
`(optional)` annotation, native in-place required feedback, Skip row, dimmed
italic `Skipped` accepted-omission display, cancellation, and one stderr
completion. Small suitable presentation helpers SHOULD be reused, not replaced
with a separate add interaction language or framework. Meaningful source/question
attribution MUST remain readable without a new visual style.

Optional text retry feedback MUST explain the actual schema/input correction
and use init's `or clear the field and press Enter to skip.` recovery. Guided init
and add MUST proceed from the concise operation introduction directly to their first prompt,
without generic opening instructions about Enter, required questions or empty
text. Useful local placeholders, native control hints, validation recovery and
necessary safety warnings MUST remain available; verbose redundant guidance MUST
NOT be repeated for every question.

#### Scenario: Begin guided input without generic instructions

- **WHEN** guided init or add opens its session
- **THEN** its first prompt follows the operation introduction without an instructional log line
- **AND** local optional-input help and correction remain available when relevant

UX parity MUST NOT import init's metadata non-blank rules, name defaults, or
author discovery into dynamic questions. Whitespace and source constraints MUST
keep their agreed semantics; schema defaults MUST remain annotations, not
automatic prefills. The initial Skip selection for optional dynamic enum/boolean
controls MUST NOT change init's existing selections or redesign init.

#### Scenario: Required and optional controls follow init frames

- **WHEN** actual init and add required/optional entry, rejection, Skip, completed omission, cancellation, and completion are reviewed in styled and `NO_COLOR` terminals
- **THEN** add retains init's native layout and interaction conventions, with readable source/question attribution and optional annotations
- **AND** omitted values display `Skipped`, required rejection stays in place, and optional recovery uses local clear-and-Enter wording without duplicate completion or repeated verbose help

#### Scenario: Shared presentation does not share metadata acceptance

- **WHEN** a dynamic question allows whitespace or an optional intentional JSON empty string, or declares a schema default
- **THEN** reuse of init presentation neither applies init's non-blank metadata rules nor prefills the default
- **AND** source validation and required/optional presence policy alone determine acceptance

### Requirement: Cancel add collection without saving partial progress

Escape/Ctrl-C during any missing-answer prompt MUST cancel the entire add with
nonzero exit and exactly one cancellation/no-files-changed report. Already
accepted answers MUST stay in memory and be discarded with pending reference
changes. Cliclack cancelled-field state MUST NOT cause a duplicate generic
application error. Unexpected EOF, prompt failure, or interrupted I/O MUST remain
operational errors with actual causes, not deliberate cancellation.
No input failure or cancellation before replacement MUST produce success,
staging, partial reference writes, or answer writes. Post-replacement reporting
failure MUST instead retain already-updated state.

#### Scenario: Cancel after multiple questions and sources

- **WHEN** answers were accepted and optionals skipped, then Escape or Ctrl-C occurs on a later required or optional question for the same or another source
- **THEN** add exits nonzero with one cancellation/no-files-changed report and no stdout success
- **AND** source bytes, destination bytes/permissions, and answer files remain unchanged and no staging file exists

#### Scenario: Unexpected input failure after an answer

- **WHEN** input ends or native prompting returns an I/O error after accepted progress
- **THEN** add reports the failure separately from deliberate cancellation and exits nonzero
- **AND** no reference or answer is staged or persisted

### Requirement: Document the generic explicit-answer alternative in add help

Clap add help MUST describe the long-only `--answers <VALUE>` option as an inline
strict-JSON map or file path selecting entirely prompt-free execution. It MUST
explain leading-`{` detection and the `./` escape for literal brace-prefixed paths,
without introducing `--answers-json` or automatic parse-to-file fallback. Help MUST keep
required source arguments, global `--non-interactive`, existing source-path
semantics, and plain width-aware output. It MUST NOT imply per-question flags,
answer-file fallback questions, automatic defaults, rendering, or registry
support. The option MUST remain scoped to add, not init or root.

#### Scenario: Discover the automation route

- **WHEN** add help is requested
- **THEN** it shows the shared inline-or-file option and explains its prompt-free behaviour alongside required sources
- **AND** it reads no file, prepares no schemas, and preserves successful plain stdout help

#### Scenario: An option missing its value is a parser failure

- **WHEN** `--answers` has no value or is supplied to init rather than add
- **THEN** clap reports the corresponding usage error through shared presentation before operational dispatch
- **AND** no file reads, prompts, or writes occur
