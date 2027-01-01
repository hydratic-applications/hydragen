# Project guidance

## Alignment with the foundations

Read [FOUNDATIONS.md](FOUNDATIONS.md) before exploring, proposing, or implementing
changes to Hydragen. Check proposals and significant implementation decisions
against its problem statement, guiding values, and scenarios.

After significant changes, review whether the foundations need additional
specificity, context, or clarity. Update them where warranted without overruling
the core philosophy to accommodate an implementation. Surface conflicts for
discussion, keep unresolved questions open, and make any revisions to the
foundations explicit and explained.

## OpenSpec planning and decisions

Read [openspec/design-questions.md](openspec/design-questions.md) when exploring,
planning, or implementing changes. It records unresolved product and design
choices; it is not a specification of agreed behaviour.

Identify which questions affect the current change and resolve only what that
increment needs. Do not silently turn an unanswered question into a product
commitment or require every question to be answered before work can begin.

Record decisions and their rationale in the relevant OpenSpec change's design
and specifications. Update the question list with a brief resolution and a link
to that decision. Reflect agreed product beliefs, goals, and meaningful constraints
in FOUNDATIONS.md where appropriate; keep implementation details in OpenSpec.

## Terminology and glossary

Consult [GLOSSARY.md](GLOSSARY.md) when unsure what a Hydragen term means or which
term to use. Use its terminology consistently in documentation, discussions, and
code rather than introducing alternative names for the same concept. Use "layer
manifest" in full for Hydragen's identifying file, including in CLI text, code
names, and tests; reserve bare "manifest" for unrelated tools such as Cargo.

When exploration, design, or implementation introduces a new term or clarifies an
existing one, consider adding or updating its glossary entry. Check existing
entries first to avoid duplicates. Keep definitions concise, understandable
without prior conversation, and limited to agreed meaning; do not use a glossary
update to settle an unresolved design question. Raise ambiguous or conflicting
definitions for discussion before changing their meaning.

Keep glossary entries focused on what a term means based on agreed decisions.
Do not include design-status commentary such as "not yet decided" or lists of
unresolved questions. Keep those in openspec/design-questions.md or the relevant
OpenSpec change instead.

Within the glossary, link references to other defined terms to their headings on
the same page, including plural and possessive forms. For example, write
`A [contribution](#contribution) that...` in the addition definition. Avoid links
from a term's definition back to itself. When adding or revising entries, check
for missing cross-references and confirm that the links target existing headings.

## Developer-facing documentation

**Clarity without loss of meaning.** Write all developer-facing documentation,
including FOUNDATIONS.md, for developers who are new to Hydragen and have not read
the conversations behind it.

Use clear, simple language and concrete examples. Avoid unnecessary technical
jargon; when a technical term is needed, explain it on first use. Include enough
context to understand the problem, the proposed benefit, and the practical
consequences without relying on prior discussion or external links for essential
meaning.

Simplify wording and structure without dropping requirements, important details,
examples, or distinctions. Keep writing concise by removing repetition and vague
phrasing, rather than removing information or leaving assumptions unexplained.

Keep each section focused on what its heading promises. Lead with the information
readers are looking for, so they can quickly find the answer. Place origin stories
and background where they explain the motivation, rather than make readers infer
who the product is for or what it does.

**Required review before completing any documentation change:** Read the revised
text from a first-time reader's perspective and ask: **Can they understand what
each statement means and why it matters?** If the answer depends on prior
conversation, unexplained terms, or unstated assumptions, revise the text before
considering the change complete. Preserve its meaning and essential detail while
making it understandable.

### README scope

Keep README.md a concise entry point for human developers, not an exhaustive
technical reference or a running record of changes. Focus on what Hydragen does,
its current limitations, getting started, everyday usage, and essential safety
and automation guidance. Prefer a few useful examples over repeated explanations
of the same behaviour.

Describe user-facing choices, defaults, and rules at the level needed to use the
tool. Do not turn each option or supported feature into its own technical
tutorial. Leave implementation details, exhaustive edge cases, internal
validation rules, detailed test coverage, and historical corrections out of the
README; link to the relevant specification or focused reference when readers
need that detail.
Agent-specific technical guidance belongs in agent-facing documentation or
interfaces, not in the human introduction.

When behaviour changes, revise the existing explanation rather than appending
another implementation summary. Before adding detail, ask whether a developer
needs it to understand, try, or safely use the current tool. Preserve important
requirements in their appropriate reference rather than duplicating them all in
the README.

## Maintaining the foundations

Keep FOUNDATIONS.md focused on the product: what Hydragen is, the problem it
addresses, its guiding values, comparisons with existing approaches, and meaningful
scenarios. Keep development workflow and document-maintenance instructions here in
AGENTS.md. Keep unresolved planning questions in openspec/design-questions.md.

When updating the foundations, integrate new insights into the document as a whole.
Reconcile overlaps and remove duplication rather than appending sections in the
order of conversation. Preserve agreed meaning and essential examples.

Maintain deliberate, numbered guiding values with clear, stable names. Refine
their wording thoughtfully and avoid adding redundant values for each new insight.

Capture examples supplied by the user in the scenarios section. Extend or merge
an existing scenario when an example illustrates the same underlying point; add a
distinct scenario when it contributes a meaningfully different use case or
constraint. Preserve concrete details that explain why Hydragen is useful.

Keep comparisons balanced and grounded in primary sources. Explain when an
existing approach is useful as well as its tradeoffs against Hydragen's needs.
Distinguish limitations of a particular template or workflow from limitations of
the tool itself, and distinguish Hydragen's intended goals from proven capabilities.

Keep comparisons concise and scannable, using consistent fields for the good use
case, core tradeoff, and Hydragen's goal. Lead with concrete consequences for a
developer; avoid repeating abstract goals or cataloguing every feature. Keep
supporting detail in source links and meaningful scenarios.

Record time-sensitive maintenance evidence as dated observations with primary-source
links. Distinguish commit and release inactivity from confirmed archival or an
explicit end of maintenance; do not infer abandonment from commit age alone. Treat
these observations as historical snapshots rather than rolling status claims.
Keep each tool's maintenance observations alongside its comparison, rather than in
a separate maintenance section.
Periodic automated refreshes are planned in the pending OpenSpec change
`automate-maintenance-snapshots`. Until that workflow is implemented, recheck when
a concrete adoption decision or new evidence warrants it. Once implemented, keep
scheduled updates limited to source-backed observations; qualitative judgements
and changes to the core philosophy remain deliberately authored.

## Development workflow

Start small and focused, then grow incrementally as each part becomes understood
and comfortable to use. Explore enough to support the next useful increment;
avoid researching, designing, and implementing everything upfront.

Keep each iteration and addition of code focused and reviewable. Balance meaningful
progress with manageable scope: excessively small increments can slow progress and
create review and testing fatigue, while oversized increments can become
overwhelming.

### Compatibility review

Follow [the versioning policy](docs/versioning.md). Before final 1.0.0, breaking
changes are allowed without preserving or migrating historical formats and
behaviour. Do not add per-increment compatibility assessments, require version
bumps, or stop for approval solely because a development contract changes.
Current correctness, data preservation within an operation, filesystem safety,
and runtime layer-version checks still need tests.

The top-level `changes/` directory and its versioning ledger are retired. Do not
reintroduce that directory, assessment records, or historical-release evaluator
machinery when implementing work or merging an older branch. Remove obsolete
assessment files brought in by those branches. `openspec/changes/` is separate:
keep using it for proposals and design decisions. Historical OpenSpec references
describe the earlier implementation, not a requirement to restore it.

From final 1.0.0, patch/minor releases must preserve supported public contracts;
deliberate breaking changes require a reviewed major. Establish appropriate
compatibility tests and release safeguards before publishing final 1.0.0.
The stable-release workflow remains pending, not implemented by current CI.

## Schemas and implementation assets

### Operation-specific validation policy

Follow the foundations' distinction between checking validity and requiring it
for an operation. In new or revised command designs, identify the facts that must
be valid to execute safely. Configuration issues outside those prerequisites
do not automatically refuse the operation or produce warnings. Warn only about
actual limitations or consequences relevant to the requested work, not unrelated
pre-existing defects or incompleteness of an unrequested configuration audit.
Issues that prevent safe interpretation, selection, preservation or execution
remain blocking errors. Successful work must not certify unrelated configuration.

