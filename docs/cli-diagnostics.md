# CLI diagnostics

This reference governs Hydragen's shared status conventions and all current and
future CLI errors: clarify what happened, what to do next when needed, and whether
work completed. Explain the actual known cause with relevant rules and context,
not every possible constraint on the input; preserve uncertainty rather than
inventing a cause. This applies to plain and styled output and guided feedback.
Parser failures reject syntax
before an operation runs; operational failures concern accepted commands, such as
loading or writing a layer manifest. Both use shared compact composition. Guided
field rejection and cancellation retain cliclack interaction, not compact layout.

Use the [CLI writing guide](cli-writing.md) for direct, natural wording. This
diagnostic reference remains authoritative for composition, facts, recovery,
escaping, and write-state reporting; voice edits must not weaken those contracts.

## Operation-focused reporting

The repository implementation uses shared layer-context paths, operation-relevant
warnings and primary completion before relevant post-write warnings. The
[`focus-operation-diagnostics` design](../openspec/changes/focus-operation-diagnostics/design.md)
records the rationale and the earlier policy it supersedes. These reporting rules
do not change schema validity, strict add/init acceptance, streams or failure-state
guarantees, and success is not a whole-configuration validity certificate.

## Compact status meanings

- **Success — green `✓`:** An affirmative completion, such as adding a dependency.
- **Info — blue `ℹ`:** A neutral observation, such as finding that all requested
  dependencies were already present. It has no automatic `Info:` prefix.
- **Warning — yellow `▲ Warning:`:** A concern that needs attention, without
  necessarily making the operation fail.
- **Error — red `✕ Error:`:** An operation or its feedback failed; retain truthful
  information about any work already completed.

Choose the style for the meaning, not simply whether the command reads or writes
files. Reuse shared info styling for future neutral outcomes rather than inventing
command-local colours or symbols. For add, unchanged canonical single/grouped
all-repeat results are informational; actual additions and formatting-only
updates use success styling. A semantic repeat is not a no-op if canonical
formatting changed the layer manifest. Successful removal uses success styling:
every successful invocation removes at least one selected declaration group.
Answer members are deleted only with proven all-selected ownership; uncertain
data remains unchanged. Warn only for a demonstrated selected-cleanup limitation,
not retention alone. Only the compact headline uses the status colour,
including single-result name emphasis. Compact result section labels (`Added`,
`Already present`, and `Removed`) use help's neutral bold-cyan style, with their
existing dim counts. Items remain normal foreground. Answer-only updates use one
compact success headline naming affected dependency labels and the destination;
they do not append counted answer-saving sections.

Style does not change a message's established channel or an operation's status.
No-op add still uses stdout and exits zero. Plain output keeps the wording and
layout without colour, icons or an added `Info:` label. Existing colour controls
apply to every style.

When identifying a dependency, use its unchanged retained reference followed by
the available local declared name in parentheses, such as
`../shared-ui (design-system)`. Add/remove results, already-present and
saved-answer groups, guided add intent and known-question context share this
label. Compose it from verified declaration facts and escape each raw leaf once;
never reconstruct it from an answer key, alias argument or resolved directory.
Published references keep their full version without parentheses.
This does not replace destination names, raw source-occurrence attribution,
name-validation evidence, answer-key fields or filesystem locations. Unknown
supplied keys remain key-attributed errors without an inferred dependency.

## Shared body structure

The implemented
[`clarify-and-wrap-diagnostics` design](../openspec/changes/clarify-and-wrap-diagnostics/design.md)
refines single-failure headlines, recovery wording and compact prose wrapping.
The rules below describe that implementation contract; its
[verification record](../openspec/changes/clarify-and-wrap-diagnostics/verification.md)
records runtime adoption and executed coverage. Existing native controls,
statuses, operation policy and delivery guarantees remain unchanged.

### Lists and layout

Use a short inline inventory when it is part of a sentence or compact detail.
Use vertical lists for independently scannable entries, counted groups, or
per-item explanations; keep source-grouped failures as separate blocks.
Do not flatten those groups or rely on terminal wrapping to give a long
inventory useful structure.

