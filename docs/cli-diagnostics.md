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
every successful invocation removes at least one declared relationship and its
associated answers, if any. Only the compact headline uses the status colour, including name emphasis;
supporting groups keep their normal foreground and existing label/count emphasis.

Style does not change a message's established channel or an operation's status.
No-op add still uses stdout and exits zero. Plain output keeps the wording and
layout without colour, icons or an added `Info:` label. Existing colour controls
apply to every style.

## Shared body structure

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

Derive displayed syntax from native command metadata, separately from the plain
canonical usage used to recognize command context. Never reconstruct syntax by
interpreting finished English or arbitrary ANSI. Preserve safe unknown/opaque
fallback and keep errors concise, without a full help page or documentation
footer. Wrap natively with the supporting indentation accounted for.

### Relevant blocks

For compact errors, compose useful blocks in this order, omitting those the
failure does not need. Neutral one-shot messages may need only a headline:

1. **Problem:** One sentence-case, punctuated `Error:` headline explaining what
   failed. A single failure leads directly with its concrete problem and affected
   source when useful, without a generic count or numbered wrapper.
2. **Useful context and correction:** Argument details, cause, field/file location,
   resolution base, choices or suggestion. Use consistent labels, including
   `Possible values:` and `Tip:` for correction. Do not bracket choice lists.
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

Indent supporting lines two spaces and source-group content two more. Use one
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
`✕ Error:` headline is red; trusted syntax uses the neutral help palette and
ordinary supporting prose stays in the normal foreground. Colour-disabled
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

  Possible values: yaml, yml, toml, json, jsonc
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

  Tip: Choose an existing layer directory, or run 'hydragen init'
  in '../layer-b' to initialise it as a layer.

  No files were changed.
```

## Operational prerequisites and paths

For add/remove's missing current layer, use `No layer manifest found in this directory
or its parents.`, then the tip `Run this command from an existing layer directory,
or run 'hydragen init' in the directory you want to use as a layer.` and the
no-files-changed result in separate blocks. Split the tip before `'hydragen init'`
so the command and explanation stay together. Omit a generic counted/numbered
wrapper, absolute invocation path and separate search paragraph: the headline
already explains the search without identifying a file to fix.

Prefer original supplied or stored references when they identify sources clearly;
keep paths to invalid, unreadable or conflicting files. Relative dependency paths
resolve from the declaring layer manifest's directory, not the invocation
directory. Show `Paths are relative to '<base>'.` only when the base is not already
evident or known to equal invocation. Use available context, never extra filesystem
work for formatting; unknown alias identity calls for conservative base context,
not assumed equality.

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
Exact references take priority and an all-exact batch must not inspect any
dependency source, even to improve a result label. Do not diagnose unavailable
unselected sources for this route. For name lookup, every direct local identity
must be established; an unreadable identity leaves uncertainty even when a
published declaration has the requested name. Retain the actual source failure
and reference, then recommend retrying with exact stored references from the
current layer manifest. Do not claim that an unavailable source cannot match.
Multiple matching names need attributed references and exact-reference recovery,
not an arbitrary winner or path-alias expansion.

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

For an unknown remove selection, identify the unchanged argument and explain that
selection accepts a declared name or exact stored reference. A different spelling
that reaches the same directory is not an exact match; a different published
version is not the stored declaration. Do not recommend add's path resolution,
a registry lookup, force removal or a tolerant unknown-selection mode. If a name
lookup is blocked by an unavailable local identity, offer the exact-reference
route rather than requiring source repair or initialisation just to remove it.
Current layer manifest content and association errors still need correction:
remove is not a repair command or orphan-answer sweep.

Unknown/ambiguous selections fail the whole batch without changes, including
requests that matched exactly. Distinguish requests from existing declarations
when reporting multiple failures, preserving request order. A later invocation
for an already-removed dependency is unknown, not a successful no-op.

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
stderr and deduplication, and warn before dependent failures; do not add parser
help, branding or a new success style.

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
atomic replacement means the layer manifest was already updated and the
selected declarations and their associated answer groups have already been removed.
Report the failure without
rollback, retry-as-though-unchanged advice or claiming that saved answers remain.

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

## New-error checklist

When adding an error or known variant:

- Supply a concrete typed problem, affected source/file/field and relevant base.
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
- Use shared composition or the supported guided variant, with a safe unexpected
  fallback rather than a panic or silently missing detail.
- Add a representative family fixture with behavioural assertions, then review
  its wording beside related errors. Shared layout cannot guarantee clear prose.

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
identities (including published-name uncertainty), all-exact batches with no
source access, and already-updated completion-reporting failures.
Review uppercase-only and mixed-cause name failures beside other error families;
include changed/unknown schema policy and internal setup failures so concise
feedback does not become incomplete, stale or misleading.

Compare styled/plain structure and meaning, with colour only on eligible headlines.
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
Assess beauty, enjoyment, functionality, and ease of use explicitly: the hierarchy
should be calm and readable, choices and recovery actionable, and one-shot output
free of unnecessary ceremony. Passing snapshots alone do not establish a coherent
experience.