Keep the maintained schema and shared validators authoritative; this policy
changes the consequence of a finding, not its validity or the schema's acceptance
rules. Do not silently skip required checks, normalize invalid values, migrate
ambiguous answer groups, discard unrelated data, or bypass
parse/resource/filesystem safety.
When continuing with issues, preserve unrelated decoded values and distinguish
existing findings from problems introduced by the planned change. Do not require
a wholly valid final document merely as a proxy for proving a targeted safe edit.

Relevant warnings should identify useful layer manifest/member locations without
repeating the same path or completed-state paragraph. Once a dedicated checking
command exists, point to its implemented command path for a complete report;
until then, do not advertise a nonexistent command or settle its
name here. Keep schema machinery/setup failures distinct from content findings.

Remove has a bounded operation-specific contract described below and in the
[removal prerequisite design](openspec/changes/validate-removal-prerequisites/design.md),
with the implemented reporting/inspection refinement in
[focus-operation-diagnostics](openspec/changes/focus-operation-diagnostics/design.md).
Earlier prerequisite verification describes its own implementation snapshot,
not evidence for the revised reporting behaviour.
It is not a general tolerant-loading mode. Generic strict loading, identity,
validation and encoding, plus add and init, retain their existing full-validity
gates. Further operations need their own reviewed prerequisites, preservation
proof and warning/error policy; do not use this direction as an unchecked bypass.

### Maintained schema and assets

Source code, tests, and build scripts must never load or embed files from
`openspec/`. Required implementation assets, including schemas and test fixtures,
must live in maintained project locations outside it. Documentation may still link
to OpenSpec specifications and planning decisions.

Use `schemas/layer-manifest.schema.json` to determine layer manifest content validity
for every parsed format (YAML/YML, TOML, JSON, and JSONC), flags, guided answers,
directory-name defaults, and complete candidates before writing. For remove,
schema findings inform the bounded prerequisite/proof policy below rather than
requiring whole-document validity; all other strict contracts remain. Field validation
must use definitions from that same schema, not duplicate constraints in ad hoc
predicates or separate field schemas. This includes layer names, dependency
references, and strict exact SemVer versions: do not add a second acceptance
grammar or SemVer parser policy. Classify validated references through the shared
schema-backed API. Keep presentation and input interpretation
(such as treating an empty optional prompt answer as omission), format parsing,
native path interpretation, filesystem resolution, cross-layer relationship
checks, repository-location checks, and safe file creation/replacement separate
from content validity.

Every layer manifest requires `hydragen`, using schema-owned exact/bounded
syntax and shared version definitions. Interpret ordered bounds and SemVer
precedence separately from lexical validity, with no second acceptance grammar
or machine-integer component limit. Prepare bundled schema and build-version
machinery before operational work. After decoding, check root/`hydragen` and
running-version support before remaining content interpretation or source-question
compilation. Content-only validation is not operational eligibility. Missing,
invalid or unmet declarations fail without questions, staging, formatting, repair,
fallback, warning-only continuation, or a force/ignore route.

The former `compatibility` root key is not an alias or migration source. A valid
former-key value cannot satisfy missing or invalid `hydragen`. With valid
`hydragen`, preserve any `compatibility` extra and nested literal keys as
uninterpreted data under the existing extra-field and canonical-formatting rules.

Init generates `hydragen` from the executable: exact `=VERSION` for major-zero
or prerelease builds; `>=MAJOR.MINOR.PATCH <NEXT_MAJOR.0.0` for final releases from
1.0, without endpoint build metadata. Add no input flag, prompt, runtime-version
override, or extra routine status. Keep `Metadata` as descriptive name/author/
description input, not a caller-supplied compatibility default. Build a complete
validated init document around it. A loaded layer manifest retains its actual
declaration in both the complete document and explicit compatibility field;
validation never fills it. Guarded init and verified add planning/execution own
write-policy enforcement; raw `replacement::replace_layer_manifest` is only I/O
for prepared bytes, whose caller owns those checks.

Check every local layer within add's existing direct verification scope, including
repeats and answer-only/formatting-only updates. For genuinely new local
relationships only, additionally check the source's existing local graph for a
path back to the destination, using schema-backed classification/loading and
each edge's own declaring-directory base. Do not audit pre-existing downstream
cycles, scan unrelated existing destination branches, collect transitive answers,
or fetch published sources. Revisited identities terminate normally; an incomplete
local check fails distinctly without claiming a cycle. Later compatible use
preserves declaration text unchanged. Broader support or a raised minimum is an
intentional author edit with review/testing, not formatting. Report missing,
malformed, empty/reversed, unmet,
and internal setup failures distinctly through shared diagnostics; mismatch means
no declared support, not proven malfunction. See
[layer compatibility](docs/layer-compatibility.md) for recovery and old-binary limits.

For source-defined layer questions, the maintained schema owns the question and
answer containers, identifiers, alias structure, and question-root boolean
`optional` metadata. Omitted `optional` or `optional: false` means required;
boolean question schemas are required by default. Interpret this metadata only
at an object question's root, never in nested schemas or literal data. It is not
a third alias or JSON Schema's object-property `required` keyword.
Each question's declared JSON Schema owns its value constraints. Required answers
also reject the empty string through a maintained standard schema definition and
the shared validator API, not an ad hoc Rust acceptance predicate. Keep presence
policy separate from source-schema compilation; do not wrap or rebase a source
schema in a way that changes local reference resolution. Share both checks across
saved, file, inline, prompted, and final-plan values. Do not trim or normalise:
whitespace-only strings remain source-schema-controlled, and provided false,
zero, null, and empty containers are values, not omission. Normalise only
`prompt` to `title` and `choices` to `enum`, in memory at schema locations, never
in stored source or literal data. Treat invalid source-authored schemas as
attributed content failures, distinct from failures preparing Hydragen's bundled
schema machinery. Keep supported-dialect/reference and resource-limit refusals
explicit rather than silently weakening validation or suppressing failures for
optional questions.

Derive answer keys through the shared schema-backed reference API: exact stored
paths for local dependencies, classified versionless names including scopes for
published dependencies. Keep keys separate from declared display names and
resolved directory identity. Strict complete-document loading/validation and final
candidates must run shared offline association checks, separate from structural
schema and source-question validation: reject duplicate declaration-derived keys
even without answers, and require every saved group, including empty groups, to
match one direct declaration. Do not read sources to establish this association.
Remove uses the same association facts with multiplicity retained to prove cleanup
or preserve uncertain data; it does not require every association to be valid.
Strict add and complete validation forbid saved orphan prerecording; remove's
preserved legacy data and intentional retention do not make those values valid.
Associated extra saved question IDs remain preserved unless their whole group is
proven safe to delete during removal. Standalone
answer maps use the same structural definitions without claiming declaration context.

Use the same effective keys for saved, inline, file, prompted, and final-plan
answers. Alias re-add uses the original retained reference's key; repeated new
aliases use the first retained reference. Supplied groups must match explicitly
requested effective keys, not alternative path spellings or unrequested
declarations. Keep human-facing prompt names distinct from keys. Never assign
association meaning to arbitrary nested answer data.