Application-owned inline lists use `a and b` and `a, b, and c`.
Alternatives, such as possible values and spelling suggestions, use `a or b`
and `a, b, or c`. Reuse `inline_list::Conjunction` for dynamic inventories,
preserving quoting, escaping, order, and item emphasis. Keep syntax delimiters,
priority chains, stored data, and opaque third-party text unchanged.
See [CLI development guidance](../AGENTS.md#list-presentation) for the standing
rule across commands and output types.

### Opening separation and syntax

In an invocation with all three standard streams connected to terminals and CI
disabled, start the first actual output with one blank line. This is shared
across help, version, results, warnings, errors and guided flows, independent of
colour or basic-terminal settings. Any redirected stream or enabled CI keeps
output unchanged without the new opening line.

Emit the opening gap on the first output's existing channel, once for the whole
invocation. A warning followed by a result, another error or a guided session
must not start another gap. Stdout-only outcomes must leave stderr empty.
Preserve completion flushing and truthful write-state reporting if prefix or
message delivery fails; a failed first attempt must not trigger another prefix.

Use the same trusted syntax presentation as help. Root-level parser errors show
`Usage: hydragen [OPTIONS] <COMMAND> [ARGS]`; command-specific errors retain their
precise inputs. In styled output, Usage and Example labels are bold cyan, commands
and authored example commands bold, and usage placeholders dim. Examples use the
same help palette and colour gates; plain output keeps the same text. Only the
error headline is severity-red. Ordinary details,
paths, values and recovery prose stay in the normal foreground.

All application-authored diagnostic labels share this neutral palette, not just
syntax labels: context fields, choices (`Possible values:`, `Commands:`), source
roles and recovery (`Tip:`) use bold cyan, including their authored delimiter.
Their values and ordinary prose remain normal foreground. A source heading styles
only its authored role, such as `Source`; its quoted reference and occurrence
number are normal. Numbered fields keep their number normal and style the authored
delimiter after it separately. The `Removed` result's trailing colon likewise
uses the label style after its dim count. Do not colour an entire interpolated heading.

Related facts occupy adjacent rows in one block, such as `Field:` with
`Constraint:`, or `Resource:` with `Limit:` and `Observed:`. Distinct context
and recovery blocks have one empty line between them. The orphan-answer example
uses separate `Answer group:` and `Available answer keys:` context blocks, retains
the answer location and keys, and omits the generic key-migration tip. Other
cause-specific tips remain useful and must not be suppressed wholesale.

Supply roles and escaped values separately; never infer a label from a colon,
English prefix or ANSI sequence in finished text. A path or external cause
spelling `Tip:` is still data. Plain output preserves the same values, order and
spacing without ANSI.

Derive displayed syntax from native command metadata, separately from the plain
canonical usage used to recognize command context. Never reconstruct syntax by
interpreting finished English or arbitrary ANSI. Preserve safe unknown/opaque
fallback and keep errors concise, without a full help page or documentation
footer. Wrap natively with the supporting indentation accounted for.

### Relevant blocks

For compact errors, compose useful blocks in this order, omitting those the
failure does not need. Neutral one-shot messages may need only a headline:

1. **Problem:** One sentence-case, punctuated logical `Error:` headline explaining
   the concrete problem. When the failed action and concise reason are known,
   keep them together, not a generic failed-action line followed by its reason in
   the body. Include the affected source when useful, without a generic count or
   numbered wrapper. Every wrapped headline line keeps the headline's severity
   role; paths, fields and opaque supporting details remain neutral.
2. **Useful context, then correction:** Argument details, cause, field/file location,
   resolution base, choices or suggestion. Keep related rows together and distinct
   facts in separate blocks. Correction follows context in its own final `Tip:`
   block for that problem. Do not bracket choice lists.
3. **Ordered source groups, for multiple dependency failures:** Use the headline
   `Dependency checks failed (N errors).` and source-labelled groups in established
   failure order. Count failures, not new additions. Distinguish supplied sources,
   existing declarations and the current layer. Omit redundant numbering; include
   occurrence positions only to distinguish otherwise identical labels.
4. **Syntax guidance, for parser failures:** Relevant `Usage:` followed immediately
   by at most one useful `Example:` in the same block, then a separate final
   `For more information, try 'hydragen ... --help'.` hint. An example demonstrates
   a valid next command, not an executed correction. Omit irrelevant syntax
   guidance from operational failures.
5. **Known operation state:** Report what was or was not written when relevant,
   once for the whole report. See [mutation and reporting state](#mutation-and-reporting-state).

Indent supporting rows two spaces and source-group content two more.
Unlabelled prose continuations retain that base; labelled-value and Tip
continuations hang under their text after the label, not column zero.
A group can contain several context/recovery blocks; a blank line does not end its
ownership. Use one
literally empty line between blocks, without spaces or tabs, and consecutive
lines within them. Preserve indentation on nonempty lines; do not trim user data
or normalise whitespace-only separators in test assertions. Keep labels
capitalized as shown and summaries punctuated. Preserve quoted spelling and case;
sentence case does not permit changing user data. Omit unhelpful context, repeated
paths and filler without empty labels or extra gaps. Root missing-command errors
use command choices, not a full-help body.

## Examples

These excerpts show the approved body structure without embedding colour codes
(ANSI sequences) or the invocation-opening gap. In eligible terminals, only the
`✕ Error:` headline is red; authored labels and trusted syntax use the neutral
help palette, while ordinary supporting prose and values stay normal. Colour-disabled
terminal output retains the opening gap but omits icons and ANSI. Captured output
has no added opening gap. Wording, indentation and block order remain equivalent.

### Missing add source

```text
✕ Error: Add requires at least one source.

  Usage: hydragen add [OPTIONS] <SOURCE>...
  Example: hydragen add ../shared-config

  For more information, try 'hydragen add --help'.
```

### Invalid init format

```text
✕ Error: Invalid value 'yam' for '--format <FORMAT>'.

  Possible values: yaml, yml, toml, json, or jsonc

  Tip: Did you mean 'yaml'?

  Usage: hydragen init [OPTIONS]
  Example: hydragen init --format yaml

  For more information, try 'hydragen init --help'.
```

### Missing remove selection

```text
✕ Error: Remove requires at least one layer.

  Usage: hydragen remove [OPTIONS] <LAYER>...
  Example: hydragen remove shared-config

  For more information, try 'hydragen remove --help'.
```

### Missing dependency layer manifest

Here `../layer-b` is an existing directory with no supported layer manifest:

```text
✕ Error: No layer manifest found in '../layer-b'.

  Tip: Choose an existing layer directory, or run 'hydragen init' in '../layer-b' to initialise it as a layer.

  No files were changed.
```

### Unknown removal

Here selection established that `layer-z` is not a dependency, and the selected
file is `layer.yaml`:

```text
✕ Error: Could not remove 'layer-z': it is not a dependency of this layer.

  Tip: Check the name, or copy an entry from dependencies in 'layer.yaml'.

  No files were changed.
```

Use the actual selected filename for other formats. This example is a logical
body, not a fixed-width layout: the renderer wraps prose and hangs Tip
continuations beneath `Check`, preserving literal entries. An unavailable source
identity is uncertain, not evidence for this unknown-selection cause.

### A local layer cannot add itself

For `hydragen add .` from the current layer directory, use:

```text
✕ Error: A layer cannot be added to itself.

  No files were changed.
```

Use this cause only when the resolved local directory is the current layer,
not merely when names match. Omit conflicting-source rows, duplicate identity
paths, and the generic uniqueness rule. A non-`.` alias retains its source label;
an existing self-dependency retains its declaration label and the correction
`Remove this self-dependency from the current layer manifest.` Nested invocations
keep relevant declaring-directory context.
Attempted self-adds have no tip: the problem already explains why the action is
not possible. The existing-declaration tip remains useful because it identifies
stored configuration the developer needs to correct.

### A new relationship would create a circular dependency

If `layer-y` already depends on `layer-z`, and `layer-z` depends on `layer-x`,
adding `layer-y` to `layer-x` should explain the proposed relationship and one
proven chain:

```text
✕ Error: Adding layer-y to layer-x would create a circular dependency.

  Cycle: layer-x -> layer-y -> layer-z -> layer-x
  Source '../layer-y'
  Tip: Choose a source that does not already depend on the destination layer.

  No files were changed.
```

Use existing shared composition and ordered source groups for multiple failures,
with one overall no-change state. Preserve edge/file context where needed to
locate the relationship or distinguish repeated names. A pre-existing downstream
cycle that does not return to the destination is not this error.

If a missing, invalid, unreadable, or CLI-incompatible transitive local source
prevents completing the check, say the dependency check could not complete and
identify the proposed relationship, the affected edge/file, and actual cause.
Do not label missing evidence as a circular dependency. Finite traversal work
limits have the same incomplete-check meaning, not a claim that a deeper chain
is invalid. A proven return path found on another branch takes precedence over
incomplete evidence for the same proposed relationship.

The local graph-work limits are 4,096 distinct directory admissions and 32,768
processed stored-reference occurrences per invocation. Roots and previously
loaded direct directories count on their first graph admission. Published and
repeated references, including work replayed for another requested source, count
as processed references. Exactly reaching a limit is allowed; attempting more
charged work makes the check incomplete. These counters do not promise a
wall-clock timeout or impose a maximum valid dependency-chain depth.

Transitive paths resolve from each declaring layer manifest directory; do not
reuse the outer source argument to fabricate a transitive file location.
Published references remain intentional offline boundaries, not evidence of
local identity or a reason to fetch from a registry.

## Operational prerequisites and paths

For add/remove's missing current layer, use `No layer manifest found in this directory
or its parents.`, then the tip `Run this command from an existing layer directory,
or run 'hydragen init' in the directory you want to use as a layer.` and the
no-files-changed result in separate blocks. Keep `'hydragen init'` an indivisible
command atom and let the renderer wrap the prose; do not embed a fixed-width
sentence break. Omit a generic counted/numbered
wrapper, absolute invocation path and separate search paragraph: the headline
already explains the search without identifying a file to fix.

Prefer original supplied or stored references when they identify sources clearly;
keep paths to invalid, unreadable or conflicting files. Relative dependency paths
resolve from the declaring layer manifest's directory, not the invocation
directory. Diagnostic filesystem paths in an established layer context default to
paths relative to that layer's root: `layer.yaml` for its selected layer manifest,
not its absolute path. Init uses its established target directory. A command run
in `layer-b/src` does not make `src` the base for `layer.yaml` or `../layer-a`.
State the layer-root/base context once when needed to interpret those locations;
do not repeat the absolute root beside each row.

Use a meaningful relative spelling for an outside path only when native path
components and existing base/identity facts support it. Keep absolute paths where
different volumes/roots, alias uncertainty or real-path recovery require them.
Before a root is established, retain honest supplied/known context. Do not add
filesystem/canonicalization/network work for display, cancel symlink-sensitive
components blindly, strip string prefixes, or rewrite opaque causes.
Share typed base/path-role facts across commands instead of remove-only formatting.
Stored/supplied references and answer keys retain their exact spelling even when
absolute; metadata URLs, schema data and answer payloads are not filesystem paths.

Reference spelling is not identity: different paths can resolve to one directory.
For two existing declarations with known equal identities, retain both labels and
necessary occurrence positions, then state `Both declarations refer to the same
layer directory.` rather than printing the same absolute path twice. Genuine
different-directory conflicts retain both relevant identity paths; unknown
identity is not equality. Keep precise file/field and line/column locations,
current-file symlink refusal paths, and destination/staging/cleanup paths where
needed. Do not blindly use basenames or edit opaque causes to shorten paths.
For a name or directory-suggestion failure, identify the actual rejected name or
final directory component, not the absolute path as though it were the name.
This distinction does not remove useful paths from genuine filesystem failures.

For remove, distinguish exact stored-reference selection from name lookup.
Exact references take priority; selection and answer cleanup must not depend on
source access. After successful plan preparation, optional guarded lookup of
selected local sources may supply supplementary names for completion. Discard
display-only failures and discoveries without warnings; never inspect unselected
sources just for display. For name lookup, every direct local identity
must be established; an unreadable identity leaves uncertainty even when a
published declaration has the requested name. Retain the actual source failure
and reference, then tell the developer to copy an entry from `dependencies` in
the actual selected layer manifest and retry with that spelling. Do not claim
that an unavailable source cannot match.
Identical raw references form one effective group and exact matching selects all
their occurrences, including invalid strings. Different references with the same
name need attributed matches and exact-reference recovery, not an arbitrary
winner or path-alias expansion. Unclassified entries also prevent proving name
uniqueness; do not silently omit them. A valid source name remains usable despite
unrelated metadata or question findings; do not demand full source repair.

Removal failures lead with the requested removal and concrete obstacle rather
than treating every schema finding as a refusal. Keep actual file/field locations,
safe interpretation and preservation causes, and useful recovery. Completion uses
the destination's schema-valid name or actual selected layer manifest path, never
an invented or invalid name. Identify each removed dependency by its unchanged
stored reference, appending an available local declared name in parentheses.
Published references retain their full version without parentheses. See the
[reference-first decision](../openspec/changes/show-removal-references/design.md)
for the explicit exception to the earlier display-only source-read prohibition.

## Recovery and interaction variants

Recovery must address the known cause. A missing layer manifest in an existing
directory can warrant init advice; a missing directory, invalid existing content,
permission failure or internal schema setup failure cannot. Occupied init paths
need the filename and the explanation that init creates rather than overwrites a
layer manifest, not assumptions about valid contents or generic recovery prose.
Correct invalid selected contents, not a fallback file. Internal setup failures
must not blame valid input or ask users to retry it. Retain relevant flags, decoder
locations and schema-derived constraints. For known invalid stored dependency
references, explain the stored choices, including exact-version published
declarations. Do not confuse that with add's separate refusal to add published
dependencies.

For one unknown remove selection, identify the unchanged argument and explain in
the headline that it is not a dependency of this layer. The tip gives a concrete
action: check the name or copy its entry from `dependencies` in the actual selected
layer manifest filename. Do not substitute unexplained “exact stored dependency
reference” terminology or recite unrelated batch/path rules in that single tip.
The matching contract itself is unchanged: a different spelling that reaches the
same directory is not an exact match; a different published version is not the
stored declaration. Do not recommend add's path resolution,
a registry lookup, force removal or a tolerant unknown-selection mode. If a name
lookup is blocked by an unavailable local identity, offer the exact-reference
route rather than requiring source repair or initialisation just to remove it.
Only content issues that prevent safe interpretation, selection, preservation or
execution block remove. Unrelated metadata/questions and invalid answer
associations can remain unchanged without unrelated warnings. Do not recommend
automatic migration or orphan sweeping: legacy, opaque, shared and uncertain answer data are retained
unless whole-member deletion is proven safe.

Unknown/ambiguous selections fail the whole batch without changes, including
requests that matched exactly. Distinguish requests from existing declarations
when reporting multiple failures, preserving request order. A later invocation
for an already-removed dependency is unknown, not a successful no-op.

Apply this clarity review to all current caller-authored tips, not only removal.
Give a concrete next action in plain language, including a useful known
file/field. Do not fabricate a cause or erase independently necessary recovery:
optional omission, saved-answer nonreplacement, answer keys, inline/file
no-fallback, setup/resource failures, collisions, native paths/permissions,
decoder locations, staging inspection/cleanup and already-completed state remain
important where applicable. Brevity removes noise, not facts; no fixed word count
substitutes for first-time-reader review.

After schema rejection, explain only established applicable causes. For example,
an uppercase-only Name failure needs `Name contains uppercase letters. Use lowercase
letters.`, not advice about digits, punctuation, scopes or length. Retain independent
known failures when more than one correction is needed. Derive explanations from
structured failures and rejected values under approved schema evidence, never
English error matching or a second acceptance grammar. If policy evidence changes
or the cause is unknown, retain useful structured failure details instead of stale
specific guidance. Schema setup failures remain distinct from invalid input.

Describe a selected non-regular entry neutrally: it may be a directory, not a
symlink. Keep current-layer symlink refusal distinct from readable dependency
symlinks. For non-string metadata, say the field must be a string without claiming
that null was supplied. Offer omission only for optional fields; do not imply that
TOML supports null.

Guided rejection keeps supported cliclack handling: name the field, explain the
schema-appropriate correction without flag terminology, and retain clear-and-Enter
instructions for skipping optional fields. Keep retry and no-early-write rules.
Deliberate cancellation produces one red cancellation report, a nonzero exit and
accurate no-change information; unexpected interrupted I/O remains an error.
Review adjacent warnings for consistent terms, labels and safe display. Retain
stderr and deduplication for discovery warnings before dependent failures; do not
add parser help, branding or a new success style.

### Relevant operation warnings

All commands warn about actual limitations or consequences of the requested work,
not unrelated pre-existing configuration defects or an unrequested audit's limits.
No warning is required merely because some data was preserved:

- An unmatched legacy answer group has no proven selected owner: preserve silently.
  The name-selected legacy example reports only `Removed layer-a from layer-b.`
- A shared group with a known surviving owner remains associated with that declaration:
  preserve silently, not as incomplete cleanup or a warning about a resolved collision.
- An unknown surviving declaration warrants a cleanup warning only when an existing
  object member at a schema-derived selected key has a proven selected owner, no
  known surviving owner, and that uncertainty prevents otherwise permitted deletion.
  Identify the member and uncertainty; do not claim exclusive selected ownership.
- Opaque answers alone cannot establish a selected group or ownership: preserve
  silently, without claiming that selected answers remain.
- Unrelated metadata, source/destination questions, association defects and
  unrequested inspection limits are not operation warnings. Removal does not run
  broad content/own-question audits just to populate them.

Keep required schema setup, guarded decoding, classification, name projection,
ownership, representability and exact preservation proof; required checks finish
or block. Shared validity rules and strict callers do not change. Duplicate
discovery and post-create duplicate-check limitations remain relevant because
they affect actual selection or the creation consequence.

After successful mutation, attempt primary completion write/flush first, then
relevant post-write warnings on stderr. Keep pre-use selection warnings before
dependent failures. Program order is not guaranteed receipt order across streams.
Each post-write warning remains independently truthful about completion and the
specific limitation, without repeating the success paragraph or path on every row.
Use safe typed reasons/locations, never saved payloads, nested validator messages
or schema/enum fragments. Bound relevant notices to 32 invocation-wide and describe
omitted relevant consequences, not “remaining configuration not fully checked.”
Do not advertise an unimplemented checking command or certify remaining validity.
Failed preparation, replacement or fallible completion reporting suppresses queued
routine post-write warnings; completion failure still reports already-updated state.

## Mutation and reporting state

Use typed facts and control flow, never English message matching, to distinguish:

- **Before creation or editing:** Verification/edit refusal can report no changes.
  An init pre-creation failure means this invocation did not create the target,
  not that the target is absent; an occupied file may already exist.
- **Failed new-file write:** Exclusive creation succeeded, so an empty or partial
  newly created file may remain. Identify it; do not claim no files changed.
- **Failed replacement:** The destination was not replaced, but staging may remain.
  Retain the primary failure, any secondary cleanup failure and exact staging path.
  Advise inspection before removal, not blind deletion or a blanket no-change claim.
- **Completed creation or replacement:** Report created or updated state accurately;
  subsequent warnings do not undo completion.
- **Failed completion reporting:** When the established fallible completion path
  returns a write or flush error, retain the nonzero exit and attempt a diagnostic
  saying the layer manifest was already created or updated, with the actual cause.
  If the operation was a no-op, say it remained unchanged instead. Do not claim
  cancellation or apply a universal no-files-changed footer.

This includes remove's stdout completion: a returned write/flush error after
atomic replacement means the layer manifest was already updated: selected
declaration occurrences and proven answer-member deletions were installed, while
planned retained answers remain. Report actual cleanup/retention facts without
rollback, retry-as-though-unchanged advice or a blanket claim that all answers were
removed. Warning rendering/delivery must retain this typed already-updated state
instead of falling back to a preparation error or no-change footer.

Warning/error diagnostic delivery on stderr remains best effort: failure to
deliver a warning does not change completed-write status, and failure to deliver
an error does not replace the underlying failure status. Do not introduce new
propagation or status changes for those writes. An unavailable stderr can prevent
the explanatory diagnostic from being seen.

Successful output calls do not guarantee receipt: the runtime can silently accept
an unavailable standard stream without returning an error. This limitation does
not suppress completion errors returned by the established fallible path or undo
completed file changes. Do not add descriptor prechecks, reopen a terminal, refuse
mutations in advance or roll them back to work around it.

## Command context and shared rendering

Keep clap responsible for argument grammar, validation, choices and suggestions.
Adapt structured clap and operational facts into one compact model; shared
composition owns layout. Match known typed variants exhaustively where practical.
Keep opaque external/unexpected causes as useful escaped data, not syntax or
layout instructions. Do not match English messages, regex-patch prose, introduce a
second parser or per-command body templates. Trusted examples are command content,
not a reason for command-specific layout.

### Width-aware compact prose

Resolve width at actual rendering using the existing help/diagnostic policy:
available stderr terminal width, capped at 100 display cells, or 100 when size is
zero/unavailable. NO_COLOR/basic terminals still wrap at available width; CI and
redirected plain output use the same resolution and fallback, not a colour-based
bypass. Keep width explicit in renderer tests. Measure display cells, including
wide and combining Unicode, not bytes or character counts. Renderer-added ANSI
has no width.

Account for the whole visible line: severity symbol/label, two-space supporting
base, four-space group base, and field/number/source/Tip labels. Headline
continuations hang under the message and remain severity-styled; labelled values
and Tip continuations hang under their text. Semantic manual next-action lines
retain the same ownership and hanging indent. Paragraph/block separators are
literally empty. Authored line breaks express meaningful paragraphs, alternatives
or actions, not fixed-column sentence wrapping.

Distinguish authored prose from indivisible literal/opaque atoms before layout.
Literal paths, commands, flags, identifiers and escaped values retain internal
spaces and spelling. Opaque parser/schema/I/O details remain verbatim display data;
do not split them to make a line fit. Move an atom to the next useful line when
possible, then allow truthful overflow if it cannot fit. Never truncate, rewrite,
break tokens or escape again. Static tips can contain command atoms too:
`hydragen init` and `--answers VALUE` are not prose word sequences.

Do not detect atoms by quotes, parse English/ANSI roles or blanket-wrap a finished
body. Native usage keeps clap's wrapping with indentation accounted for once;
trusted examples keep their command layout, without a second prose pass.
Prompts, provenance, controls and result statuses retain their own layouts.

### Construction and delivery conventions

`Diagnostic.details` and each `SourceGroup.details` use `Supporting`: an ordered
collection of blocks, each containing related `Row` values. Use the smallest
construction that describes the facts:

- `field("Field:", escaped_value)` adds a separate labelled context block;
  `prepend_field` puts necessary outer context before an adapted child body.
- `rows(vec![Row::field(...), Row::field(...)])` keeps related facts adjacent.
  `row` adds one typed row. `Row::Numbered` takes a static label, typed number
  and escaped value rather than a preformatted heading.
- `source`/`prepend_source` take `SourceHeading`, separating the static role,
  optional escaped identity and typed occurrence. `SourceHeading::plain()` is
  appropriate for a plain summary/comparison or an ordinary field value such as
  `Conflicting source:`; it is not a styled-delivery route.
- Existing `push`/`insert` add unclassified string blocks, not preformatted labels
  or manually inserted blank lines. Their string contents are not proof of
  wrappable prose. `extend` transfers supporting blocks.
- Set `correction` only when useful; the compositor supplies the final typed
  `Tip:` block. Keep syntax/help and report state in their dedicated fields.

These APIs enforce static authored labels, but escaping relies on a reviewed
convention, not an escaped-string type. Raw arguments, paths, names, question IDs,
keys, causes and suggestions must pass through `diagnostic_text::display` once
before composition. Already-escaped adapters must not pass through it again:
in particular `AnswerKey`'s `Display` already escapes its contents. Authored
layout may contain intentional line breaks; external data may not introduce
layout. Never escape the assembled body, trim accepted payloads, or interpret
data as a role. Preserve ordinary Unicode and literal backslashes.

The planned small text/run facility adds explicit authored prose, literal atoms
and semantic breaks. Existing String conversions and field-value methods default
to opaque preservation; opt in explicitly at authored mixed prose/data sites.
Do not force a library-cause field value through prose wrapping. An atom is not
an escaping/safety certificate: raw data still needs the existing escape boundary.
No new text framework or dependency is required by this contract.

Actual operational errors go through `diagnostics::render_error` to
`Diagnostic::render`. Warnings retain the diagnostic through `report_warning`
and `render_severity`. Do not call `.body()` and then apply headline styling:
that flattens the roles before delivery. `.body()` and plain `Display` remain
valid for plain audiences: canonical unwrapped composition, authored semantic
breaks, no terminal I/O or width dependence. Actual rendering accepts resolved
width and retains separate typed logical headline/body roles through final
presentation. Wrapping summary into a flattened string before the old
first-physical-line renderer would incorrectly demote its continuation to body;
do not reconstruct those roles from completed lines. Direct/native/opaque
presentation callers retain narrow explicit handling. Help and guided controls
keep their native renderers.

The finite adoption inventory in the
[design](../openspec/changes/clarify-and-wrap-diagnostics/design.md#5-finite-production-family-adoption)
covers parser facts/catalog, operations, content, add verification, questions,
removal, discovery/output/path context and shared delivery. Each authored compact
prose site needs migration or a narrow native/opaque disposition and coverage;
wrapping only Tip does not finish the increment. Preserve opaque defaults during
migration without treating whole mixed files as opaque exceptions.

When adapting a child diagnostic, transfer only the supporting facts appropriate
to the outer operation. Observation, removal and edit wrappers deliberately choose
their own correction and state. Blindly copying a child's no-change footer into
a warning after creation would make a false claim about completed work.

Use verified command paths for parser usage and help: `hydragen --help`,
`hydragen init --help`, `hydragen add --help`, or `hydragen remove --help`,
including value failures where clap supplies no usage. Generate usage from trusted
command definitions, not guessed argument text. A narrow mapping of clap's fixed generated `Usage: `
envelope to complete known command paths is allowed, not interpreting error prose
or replaying argument parsing.
Root command choices include init, add and remove. Preserve trusted remove
ownership for missing selections and unknown options, including when
`--non-interactive` precedes the subcommand. A user-supplied token that looks like
a command name must not select a different command's usage or help.

If a parser failure's command is unknown, preserve that uncertainty: retain safe useful
details and general `hydragen --help` without claiming root ownership. Omit
unverified command-specific usage/examples rather than inventing a repair. Safe
fallbacks use shared composition, not framework debug field names as the interface.

## Presentation and safety boundaries

- Use the shared red `✕ Error:` headline only when all three standard streams are
  terminals, CI is disabled, `TERM` is not `dumb`, and no explicit colour disable
  applies. A nonempty `NO_COLOR` or `CLICOLOR=0` disables styling. Forced colour
  cannot override these gates; `--non-interactive` controls questions, not eligible
  styling. Do not add branding or guided-session frames to compact failures.
- Keep warnings/errors on stderr and existing exit statuses, including clap's
  usage-error status (ordinarily 2). Explicit help/version stay on stdout with
  status 0 and no error headline. Help uses shared eligible styling and its
  documentation layout; version text remains unstyled. Both follow shared
  invocation opening separation.
- Handle rejected invocations, help, and version before operational dispatch,
  current-directory resolution, layer manifest discovery or loading, schema
  preparation, prompts, or writes. Do not inspect project state to decide which
  syntax error to report. Add requires source arguments in every environment;
  its missing-answer prompts remain governed by interaction policy. Remove
  requires selection arguments and never prompts.
- Escape untrusted arguments, paths, values, causes and suggestions before layout.
  Controls become visible text, not terminal actions or invented diagnostic lines.
  Keep trusted layout separate from data. Display must not normalise or sanitise
  accepted values, alter paths or storage, rerun validation, or change filesystem
  behaviour.
- Native help, prompt labels, optional annotations, rejection/cancellation frames,
  provenance summaries, dynamic question headers and progress retain their existing
  layout and controls. This is a narrow boundary, not an exemption for a compact
  diagnostic placed next to them. External parser/schema/I/O payloads and library
  `Display` contents remain opaque: their surrounding authored labels may be styled,
  but their internal text must not be parsed for roles.

## New-error checklist

When adding an error or known variant:

- Supply a concrete typed problem, affected source/file/field and relevant base.
- Use shared layer-root-relative path context when established; keep references,
  identity and metadata distinct. For warnings, identify the actual operation
  limitation/consequence rather than treating all retained data as noteworthy.
- Preserve useful causes and provide cause-specific recovery when it helps.
- Does each stated cause or rule apply to this actual input, and does the next
  action address it? Omit unrelated constraints, retain independent known failures,
  and preserve uncertainty when a cause cannot be established.
- For name failures, keep schema-backed validity separate from explanation;
  approved-policy evidence must gate specific guidance, with structured fallback.
  Distinguish the rejected name or directory component from filesystem path context.
- Identify known operation state; do not infer mutation from error wording. When
  reusing an adapter, do not assume the operation phase of its earlier callers.
- Escape untrusted data at the display boundary, preserving accepted values.
- Separate static authored roles from escaped values and typed counts. Decide
  which rows belong together, put context before correction, and ensure grouped
  continuation lines retain their source's indentation. Omitted facts leave no
  empty label or spacer.
- Explicitly distinguish wrappable prose from literal/opaque runs; include
  commands with spaces and external leaves. Keep the logical headline separate
  from supporting content through final rendering, not just its first line.
- Use shared composition or the supported guided variant, with a safe unexpected
  fallback rather than a panic or silently missing detail.
- Preserve semantic roles through actual error **and warning** delivery. Check
  wrapper recovery/state independently of any adapted child.
- Add a representative family fixture with behavioural assertions, then review
  its wording beside related errors. Shared layout cannot guarantee clear prose.
- Update the [family matrix](cli-diagnostic-families.md) for a new family or
  boundary. Extend the role-aware output assertions for new fields and prove the
  production-boundary guard still catches ad hoc prose labels and flattening.
  A native or opaque exception needs a narrow reason and adjacent-label coverage.

## Tests and experience review

Review root/init/add/remove families: parser arguments, values, options, commands,
conflicts and fallbacks; init inputs, defaults and prerequisites; loading, schema
and encoding; add verification and remove selection/answer cleanup; editing,
creation, replacement and cleanup; guided input and cancellation; and completion
reporting. Keep universal style, security
and state assertions separate from parser-only usage/example/help checks. Assert
shared order, punctuated sentence case, indentation, single block gaps, labels and
useful omissions; retain parser usage/example adjacency and help target. Do not
conceal competing body templates.

Cover single/multiple failures, existing versus supplied sources, ambiguous
occurrences, nested invocation bases, same-identity aliases, genuine conflicts and
current versus dependency symlinks. Exercise rare state, I/O, reporting and cleanup
failures through deterministic test seams, not unreliable real-disk failures.
For remove, include unknown mixed batches, ambiguous names, unavailable local
identities (including published-name uncertainty), source-independent exact
selection/cleanup, silent selected-local display lookup and fallback, and
already-updated completion-reporting failures.
Review uppercase-only and mixed-cause name failures beside other error families;
include changed/unknown schema policy and internal setup failures so concise
feedback does not become incomplete, stale or misleading.

Compare styled/plain structure and meaning. Check positive role placement:
eligible severity belongs only on headlines, neutral bold cyan on authored
labels, normal foreground on values/prose, and dim counts on result sections.
Do not replace old supporting-ANSI bans with a blanket permission for ANSI.
Check CI, every redirected-stream combination, dumb terminals, explicit colour
disables against force, and `--non-interactive`. Hostile values and suggestions
must remain inert; ordinary Unicode, backslashes and accepted values must survive.
Test known command ownership and ambiguous fallback separately: a command-like
token must not redirect help.

Use captured output and bounded actual-terminal tests with child-process cleanup.
Check status, streams, prompts or their absence, and file state, including no-write,
no-op and partial/completed writes. Combine hostile layer manifest cases with a
call-order review: silence alone does not prove parsing preceded project access.
Preserve operational safety assertions.

Inspect representative errors together at normal and narrow terminal widths.
Use deterministic width 40, 80, above-cap and unavailable-size cases, plus tiny
widths for termination. Cover wide/combining Unicode, ANSI-independent cells,
literal spaces and escaped newlines, long atoms, semantic manual paragraphs,
field/number/source labels, nested Tip hanging indentation and all wrapped
headline lines. Test actual styled/plain rendering at the same width (including
real prefix costs), separately from canonical `.body()`/Display assertions.
Update shared helpers that assume first-physical-line headline punctuation rather
than weakening safety/role/state checks.
Assess beauty, enjoyment, functionality, and ease of use explicitly: the hierarchy
should be calm and readable, choices and recovery actionable, and one-shot output
free of unnecessary ceremony. Passing snapshots alone do not establish a coherent
experience.

The maintained [family matrix](cli-diagnostic-families.md) maps the production
audit to fixtures and intentional native/opaque boundaries.
`tests/diagnostic_presentation_guard.rs` is a bounded structural backstop for
prose-label sinks and named production delivery boundaries, with synthetic
bypasses that must fail. It is not a Rust compiler or proof that arbitrary new
output paths are safe; family review and actual delivery tests remain required.
No implementation, guard or fixture reads planning artifacts as test assets.