This is a breaking format change: require manual outer-key conversion in saved
and supplied maps, preserving nested IDs/values. Do not auto-migrate, fall back
to local names, merge old/new groups, or discard orphan values. A legacy local
name that matches a published declaration associates with that published
dependency; do not promise detection of its earlier intent. A manual path change
requires moving the group. Versionless published keys do not promise answer
compatibility, published add/upgrade support, or rendering. See the
[answer-key reference and migration guidance](docs/layer-questions.md#answer-keys-and-declaration-association).

Apply the shared lowercase name policy to every strict loader, init flag, guided
answer, completed directory-derived candidate and removal name projection.
An invalid destination name is not a removal selection prerequisite or by itself
a warning.
Never trim, lowercase, or sanitise
explicit names or names loaded from layer manifests. Directory names and path
text are not layer names. Only omitted init names use the conservative suggestion
transformation below; a supplied `--name` bypasses it and is validated unchanged.
Preserve arbitrary accepted non-blank author strings, author-object names, and
descriptions unchanged. Author also accepts an object requiring name with
independently optional email/URL, and
uninterpreted additional data. Validate nested fields through the maintained
schema's authorName/authorEmail/authorUrl definitions with offline format
assertions, not separate Rust email/URL acceptance grammars. Keep useful nested
schema failures and setup failures distinct. Loading is read-only. Add preserves
author representation and extra decoded values without conversion, but canonical
whole-file formatting owns their written layout.

Archived schemas are historical snapshots: do not synchronize them with maintained
assets, require equality in tests, or use them as build or test inputs.

### Layer manifest field order

Guide canonical output and maintained general-usage examples with the preferred
order `$schema`, `name`, `author`, `description`, `hydragen`, `dependencies`,
`questions`, `answers`, then lexical extras, skipping absent fields. Keep identifying
metadata together before compatibility. Keep optional fields optional: init emits
only name, generated compatibility, and supplied author and description, following
that logical order within native syntax groups; it does not generate `$schema`,
dependencies, questions, or answers.
Init generates an object author with name, email, url in that order, omitting
unsupplied contacts. TOML uses the native document pretty serializer: value
assignments before child table sections at every object/table level. Preferred
or lexical ordering applies within each group, not across native value/table
boundaries. Object authors may use an author table; keep description, `hydragen`,
and dependencies at the root rather than accidentally within that table.
Reading still accepts inline tables and dotted keys. Do not impose nested order
as a validity rule.
Accept any otherwise valid field order without ordering warnings or schema order
checks. Canonical additional root fields follow in lexical order; root author
known fields use name, email, url followed by lexical extras, and other object
members use lexical order. Array order is meaningful and must not change.
Alternative layouts remain valid inputs, not a compatibility output mode.
Preserve tests demonstrating that input acceptance and leave archived artifacts
unchanged.

Hydragen owns the presentation of the complete destination layer manifest.
Successful init/add/remove output uses one native, readable canonical format with LF
line endings and a final newline. Normalize hand-edited layout, comments,
quoting and physical field order; do not retain a source-preserving edit engine
or old compact-output branch. Preserve every decoded configuration value outside
explicitly planned semantic changes, including extra fields, unrelated answers,
author representation and literal
schema data/alias keys. Formatting is not schema normalization or answer
replacement; remove's planned declaration and whole-group deletions are separate
semantic changes. JSONC canonical output may use the pretty JSON subset and discard
comments. Existing comments are accepted as input, not a reason to refuse an
otherwise representable update.

## CLI development

### List presentation

Choose the layout before punctuation for every current and future command.
Use inline lists for short, simple items in a sentence or compact annotation.
Use newline/vertical lists when readers need to scan or compare individual items,
see counted outcome groups, or read long entries or per-item explanations.
Preserve native vertical selectors, help sections, counted dependency groups,
and source-grouped failures. Natural terminal wrapping is not a substitute for
deliberate vertical structure. No universal item-count cutoff is prescribed.

For application-owned inline enumerations, use `a and b` for two items and
`a, b, and c` for three or more (the Oxford comma). Alternatives use `or`:
`a or b` or `a, b, or c`. Apply the same rule in sentences, labelled inventories,
and parenthesised source annotations, in styled and plain output. Use the shared
`inline_list::Conjunction` formatter for dynamic lists; select the conjunction
from the message's meaning, never by parsing rendered English. Preserve item
order, existing deduplication, quoting, escaping, and emphasis; conjunctions and
commas are not part of name-only bold emphasis. One item stays unchanged and
callers omit empty sections. Do not apply English joining to syntax, paths,
priority chains, machine-oriented output, persisted data, or opaque third-party
diagnostic text.

### General CLI review

Follow the [DX value](FOUNDATIONS.md#guiding-values): beauty, enjoyment,
functionality, and ease of use are equally important CLI design goals. Use the
[CLI writing guide](docs/cli-writing.md) for direct, natural application-authored
help, prompts, validation feedback, progress, results, warnings, errors, and tips.
Review these outputs together, including plain output. Consider
whether help is easy to scan, choices and defaults are clear, feedback is
consistent, and errors explain what happened and how to proceed. Assess visual
appeal and enjoyment explicitly; functional correctness alone does not complete
the review. No particular visual style or extra decoration is required. Preserve
the interaction and safety rules below and the foundations' performance value;
surface tradeoffs rather than silently demoting a goal.

When adding or revising command or option help, follow the
[help authoring reference](docs/cli-help.md). Write for a developer who is unsure
what to run: lead with a familiar action verb, name what it acts on, and make its
destination clear where that matters. Explain the task before internal checks or
excluded work. Keep essential invocation rules and meaningful consequences local;
verify focused maintained references cover durable detail removed from help.
Use "command" in user-facing help and application-owned diagnostics, consistent
with the Commands heading. Reserve framework terms such as "subcommand" for
internal APIs where needed; do not rewrite opaque diagnostic details to enforce
wording.
Use established Hydragen terms, but explain unfamiliar concepts locally when
needed to use the command; do not require prior design discussions or a glossary
lookup to understand its basic purpose.

Use shared typed help composition in `src/help.rs`, not per-command spacing or
parsing of finished English. Group related sentences into semantic paragraphs;
use typed bullet lists for comparable rules or choices, with hanging indentation.
Keep examples' argument boundaries, quoting, and continuations intact. Follow the
reference's paragraph/list/example spacing while leaving native clap usage and
argument/option layout authoritative. Describe implemented behaviour, not future
goals; do not turn a summary into an exhaustive reference or repeat generic caveats.

Review affected command pages alongside the root overview in both `-h` and
`--help`, plain/styled output, and 40-, 80-, and 100-column layouts. Can a
first-time reader choose the command, find inputs and defaults, and understand its
destination and effects without source inspection? Check for misleading claims
about repeatability, item counts, or optional arguments. Review complete output
for natural wording and reading effort; passing copy/layout assertions does not
prove readability. Record actual terminal observations and unavailable conditions.
Do not impose identical headings, arbitrary word counts, or irrelevant exclusions
on every command.

For options and positional inputs, explain what they change or supply and what
value the developer should pass. Make scope clear, including whether help is
general or command-specific. For command-specific help flags, name the full
command path rather than say "this command" or "the specified command"; derive
it from the shared command graph, not a separate list or raw argv.
Keep relevant defaults, choices,
required values, flag dependencies, path bases, and safety guidance available
locally without overloading short descriptions. Include these explanations in
the same first-time-reader review; clarity must not imply different behaviour.

When defining command trees, use `-h` / `--help` as the help interface and disable
automatic help subcommands. Teach appending `--help` to the command the developer
wants to understand, rather than introduce a second help route.

For contextual suggestions, follow the foundations' evidence hierarchy: explicit
project declarations, then corroborated project context, then developer-wide
defaults. State the field's meaning, direct versus inferred evidence, ordering and
initial selection, fallback, and permission boundaries in the relevant design and
specification. Preserve alternatives and explicit input; do not transfer evidence
between unrelated fields or infer authorship from ownership. Ground decisions in
primary sources and useful examples, distinguishing observations from statistical
claims. Explain any justified departure in its own design rather than silently
inventing a new ranking rule. This governs suggestion relevance, not a requirement
to replace established Name/format defaults or build a generic scoring framework.

Use clap for argument parsing and help, and cliclack for suitable guided prompts
and interactive feedback. Not every command needs prompts or decorative output.
Choose guided interaction and status styling separately. No command displays
a logo or product/version banner. Introduce guided work once with a concise
operation sentence through native cliclack logging: init uses `Initialise a layer`;
add uses `Add <requested dependency labels> to <destination name>` from the
verified, deduplicated plan, in request order, never unrequested dependencies.
Use the retained reference first, with the local declared name in parentheses,
through the shared add/remove label composer. Batch labels follow the shared
inline-list grammar. This describes intent, not completed work.
One-shot actions use compact feedback without an extra introduction; preserve
explicit help/version. Keep terminal presentation outside
the layer manifest and filesystem logic, and use supported cliclack theme hooks
rather than replace its interaction handling.

Begin each invocation's first actual output with one blank line when all three
standard streams are terminals and CI is disabled. Apply this across commands
and outcomes: help, version, results, warnings, errors and guided introductions.
Spacing is independent of colour, `NO_COLOR`, `CLICOLOR`, `TERM=dumb` and
`--non-interactive`; any redirected standard stream or enabled CI keeps existing
output without the added gap. Use one explicit invocation-scoped delivery state,
not a process-global flag or command-local prefixes. Emit the gap on the first
actual output's channel, never speculative stderr before stdout-only output.
Do not restart it for another message, stream change or guided introduction;
warning-before-session sequences must not double the gap. Claim the attempt
before prefix writing so partial/failed writes cannot repeat it during recovery.
Preserve native session layout, warning best effort, completion flushing,
write-state reporting and existing output-failure policies.

Apply the foundations' responsiveness principle when preparing later CLI steps.
Start safe, useful read-only preparation during earlier interaction when its
inputs are already known, after interaction selection and required safety checks.
Do not postpone the first useful prompt to await optional preparation. Separate
the background work's finite lifetime/resource limits from a short user-visible
wait budget that starts only when its result is needed. For a guided wait that
cannot be avoided, use suitable cliclack progress feedback on standard error and
preserve cancellation; show no loading indicator behind another active prompt or
for results already ready. Keep one owner of terminal rendering and input.
Stop unneeded work and clean up owned child processes on cancellation, timeout,
or leaving the dependent step. Freeze displayed choices before interaction rather
than reordering them as late results arrive, and never use preparation to bypass
confirmation, automation policy, or permission boundaries. Test time spent visibly
waiting, early prompt availability, input responsiveness, progress feedback, late
results, and cleanup, not just total command duration. This is a design principle,
not a requirement to add background work to every command or a generic framework
before a concrete need exists.

When a command offers guided input and input flags, keep those routes separate.
With no input flags, allow a guided flow when interaction is available; any input
flag selects flag-only execution without questions to complete it. For init, the input
flags are `-n`/`--name`, `-a`/`--author`, `--author-email`, `--author-url`,
`-d`/`--description`, and `-f`/`--format`. Short and long forms are the same
options and may be mixed; either spelling selects flag-only execution. Contact
flags require `-a` or `--author` through clap before operational
dispatch. Contact flags and `--non-interactive` remain long-only; keep clap's
help/version defaults (`-h`/`--help`, root `-V`/`--version`) without lowercase
`-v`. Explicit format alone selects flag-only execution; the inferred YAML
default does not count as an input flag. Global controls such as
`--non-interactive` are not input flags.
On the flag-only route, preserve input overrides, apply documented defaults
without prompting, and reject missing input that has no default.
For an omitted init name, derive a best-effort suggestion from only the current
directory's native final component, decoded losslessly as UTF-8. Remove only
supported Latin accents using maintained Unicode composition data and
original-character/attachment evidence: a precomposed
letter must canonically decompose to an ASCII letter plus supported accents and
recompose to that original letter. Supported accents are combining marks that
Unicode composition data can combine with an ASCII Latin letter. An original
combining mark must attach to an ASCII or supported precomposed Latin letter
(possibly through other supported accents) and canonically decompose entirely
to supported accents. Marks after digits, dots, spaces, underscores or hyphens,
standalone marks, variation/enclosing marks, canonical symbols such as
Kelvin/Angstrom signs, compatibility substitutions, and any unsupported remainder
make the entire suggestion unavailable. Never globally
decompose text and strip all marks or salvage the supported portion.
After accent removal, allow only ASCII letters, digits, dots, underscores, hyphens
and ordinary spaces as transformation input. Remove surrounding ordinary spaces,
lowercase ASCII letters, and replace consecutive underscore/space runs with one
hyphen, preserving existing dots, hyphens and digits. Require an ASCII letter or
digit for usefulness and validate the complete candidate through the maintained
schema; this heuristic does not constrain explicit names. Do not truncate, strip
forbidden prefixes, infer a scope, invent a fallback, rename the directory, or use
project/account names. See the
[suggestion design](openspec/changes/suggest-safe-init-layer-names/design.md#treat-directory-names-as-suggestion-input-not-explicit-metadata).

Guided Name shows an available suggestion as its Enter-accepted editable default.
Without one, open an empty required Name prompt with no warning or fabricated
default; empty submission stays at Name with required-field feedback.
Flag-only execution uses the same deterministic candidate, or fails with the
actual reason and `--name` recovery when unavailable, without questions or writes.
Internal schema setup failures remain fatal before prompts or discovery.
Flag-only execution performs no author discovery: do not read
project authors, look up local identity, probe
`gh` or its authentication, or make GitHub requests. Interpret explicit `--author`
as full unambiguous npm shorthand with a name and optional `<email>` then `(URL)`,
or otherwise as the literal author name. Only explicit URI schemes identify URL
suffixes. Separate syntax recognition from schema-backed component validity;
captured invalid contacts are errors, not literal fallback. Preserve explicit
payloads except recognised delimiters/separators. Do not reinterpret explicit
object names, selected name labels, or Git/account names. Equal shorthand/contact
flag values deduplicate; differing values fail with both flags identified, and
every explicit value is validated. Omit unsupplied metadata instead of prompting.
Omitted format defaults to `yaml` (`layer.yaml`). Guided init asks Name, Author,
unresolved Author email, unresolved Author URL, Description, then Layer manifest
format, with choices labelled by extensions without a leading dot in priority
order: `yaml`, `yml`, `toml`,
`json`, `jsonc`.
The selector starts on `yaml`, accepted by Enter. Each choice still creates its
fixed `layer.<extension>` filename. Format is separate from
layer manifest metadata and does not override read-time priority.

Guided init offers directly declared authors from the init directory's
`package.json`, `Cargo.toml`, and `pyproject.toml` first, then a corroborated
repository organisation, then the established Git/GitHub-profile/local-account
identity order, with remaining GitHub organisation memberships last. Collect all
usable names rather than stopping at the first source, and group names by exact
equality after trimming surrounding whitespace, retaining all distinct source hints. Read
project declarations as data only: do not execute project tools, follow symlinks,
search other directories, or resolve inherited or dynamic authors. Optional
read-only GitHub requests use only `gh`'s existing authentication for the selected
host/account; never initiate login, request permissions, or change accounts.
Missing tools, credentials, connectivity, permissions, or usable source data are
silent, non-fatal discovery failures; retain other names and support offline use.
Keep credentials and source/membership records out of the layer manifest. Use the
maintained schema's author-name definition for discovered names; internal schema
failures remain errors, not an empty discovery result. The
[author-suggestion design](openspec/changes/archive/2026-10-20-suggest-init-author/design.md) defines
the original supported fields, source order, host selection, and resource limits;
the contextual refinement below adds ranking evidence without new names or contacts.

Repository corroboration uses only a confirmed init working-tree root (including
supported linked worktrees), a local non-symlink `.git` file or directory, and one
unambiguous effective `origin` fetch repository. Isolate inherited repository-routing
environment variables for context commands without changing baseline identity
discovery or ordinary Git configuration/includes. Read identity first; all context
Git work shares its remaining 500 ms execution budget and existing cleanup bounds.
Inspect NUL-framed raw origin/rewrite evidence before effective URL interpretation;
never allow rewriting or normalization to hide credentials, controls, traversal or
other unsafe structure. Use fixed read-only arguments without opening a transport.
Match only already accepted organisation host/login records on the selected GitHub
host/account, case-insensitively for identity comparison without changing metadata.
Do not substitute `upstream`, push-only URLs, other remotes/hosts, inferred account
types or extra API requests. Missing, unsupported, unsafe, ambiguous or unmatched
context preserves baseline suggestions without warnings or a new wait budget.
Keep typed ranking evidence separate from source/contact records; promote groups
after exact-name grouping without reordering original provenance or contact pools.
The [contextual author design](openspec/changes/archive/2026-11-30-prefer-contextual-init-authors/design.md)
records the rationale, supported context, safeguards and deferred extensions.

When names exist, use the native single-choice `Author (optional)` selector with
grouped names, then `Enter another author` and `Skip`. Initially select the
first project-declared, repository-corroborated, or developer-identity name in that
order, including project-declared organisations. A name supported only by GitHub
membership is not evidence of authorship and must not be initially selected;
if only such names exist, start on
`Enter another author`. Accepting a name retains its typed frozen group and proceeds
to optional contacts; `Skip` omits the entire author and proceeds to Description
without contact prompts. With no names, bypass the selector and use the same
empty optional Author text-input function as
`Enter another author`. Empty submission omits author and proceeds to Description,
without restoring a suggestion or returning to the selector. Keep action values
separate from name strings, use native scrolling for long lists, and show the
accepted name or `Skipped`, never source hints or action labels as metadata.

Custom Author text uses the same shorthand interpreter as flags. Captured contacts
skip their later prompts; keep accepted shorthand visible in the original Author
answer, without synthetic completed rows. Plain custom names have no inferred
contacts, even when identical to a discovered group; do not recover groups by text.
For each unresolved contact, use only the selected group's source records and
independently group trimmed exact-equal values with actual contact-source hints.
Keep differing values, source order, and provenance; do not case-fold email or
normalise URI spelling. Email Skip/custom entry must not filter the URL pool.
With suggestions, use native `Author email (optional)`/`Author URL (optional)`
selectors, all choices then `Enter another email`/`Enter another URL` and `Skip`,
initially selecting the first suggestion. Without suggestions or after custom
entry, use shared empty optional text input with no default or return to selector.
Empty text/Skip omits only that field. Reuse stable compact source summaries,
typed actions, completed-value/Skipped presentation, and cancellation. Derive each
contact summary only from structured records supplying that exact contact, never
from all selected-name sources or by parsing detailed hint text.

Retain same-entry npm email/URL and Cargo/Python email as discovery evidence;
skip malformed/ambiguous source shorthand but independently discard invalid
contacts rather than valid extractable names. Pair GIT_AUTHOR_NAME only with
GIT_AUTHOR_EMAIL. Git name/email pairs require one distinct usable name in the
same scope/origin/author-or-user family; ambiguous buckets keep names only. Do
not cross-pair scopes, origins, families, or environment/config values, expose full
origin paths, or derive contacts from system usernames, generic EMAIL, project
homepages, or repository URLs. Local account sources remain name-only.

Use only public GitHub viewer/organisation email. Reuse existing profile/page
requests, matching viewer host/login before enrichment; no private-email lists,
per-organisation detail calls, permission requests, retries, or guessed noreply
addresses. Include headers with the existing REST profile response and request
GraphQL viewer email only when `X-OAuth-Scopes` advertises `user`, `read:user`, or
`user:email`. Missing or insufficient scope evidence omits that optional field,
not organisation discovery; never use REST `/user` email or unrequested viewer
email. Do not probe authentication or retry to determine access. Offer valid
declared website before profile URL, retaining both; ignore
scheme-less websites independently. Construct profile fallback URLs only from
safe authority/path components of the known host/login, never display safety alone.
Missing contacts must not remove usable names. Written contacts require explicit
entry/selection; shared layer manifests may publish locally private contact data.
The [author-contact design](openspec/changes/archive/2026-11-30-extend-init-author-details/design.md)
records the source, shorthand, representation, and privacy decisions.

Keep Author, email, and URL candidates and actions aligned without added icons.
Every visible candidate shows the same dimmed parenthesised source-family summary, such as
`(Git, GitHub, and local account)`, whether focused or not. Focus changes only the
radio indicator and name styling: never swap descriptions, add a category suffix,
or alter row text, spacing or wrapping. Basic and colour-disabled terminals retain
the same source text. Do not guess an entity type from a name.
Derive summaries from accepted typed sources, not
English hint parsing: combine project files as `project metadata`, Git environment
and configuration as `Git`, account and username fallbacks as `local account`, and
keep `GitHub` profile and `GitHub organisation` evidence separate. Deduplicate
display families in first-source order and join with the shared inline-list
grammar, including `and` and the Oxford comma. Append `GitHub remote` after the
corroborated Author group's existing
families, with the normal Enterprise-host suffix; its internal hint identifies
`origin`, never the raw remote URL, repository path, credentials or configuration
path. This context marker supplies no contact and must never appear in email/URL
summaries or stored metadata. Retain full detailed evidence internally and preserve
membership eligibility independently of display deduplication. Omit public-host suffixes and account logins
from summaries but retain `on <host>` for Enterprise sources; keep existing unsafe
login/host checks. Actions and completed/cancelled answers have no renderer-added
suffixes. Preserve native wrapping/redraw and colour controls, without truncation,
extra detail rows or expansion interaction. The
[concise author-presentation design](openspec/changes/archive/2026-11-30-simplify-author-choice-labels/design.md)
supersedes the previous icon and exhaustive-picker-hint rules for all three
selectors. Detailed contact hints retain actual field-level evidence internally.

Start author preparation once, only after selecting guided input and completing
target safety checks, schema readiness, and optional directory-name suggestion
derivation. An absent suggestion must not prevent preparation or the Name prompt.
Do not wait for it before displaying Name or restart it on input retries. Bound
preparation to 15 seconds from its start, separately from at most 1,500 ms of
additional waiting once Author is reached; completion or either deadline ends
waiting. Keep local and GitHub work independent and bounded. Ready or expired
results need no indicator or artificial delay. During actual Author waiting only,
use the native cliclack spinner on standard error with
`Finding author suggestions…`, keeping Escape/Ctrl-C cancellation available
through foreground input handling. Clear it before any next prompt or
cancellation/error report, without a synthetic lookup-success line or timeout
warning. Freeze the collected names, contacts and repository context together
before opening Author, ignore late results, and stop unneeded work with owned
child-process cleanup on timeout, cancellation, failure, or session exit.
Workers must not read terminal input, render output, or modify project/identity
files; cleanup must not introduce an unbounded foreground wait.
Email/URL steps start no lookups, workers, spinners, or additional waits.

Use the shared interaction policy: `--non-interactive`, CI mode, or a non-terminal
standard stream disables guided input. Do not reopen a terminal or read piped
answers to work around that choice. `--non-interactive` controls questions, not
colour. Allow compact styled flag-only statuses only when all standard streams
are terminals, CI is disabled, and `TERM` is not `dumb`. A non-empty `NO_COLOR`
or `CLICOLOR=0` disables decorative status styling; explicit disables win over
forced colour. CI or any redirected standard stream keeps status output plain
even when colour is forced. Explicit help uses these same styling gates, with
bold cyan headings, bold syntax, dim secondary annotations and normal-foreground
guidance, but no status icons or guided frames. It stays fully readable without
styling. Version text remains unstyled and follows shared terminal opening
separation. Both are successful standard-output
responses before operational dispatch. Route root and subcommand parser failures, including
future commands, through the shared parser-error presentation using these same
styling controls. Preserve clap's usage-error exit status and standard-error stream,
useful argument details, choices, suggestions, and usage/help guidance, without
branded openings or guided-session frames.

Follow the [CLI diagnostic reference](docs/cli-diagnostics.md) for all current and
future errors, not only parser failures. Use shared compact composition from typed
facts, or the supported guided variant; do not interpret English error strings or
add per-command body templates. Explain actual known causes and useful correction,
not every constraint on a field. Check that each stated cause and rule applies to
the rejected input, that recovery addresses all independent established causes,
and that unknown causes remain uncertain. An uppercase-only name failure needs
lowercase correction, not digit, punctuation, scope or length advice. Identify the
actual name or directory component for suggestion failures; retain useful paths
for genuine filesystem errors. Keep schema-backed acceptance separate from
explanations, gate policy-specific guidance on approved schema evidence, and use
structured fallback when that evidence changes.
When adding an error, check its concrete problem, affected source and base,
relevant cause/recovery, known write state, escaped display data, representative
family test and human wording review against the reference's
[new-error checklist](docs/cli-diagnostics.md#new-error-checklist).
Single failures are direct; multiple dependency failures use ordered source labels
and a failure count, without redundant numbering. Prefer original reference
spelling with base context when needed, retaining actionable file, field, conflict
and staging/cleanup paths. For a missing current layer, retain the directory/parent
search, recovery and accurate no-change result without the invocation path.
In an established layer context, default diagnostic filesystem paths to that
layer's root-relative spelling, not an absolute path or a nested invocation base.
Share typed base/path-role facts across commands; distinguish displayed filesystem
paths from unchanged stored/supplied references, answer keys and metadata.
Use native path-component/known-identity relationships, never string-prefix
shortening, extra canonicalization or English/ANSI parsing. Keep a meaningful
base for outside paths and absolute paths where native volumes, ambiguity or
real-path recovery require them. Do not force every path relative.
Report primary completion before relevant post-write warnings across commands.
Keep selection warnings before dependent failures, established streams/exits,
best-effort diagnostics and invocation spacing. A returned completion write/flush
failure retains fatal already-created/updated state and suppresses queued routine
post-write warnings; ordering does not guarantee cross-stream receipt.
Review families together in captured and bounded actual-terminal output; shared
layout and passing snapshots alone do not establish clear, useful wording.

For one known failure, keep the failed action and concise reason together in the
logical severity headline; keep supporting paths, fields and opaque details
neutral. Use typed facts and authored clauses, not punctuation removal, case
changes or English parsing of a child message. Independent batch causes retain
ordered source groups. Tips give concrete next actions in plain language, naming
the actual file/field where useful. For unknown removal, say the requested layer
is not a dependency and suggest checking the name or copying its entry from
`dependencies` in the actual selected layer manifest filename. Do not replace
that action with unexplained “exact stored dependency reference” jargon or
unrelated single-failure batch/path rules. Preserve independently useful recovery
and security facts when simplifying current tips.

The implemented `clarify-and-wrap-diagnostics` design extends compact prose
rendering; see its verification record for executed coverage and limitations.
Keep a small explicit authored-prose/literal boundary: existing String/field
values default to opaque preservation, with explicit migration at mixed authored
sites. Literal paths, commands, identifiers and escaped values, including internal
spaces, must not be split or rewritten. Escape raw leaves once, not assembled
bodies or already-escaped values. Do not infer atoms from quotes, English or ANSI,
or blanket-wrap finished bodies. Adopt authored compact prose across the finite
current-family inventory, not only tips, with narrow native/opaque dispositions.

Keep `.body()`/plain Display canonical and unwrapped, without terminal I/O.
Actual rendering takes resolved width, using help's shared 100-cell cap/fallback
and display-cell measurement independent of ANSI. Account for visible severity
prefixes, base/group indentation, field/number/source labels and Tip hanging
continuations under their text. Preserve semantic manual line/paragraph breaks,
not fixed-column authored sentence breaks. Preserve separate logical headline/body
roles through final rendering so every headline continuation stays severity-styled;
do not insert wrapped summary lines into the old first-line-only presentation.
Long literal/opaque atoms may overflow truthfully. Plain, NO_COLOR, basic and
CI/redirected output use the same width-resolution/layout rules, with actual
visible prefix costs and fallback when unavailable. Native usage/examples retain
their own layout without double wrapping; prompts, provenance, controls and
result statuses are not redesigned. Test deterministic 40/80/cap/fallback widths,
wide/combining Unicode, literal spaces/escapes, long atoms, nested labels,
paragraphs and actual delivery without weakening state/stream/safety assertions.

Use green `✓` success, blue `ℹ` info for neutral outcomes, yellow `▲ Warning:`
headlines, and red `✕ Error:` headlines where styled. Info has no automatic `Info:`
prefix and does not imply failure or change an operation's stream or exit status.
Keep ordinary supporting details, escaped values and recovery prose in the normal
foreground. Application-authored context, choice, recovery and source-role labels
use help's shared bold-cyan palette, including their authored delimiters; keep
source identities and occurrence/field numbers normal. Compact result section
labels share that palette with their existing dim counts. Compose explicit
related rows and separate logical blocks; keep context before the final useful
Tip and every source-group continuation indented within its group.
Use static authored labels and typed counts, escaping raw external leaves exactly
once before composition; already-escaped AnswerKey Display must not be escaped
again. Do not infer roles from colons, English strings or ANSI. Keep structured
roles through actual error and warning delivery rather than flattening `.body()`
before styling. Plain Display and plain summary/value uses remain appropriate.
Native controls/help/provenance and opaque payload contents retain their narrow
boundaries; they do not exempt adjacent application labels. Follow the reference's
construction conventions and maintained family matrix, and extend positive
role-aware assertions and the bounded production-boundary guard for future fields.
Trusted usage syntax shares help's neutral hierarchy: bold cyan labels, bold
command syntax and dim placeholders, using native wrapping and one maintained
metadata-derived presentation. Display the root overview with `[ARGS]` in help
and root-level parser errors; retain precise command-specific required inputs.
Keep canonical plain clap usage/context evidence separate from displayed syntax.
Do not infer roles by parsing rendered English/ANSI or style opaque user data.
Diagnostics remain concise, without full-help pages or documentation footers.
Rejected guided input uses a red cross, frame, and correction text,
not a recoloured warning triangle. Cancellation uses red cancellation feedback.
Plain status output retains the meaningful wording without ANSI or status icons.

After init writes successfully, report once: `Layer initialised, layer manifest
created at: layer.<extension>`, using the actual created filename, not its absolute
directory. Guided completion joins the session on standard error with no separate
stdout result. Flag-only completion uses standard output; warnings and errors
always use standard error. Preserve full diagnostic paths where needed for errors.

Adapt schema-derived validation feedback to the input route: guided feedback
names the field and explains correction without referring to flags, including
clear-and-Enter instructions for skipping an optional field. Flag-only errors
retain the relevant flag. Only a known non-blank schema failure gets non-blank
wording; preserve accurate diagnostics for other constraints. Internal schema
setup failures must stop before prompts or writes, not ask users to retry valid
input.

Share validation across input routes. Initially check repository location and all
five supported layer manifest paths before questions; any occupied entry,
including a directory or dangling symlink, refuses init without reading its
contents. Do not write until guided input, including format, is complete.
Cancellation must exit nonzero without creating files.
Give deliberate cancellation one no-files-changed report, without a duplicate
generic error. Do not suppress unexpected interrupted I/O or post-write failures
as though cancellation had already been reported.

The initial check does not reserve the directory. Keep exclusive creation
(`create_new`) for the exact chosen target, but do not repeat all-format refusal
at the final write or add a lock. A different supported filename appearing after
the initial check does not block creation. After a completed write, make a
best-effort discovery: warn on observed duplicates, naming every detected
filename and the priority selection, without rollback or changing success. A
failed observation is also a non-fatal warning. Actual write failures remain
errors and may leave a partial newly created file. A failure to report a completed
write must explain that the layer manifest was already created, not claim that no
files changed.

Use shared read-only discovery and loading for commands that depend on a layer
manifest, and report duplicates at most once per affected directory per invocation
on standard error, before a dependent failure. Handle help, version, and
argument-usage failures before operational dispatch, current-directory resolution,
layer manifest discovery or loading, schema preparation, prompts, or writes.
Test both captured-output execution and real terminal sessions, with bounded
waits and child-process cleanup.

### Repository support badges

Keep badge work separate from ordinary init/add. A support badge displays the
layer author's complete `hydragen` declaration, not a release version, certification,
or proof of tested compatibility. Use the maintained original icon, URL builders,
structural recognition and schema-backed validation; never load runtime assets
from OpenSpec or introduce another declaration grammar.

`repo refresh badge` and `repo check badge` are prompt-free and offline. They
confirm the invocation working-tree root without redirecting a nested invocation.
Check never writes; refresh may update only one unambiguous stored-text badge's
declaration. Neither edits the layer manifest, fetches images or inspects remote
enforcement. Reporting validation does not grant operational compatibility.

Installation requires operational eligibility and its own verified plan. Ordinary,
flag-only and non-opted-in init retain their existing layer-manifest-only write
policy. Once installation is available, eligible guided badge consent may permit
only the scoped README/checker writes in the plan; it is not authority to alter
Git state or repository settings. Init must create its layer manifest exclusively
and report duplicate observations before managed badge writes. Explicit installation
must leave its layer manifest unchanged.

Remote required-check changes require separate explicit enforcement intent.
Omission never means remove, inspect or assert the health of remote enforcement.
Keep any authorised mutation additive and app-bound, preserve existing protections,
and report local, configured, execution-unverified and uncertain states separately.
No badge operation authorises login, broader scopes, Actions enablement, visibility
changes, commits or pushes. Implementation tests must use fixtures unless real
integration access and mutations were separately authorised.

Production installation remains gated on genuine published tooling and a public
tagged recipe identity; see the
[readiness record](openspec/changes/add-layer-support-badges/distribution-readiness.md).
Do not bypass that gate with invented pins, incidental publication or a partial
success claim. Pure preparation/template tests do not establish live rendering,
published-package behaviour, CI execution or required-rule acceptance.

### Local dependency addition

Require explicit source arguments for `hydragen add <source> [<source> ...]`.
After complete verification, collect missing answers for explicitly requested
direct layers through native cliclack prompts when interaction is available.
Questionless or fully answered additions retain compact feedback without a
guided session. Accept global `--non-interactive` before or after the subcommand
without changing required sources or eligible compact styling.

Keep `--answers <VALUE>` a distinct, prompt-free alternative in every environment:
validate the strict-JSON answer map and combined completeness, and fail without
writes for missing required answers or invalid, unknown, or conflicting supplied
answers rather than ask follow-ups. Missing optional answers do not block
unattended execution; provided optional values still require validation.
For a losslessly UTF-8 argument, a leading `{` after JSON whitespace selects inline
JSON; parse the original string unchanged. Everything else is an unchanged native
file path, including non-UTF-8 paths. Do not probe existence to select a route or
fall back to a file after an inline JSON error. Literal brace-prefixed paths use
`./` or an absolute prefix. Arrays may be individual answers, not the top-level
inline map. Keep inline source attribution distinct from file and prompt input.
Do not add per-question flags, positional answers, or piped-answer handling.
Without `--answers`, disabled interaction also fails for missing required answers.
Reuse valid recorded values; do not silently replace them or insert defaults.
Invalid saved values for requested questions, including optional ones, fail
rather than being ignored or replaced.
Gather questions only from requested direct sources, not transitive dependencies.

Required text rejects empty submission in place with field-specific correction
before parsing.
Optional text, including numeric and JSON text controls, uses empty Enter as
omission before parsing; label it optional and explain clear-and-Enter locally.
Explicit JSON `""` remains an intentional optional value where the source schema
allows it, not a skip sentinel. Optional enum/boolean controls use a distinct typed
Skip action, initially selected, without changing required native control paths
or treating boolean false as cancellation. Remove the session-wide empty-string
instruction; use local feedback instead. An optional enum with no admissible
values offers only Skip; definition/setup/reference/resource/evaluation failures
remain fatal, not reasons to skip.

Keep add's question experience consistent with init's `optional_input`,
`metadata_input`, `collect_ready_input`, and author/contact selectors in
`src/interaction.rs`. Reuse small presentation/helper pieces where suitable:
the same cliclack theme/control layout, dim `(optional)` annotation, in-place
required feedback, native Skip row, dimmed italic `Skipped` for accepted omission,
cancellation, and single stderr completion. Optional text correction uses
`or clear the field and press Enter to skip.` after the useful schema correction;
avoid repeating a verbose add-only explanation at every question. Init and add
must proceed from their concise operation introduction to the first prompt without a generic
instruction line. Prefer understandable controls and concise help at the point
of need, such as optional-field placeholders and validation recovery. Apply this
quiet-interaction principle across the CLI without hiding necessary safety warnings.
Keep source/question attribution readable within this shared style. Do not import
init's non-blank metadata rules, name defaults, or discovery into dynamic questions:
whitespace and value constraints remain source-owned and schema defaults remain
annotations, not automatic prefills. Optional enum/boolean initial Skip applies
only to these controls, not init's existing selections. Review actual init/add
frames together, including `NO_COLOR`, without redesigning init.

For dynamic question headers, lead with the question title and show quiet
dependency and question-ID context on a separate row underneath as
`retained-reference (local-name) · question_id`, using the shared dependency label.
Use dim regular-weight text for the entire context line, including dependency,
separator and ID, not filled badges or a different palette per layer. If the
title is absent or identical to the ID, use the ID as the main label and show only
the dependency label beneath it, without a separator or duplicate ID.
Keep the optional annotation in init's style and avoid em dashes in these labels.
Use typed context and supported cliclack header/theme hooks, not parsing labels
or replacing native input/cursor handling. Escape metadata before styling and
preserve answer payloads. Review active/error/completed and narrow/plain frames.
Carry retained declaration facts explicitly through question attribution; do not
reconstruct a reference from an answer key, incoming alias or formatted label.
Unknown supplied answer keys remain key-attributed diagnostics without a guessed
dependency. Keep field-specific layer names, keys, and raw source evidence intact.

Do not persist a skip marker, substitute value, or empty answer group solely for
a skip. Skipped optionals may be offered again when the source is explicitly
re-added; no remembered-skip, reset command, or per-question flags are introduced.
Hold accepted values and optional omission decisions in memory until collection
is complete, and save new answers and dependency references together; deliberate
cancellation reports once and saves neither. A skip is not an answer insertion:
an existing dependency with no new values is a semantic repeat, but successful
collection can still lead to a formatting-only update of a noncanonical
destination. Only an already-canonical result is a true no-op.

Add declares relationships, records answers and canonicalizes its destination:
no fetch, copy, rendering,
contribution capture, network access, Git mutation, or lockfile.

Use add-specific ancestor search around shared single-directory discovery: inspect
the invocation directory and parents through the filesystem root, crossing Git
boundaries, and stop at the nearest directory with an occupied supported layer
manifest filename. Keep the established priority and fail on an invalid selection
without lower-priority or ancestor fallback. This does not change init's guard or
exclusive-creation lifecycle. Refuse a symlinked or non-regular selected current
layer manifest; dependency layer manifests remain read-only and may be symlinks
to regular files.

Resolve explicit native relative and absolute arguments and stored local references
from the selected current layer manifest's directory, not the invocation directory.
Never infer a local path from a bare name or rewrite stored path text. Keep internal
resolved directory identity separate from the reference spelling. Diagnose
recognisable unsupported host path forms rather than translating them or trying a
registry. Do not expand literal home or environment-variable syntax.

Reuse structured read-only verification for the current layer, all existing direct
local dependencies, and each supplied target. A target must have its own valid
layer manifest: do not search its ancestors. Only genuinely new local
relationships additionally traverse local dependency chains to check whether the
proposed edge would close a cycle; re-adds and answer-only/formatting-only updates
retain direct checks without a chain audit.
Existing published declarations receive offline syntax/name checks only, not an
existence claim. Reserve the current layer's name and require unique names across
local and published declarations. Reject existing duplicates, conflicting sources,
and self-name matches without replacement or aliasing. Harmless requests for the
same named resolved directory retain the existing reference; repeated new sources
retain only their first occurrence. Verify the whole batch before editing, collect
independent failures in source order, and append new references in argument order
without reordering existing entries. These reusable checks do not limit the broader
validate proposal's eventual scope or settle its traversal policy.

Prepare the complete expected configuration and serialize it canonically in the
selected destination format, including on semantic repeats. Reparse the candidate with
the established decoder, validate it with the maintained schema, and prove that
only the intended dependency append and missing-answer insertions changed decoded
data. Use serializer-owned escaping/value grammar; preserve format
representability limits and refuse lossy or unrepresentable output before
staging. Compare complete candidate bytes with the original. Only an identical
canonical candidate bypasses staging; a semantic repeat may need a formatting-only
update. Recording missing answers is also a real update for an existing
dependency. Help/version, usage failures, failed validation and cancellation do
not format or write files. Read-only loading has no formatting side effects;
only the selected destination is rewritten, not source layers or answer files.

For actual add/remove updates, write a hidden sibling staging file, preserve original file
permissions, synchronise and close it, then atomically replace the selected file.
Do not truncate in place, use a non-atomic copy fallback, or repair permissions
after replacement. Attempt cleanup on handled failures and report cleanup failures
with the staging path. Keep replacement success explicit: a subsequent reporting
failure must say the layer manifest was already updated, not claim cancellation or
no files changed. Do not add locks, stale-content checks, or automatic merges;
document possible abrupt-termination leftovers and concurrent lost updates without
promising unconditional power-loss durability or preservation of all metadata.

For unguided execution, report one compact stdout result naming the destination
layer, not its layer manifest path by default. One effective requested dependency
uses `Added <dependency> to <destination>.` or `No changes needed: <dependency> is
already a dependency of <destination>.`, ending with one newline and no list or
count. Choose from verified outcomes after deduplication, not argument count or
unrequested declarations. Unchanged canonical all-repeat results use shared blue
informational styling, including grouped no-ops; actual additions and mixed
results retain green-check success styling.
Dependency labels use the unchanged retained reference and local declared name
in parentheses, matching removal. Published references retain their full version
without parentheses. Apply this to single and grouped outcomes, saved-answer
results, guided intent and known-question identity. Escape each raw leaf once in
the shared composer; use verified declarations and no extra display lookups.
Single-result dependency labels and destination names use consistent bold
emphasis in the status colour; plain output has no decoration or extra `Info:`
label. Multiple or mixed results retain the destination headline and separate
counted `Added` and `Already present` dependency lists, omitting empty groups and
unrequested dependencies. `Already present` means
present before invocation; repeated new sources belong only under `Added`.
Only byte-identical canonical all-repeat success reports no changes needed.
Formatting-only updates use green success and explicitly report that the layer
manifest was formatted, without claiming a new dependency or answer. Keep this
typed actual outcome separate from semantic dependency/answer counts.
When references are added, keep the dependency result without an additional
answer-saving summary, even if answers are saved for an already-present
dependency. Answer-only updates use
`Saved answers for <dependency labels> to <destination>.`
with only layers receiving new answers, once each in request order, joined with
the shared inline-list grammar; omit reference outcome lists. Use green success
and bold names where eligible. Never append a counted `Answers saved` block or
list answer payloads.
Apply this wording to guided and unguided execution alike. Guided completion uses
the cliclack session on stderr without a duplicate stdout result. Keep per-group
first-appearance order, shared plain/styled status rules, and stderr warnings/errors.
Present failures through the diagnostic reference's direct-single or ordered-source-group
structure, preserving actionable path context and deduplicated warnings before
dependent failures.

Published references require exact SemVer, including optional prerelease/build
identifiers, not ranges, tags, or implicit versions. Adding published dependencies,
publishing, registry design/access, and registry-backed guided search/version
selection remain deferred. Future published add must reject a different version
of an already-declared layer, never overwrite it. Design the separate explicit
upgrade/version-change workflow later; no command name or placeholder implementation
is selected. Retrieval, rendering, and broader validation also remain separate work.

### Direct dependency removal

Require `hydragen remove <layer> [<layer> ...]`. Remove is always prompt-free:
no confirmation, guided frame, introduction or spinner. Accept global
`--non-interactive` on either side without changing eligible compact styling.
Do not add `--all`, `--force`, answer-retention flags or an `rm` alias.

Reuse add's enclosing-layer discovery and current-file safety policy, not its
blanket direct-source verification or strict full-load gate. Obtain a guarded
decoded observation of the actual selected layer manifest. Require an object
root and, when present, an array of dependencies. Parse, duplicate-key, scalar,
UTF-8, decode/edit-resource, schema machinery and filesystem failures remain
blocking. Missing/empty dependencies make explicit requests unknown. Preserve
unrelated invalid metadata, questions and answer shapes unchanged,
not fabricated valid metadata or a blanket refusal.
The required `hydragen` declaration is an operational prerequisite, not unrelated
metadata: check current-layer eligibility immediately after decoding, before
interpreting dependencies or answer associations. Exact selection does not bypass
this gate. Keep raw observation content-only and use the shared compatibility
check rather than introducing another acceptance policy.

Compare each unchanged argument with exact stored string entries first. Select
all occurrences of an identical raw string, including an invalid reference
string, as one effective group. Do not trim, lowercase, expand home/environment
syntax, normalise paths or match filesystem aliases. Mixed-array survivors remain
unchanged, not filtered out of later proofs. All-exact selection and cleanup must
not depend on reading dependency directories or source layer manifests;
unavailable sources or colliding declared names cannot block this route.
After successful plan preparation, optional completion metadata may inspect only
selected valid local sources through the existing guarded name projection.
Reuse names already established for selection, keep display metadata separate
from selection/ownership, and discard display-only observations and failures
without warnings. Never inspect unselected sources solely for display.

Only arguments without exact matches need declared-name lookup. Classify
published names offline, and establish every direct local identity through shared
guarded read-only decoding and a schema-valid name projection from an object root,
resolving stored paths from the selected layer manifest's directory. Required
source-name projection also needs that source's compatibility eligibility;
optional display enrichment may silently omit an ineligible source's name.
Unrelated source structural/association findings do not invalidate that identity or
automatically trigger warnings. Do not add warning-only source reads. Even a
published-name request is uncertain while any declaration is unclassified or
local identity is unknown. Identical references form one group; distinct
references with the same name remain ambiguous, even for one resolved directory.
Fail on an unavailable identity or ambiguous name with
actual source context and exact-stored-reference recovery. Do not infer local
names from basenames or answer keys, traverse chains, or compile source question
schemas for identity lookup or deleted-answer validation.
Not inspecting dynamic source questions is intentional name-only scope, not a
known issue or curtailed intended check. Do not warn solely for that scope marker
or use a broad report-completeness flag as the warning predicate. A valid named
source with questions needs no scope-only warning; still do not certify it fully.

Freeze a typed plan before preparing bytes. Reject the whole batch for any
unknown/ambiguous request or other prerequisite failure, with independent failures
in request order. Retain original occurrence indices, reference groups and
declaration-to-key multiplicity, not a last-wins map. Deduplicate groups in
first-request order. Delete a complete answers-object member only when at least
one proven owner is selected, all known owners are selected and no unresolved
surviving declaration could own it. This includes malformed/empty member values
and obsolete question IDs; absence needs no cleanup. Never derive an answer key
from an invalid string by text equality.

Retain shared members with surviving owners. Unclassified survivors require
preserving all answers; non-object answers remain opaque. Preserve unmatched/
legacy members without migration, merging, guessed ownership or orphan sweeping.
Unknown selected entries do not block independently proven cleanup. Preserve
survivor order and every unrelated decoded value. Omit `dependencies` only when
deletion empties its array; omit `answers` only when whole-member deletions empty
its object. Preserve a pre-existing empty object if no member was deleted.
Re-add cannot restore deleted answers; no backup fields or reset workflow are added.

Reuse shared native canonical serialization, guarded decoding and the add/remove
replacement lifecycle above. Construct the complete expected value from the
immutable original and frozen deletion/retention plan. Recheck original and
candidate compatibility eligibility as well as operation
prerequisites and authoritative classification/ownership facts, then prove exact
decoded equality to that expected value, allowing only planned deletions and
specified empty-container cleanup. Whole validity, finding counts or shifted location strings are not a
preservation proof. Refuse lossy/unrepresentable candidates before staging.
Keep strict generic loading/encoding and add/init gates unchanged. A failed
request, including a later already-removed request, must not format or write the
destination. Removal changes
only the exact selected layer manifest path, not source/content/project/workspace/
contribution files. No fetch, registry, rendering, contribution capture, transitive
pruning, Git mutation or lockfile. Do not certify remaining source relationships
or promise contributions will still work.

Report one effective selection as `Removed <dependency> from <destination>.`.
For several, use `Removed layers from <destination>.` and one `Removed (N):`
list in first-request order. Use unchanged stored references as the primary
identity in both single and batch results. Append a local source's available
declared name in parentheses, reusing required lookup evidence or the optional
display-only lookup described above. Published references retain their full
stored spelling, including version, without parentheses; invalid exact strings
remain unchanged without a guessed name.
Use the destination's schema-valid name or the actual selected layer manifest
path when no valid name exists, using shared layer-context display. After successful
replacement, attempt normal stdout completion write/flush first, then best-effort
stderr warnings only for demonstrated selected-cleanup limitations. Warn when an
existing object member at a selected schema-derived key has a proven selected
owner, no known surviving owner, and unresolved surviving ownership prevents its
otherwise permitted deletion. Describe uncertainty, not exclusive selected ownership.
Unmatched legacy groups, shared groups still owned by survivors, opaque answers
alone, unrelated source/destination metadata/questions and unrequested audit limits
do not automatically warn. Opacity cannot establish a selected group or its owner.
The legacy name-selection example reports only `Removed layer-a from layer-b.`
without an orphan/retained-data warning.
Remove broad advisory own-question/content audits used only to populate warnings,
not required schema setup, guarded decoding, name projection, classification,
association facts, representability or exact preservation checks. Keep shared
validators authoritative and strict callers unchanged. Necessary checks finish or
block. Bound relevant notices to 32 invocation-wide, with a relevant-consequence
overflow summary, not a whole-configuration incompleteness claim.
Each delivered warning independently identifies completed removal and the useful
limitation/location without saved payloads, repeated success paragraphs or a
nonexistent checking command. Do not report stale self-source observations or
emit queued post-write warnings on failed preparation, replacement or completion.
Failures lead with requested removal and the concrete obstacle, preserving
no-change versus staging-leftover versus already-updated state and useful recovery.
Complete once on stdout with shared green-success styling when eligible; warnings
and errors use stderr. Extend trusted root/init/add/remove parser context and help
targets through the diagnostic reference, not English error parsing. Returned
completion write/flush failures after replacement remain fatal and say the layer
manifest was already updated, without rollback or a no-change claim.
