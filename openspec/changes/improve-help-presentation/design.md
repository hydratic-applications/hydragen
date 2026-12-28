## Context

`src/main.rs` uses clap for parsing and generated help, with `ColorChoice::Never`
and `Styles::plain()`. Explicit help returns through the typed `DisplayHelp`
outcome before operational dispatch. Init and add append substantial guidance in
`INIT_HELP` and `ADD_HELP`; these strings include headings and copyable examples.
The command caps help wrapping at 100 columns, and tests cover narrower layouts.

Interactive prompts already use cyan for active context, bold emphasis, and dimmed
secondary text. `Presentation::detect` owns conservative styling eligibility.
The user reports that uniformly formatted help is hard to scan and feels unlike
those prompts. This is a qualitative readability problem, not evidence that help
is functionally incorrect.

Root help also opens with `Build projects from shared layers`, which reads as a
build capability rather than the broader development system described in the
foundations. The prototype currently creates layer manifests and records
dependencies and answers; it does not build projects or render shared content.
The user chose to retain a better description and add a documentation link,
rather than remove the introduction or replace it with only a link.

The existing `add` summary, `Declare verified local layer dependencies without
fetching or rendering`, also leads with implementation terminology and exclusions
rather than the user's action. Someone consulting help should not need to know
Hydragen's rendering model to discover how to add a layer. The user asked to
improve all existing command explanations and preserve that clarity for future
commands through agent-facing guidance.

Existing specifications and `AGENTS.md` explicitly keep help plain. This proposal
changes that policy deliberately; it does not silently reinterpret “plain” as
already permitting ANSI styling. Version output remains plain. The parser-error
adapter depends on a trusted plain command definition and complete generated
help/usage metadata, so changing global clap styles without protecting that
boundary is unsafe.

The relevant shared design questions are question 9's CLI/automation boundary and
question 10's experience criteria. Resolve help, shared output separation and
trusted syntax presentation; agent interfaces and broader success criteria remain
open.

## Goals / Non-Goals

**Goals:**

- Make section boundaries, command/option spellings, and examples easy to find.
- Reuse the CLI's existing visual language, not add a separate help theme.
- Rewrite command explanations without losing meaningful defaults, rules,
  warnings, or examples, alongside the revised root introduction below.
- Make each command understandable to a reader choosing what to run, without
  prior design knowledge or unnecessary detail.
- Describe the product accurately and make the full repository docs discoverable.
- Keep plain help intentionally readable and equivalent to styled help.
- Preserve clap parsing for operational commands, wrapping, supported help flags,
  stdout, exit status, syntax-first handling, and no operational work on help.
- Remove the redundant help subcommand so developers learn one help convention.

**Non-Goals:**

- No logos, product/version banners, cliclack frames, status icons, prompts,
  spinner, pager or animated help. Opening separation follows the shared
  once-per-invocation terminal rule below, not a help-local prefix.
- No changes to flags, short-versus-long help semantics, version text/classification,
  diagnostic classification, input routes, filesystem operations, or schema
  validation. Removing the separate help subcommand is the deliberate
  compatibility change; its usage failures follow the existing error policy.
  A targeted user-facing `subcommand` → `command` wording correction is in scope,
  without changing diagnostic classification. Shared usage composition and
  invocation spacing are deliberately refined below.
- No new colour controls, user themes, new runtime dependency, or broad rewrite
  of unrelated CLI text. The selected root introduction, command summaries,
  concise supporting explanations, and documentation footer are in scope.
  Preserve meaningful requirements and shell-safe examples when simplifying
  wording. Package metadata and the README are not being rewritten.

## Decisions

### Use a restrained hierarchy drawn from the existing prompt style

Apply these roles consistently to root, init, and add `-h` / `--help` output:

- **Section labels:** bold cyan, including `Usage:`, `Commands:`, `Arguments:`,
  `Options:`, and authored `Examples:`, `Input:`, `Author:`, `Format:`, `Sources:`,
  `Behaviour:`, and `Answers:` where present.
- **Command names and option spellings:** bold normal foreground. Example
  command lines receive the same bold emphasis as runnable syntax, retaining
  complete spelling, quoting, indentation, and deliberate continuations.
- **Placeholders and secondary syntax annotations:** dim normal foreground,
  including usage brackets and clap-generated possible-value/default annotations.
  Preserve all annotation text; it is quieter, not hidden.
- **Descriptions, guidance, and safety/privacy information:** normal foreground.
  Do not dim entire prose sections or make important warnings faint.

Use terminal palette colours, not fixed RGB colours or filled backgrounds.
Colour distinguishes structure, not success/failure. Do not borrow green/red
status semantics for neutral help.

**Alternatives:** Keeping everything plain does not address the request.
Colouring every paragraph adds noise and reduces hierarchy. A decorative help
renderer or cliclack session would introduce a second layout engine and confuse
documentation with an operation.

### Keep an accurate introduction and put full documentation after command help

Replace only the root help description with:

> A development system for shared code, configuration and project files.

Keep it as a short sentence in normal foreground before Usage, wrapping normally
at narrow widths. This follows the foundations' product definition without
claiming that the prototype builds projects, retrieves content, or renders a
workspace. It is descriptive help, not a branded opening. Use the action-focused
init and add descriptions below; do not repeat the product introduction on those
pages.

Add one final section to root, init, and add help, after all existing sections:

```text
Documentation:
  https://github.com/hydratic-applications/hydragen#readme
```

Apply the shared heading style to `Documentation:` and keep the complete URL in
normal foreground, not dimmed. This is the public repository already linked in
the README and configured as this checkout's origin; its README is the entry
point to usage docs, prototype limitations, foundations, and terminology.

Store the destination once as authored CLI help content. Never derive it from a
user's checkout, read a remote, resolve a branch, or fetch the URL during help.
Show the literal URL in both styled and plain modes, with no OSC hyperlink
escapes, automatic browser launch, or network request. The URL stays intact on
its own line even when longer than the terminal width, using the existing
long-token exception rather than inserting spaces or truncating it.

Include the footer once in both `-h` and `--help` output for root, init, and add.
Do not append it to version output, operational results, or compact parser-error
bodies. The plain command definition used for
trusted help recognition must include the same revised description and footer
as explicit help, without changing diagnostic layout.

The footer supplements all existing local guidance and warnings; the user must
not need the network to learn how to invoke a command safely. Its destination
can be changed later if the project adopts a dedicated documentation site.

**Alternatives:** Removing the root introduction would reduce noise, but the
user preferred a broader description that still orients unfamiliar developers.
A link alone at the top would offer no offline explanation of what the tool is.
Keeping the current tagline misses the broader product and suggests functionality
that the prototype does not yet provide. Moving command guidance onto the web
would weaken offline usability and is not part of this change.

### Offer help through flags without a separate help command

Use one help convention at every command level: append `-h` or `--help` to the
command being explored. `hydragen --help` shows the general overview;
`hydragen init --help` and `hydragen add --help` show command-specific help.
The short `-h` spelling follows the same policy, retaining clap's native
short-versus-long help semantics.

Disable clap's generated help subcommand with its supported
`disable_help_subcommand` setting in the shared canonical command definition,
before building plain or styled command graphs. Do not add a hidden alias,
custom help command, argv rewrite, or special dispatcher. The root Commands list
contains `init` and `add`, not `help`. Their help flags remain visible under
Options, and the root usage hint teaches the same flag-based route.

This deliberately replaces the earlier proposal to improve a separate help
command's description. `hydragen help` and `hydragen help add` become ordinary
unsupported-command usage failures through the shared diagnostic path, on stderr
with clap's usage-error status and no operational dispatch. Command choices and
suggestions must reflect the actual graph without advertising a removed command.
Keep no-input root handling, help flags, version flags, and unrelated invalid
input behaviour intact.

**Alternatives:** Keeping both routes is conventional but left the user unsure
when each should be used. Hiding the help command would declutter the list while
retaining two routes, contrary to the selected simplification. Disabling it gives
the prototype one clear convention; accepting the compatibility break is
intentional, not an accidental consequence of rendering changes.

### Make command-specific input discoverable from root usage

Root help must show this usage overview and a short hint directly beneath it,
before the command list and options:

```text
Usage: hydragen [OPTIONS] <COMMAND> [ARGS]

Run hydragen <COMMAND> --help for command-specific options and arguments.
```

`[OPTIONS]` describes global options, `<COMMAND>` identifies the chosen command,
and `[ARGS]` stands for any command-specific options and positional arguments.
The generic brackets mean that additional input depends on the command, not that
a command's required arguments can be omitted. Do not add a root notation
tutorial; the hint directs readers to precise command-specific help.

Preserve native per-command usage and requirements. For example, add still shows
`Usage: hydragen add [OPTIONS] <SOURCE>...`, and bare add still fails for a missing
source. Init remains usable without input arguments. Root and command-specific
help remain available through `-h` and `--help`.

This is a displayed-usage refinement, not an argument-parser change. Root-level
parser diagnostics use the same overview without acquiring the full help page
or its documentation footer. Command-specific diagnostics retain their precise
clap-derived inputs.
Compose the suffix and hint through a root-only supported help template or
native help presentation hook, retaining clap's generated usage component and
command/option sections. Apply it to root `-h` and `--help` in both styled and
plain output. Share the root synopsis presentation with diagnostics. Render
`[ARGS]` with the other dimmed placeholders; keep the help-page hint
normal foreground and wrap it as prose.

Do not declare a catch-all argument, insert `[ARGS]` into the command name or
canonical parser usage, hand-maintain command-specific syntax, or append text by
matching a finished help string. Keep canonical parser usage and command-context
recovery unchanged. If root help templates participate in trusted complete-help
matching, use the same template in the plain help definition and styled variant
so explicit-help and help-on-missing-input recognition remain consistent.

**Alternatives:** Keeping only `<COMMAND>` is technically conventional but hides
the additional input from an uncertain reader. Listing all command grammars in
root usage would add noise and duplicate clap's definitions. The generic suffix
and focused hint make the next step clear without that duplication.

### Explain the user's action before constraints or implementation detail

Use these concise summaries in the command list and their corresponding help
pages:

- `init`: `Set up the current directory as a layer`
- `add`: `Add one or more layers to the current layer`

These choices address two ambiguities in the earlier proposed summaries:
init sets up the directory itself, rather than repeatedly creating layers inside
it, and add accepts one source as well as a batch. General help remains the root
overview, not a combined dump of every subcommand's detailed help.

Start with a familiar action verb, name what the command acts on, and include
its destination when that distinction matters. Do not lead with implementation
steps such as verification, terms such as rendering, or lists of excluded work.
The summary helps readers choose a command; detailed help helps them use it.
Keep command summaries in clap metadata rather than a separately maintained
display list. Retain clap's native help-flag handling.

Concise does not mean incomplete. Add a brief, action-focused explanation to the
authored init/add help where a summary alone leaves an important question:

- **Init:** Explain that it creates a layer manifest, the file identifying the
  layer, in the current directory and will not overwrite an existing layer
  manifest. Do not imply that it creates a separate project directory,
  configures Git, or can repeatedly create layers inside this directory.
- **Add:** Explain that it records which layers the current layer depends on in
  that layer's layer manifest. Explain the current layer as the one identified by
  the nearest layer manifest in this directory or its parents, not necessarily
  the invocation directory itself. Explain that source arguments identify local
  layer directories and that one or several can be supplied, with the existing
  single-source and batch examples demonstrating both.

Teach `hydragen --help` for the overview and `hydragen add --help` for add.
Native usage and examples supply invocation details without a longer headline.

Keep these explanations to the context needed for the command, not a tutorial
on Hydragen's whole model. Use existing glossary terms consistently, but explain
unfamiliar terms locally when they are needed to use the command. Avoid circular
definitions such as explaining `add` only as “add a dependency”.

Retain the local-source-only boundary, source-path base, answer handling, and
actual no-copy/no-render behaviour in the relevant detailed sections, phrased
for the reader. For example, explain that the command records the relationship
and does not copy files from the added layers; do not make readers understand
“fetching or rendering” to identify the command. Keep safety or data-loss
information prominent rather than demote it merely because it is a limitation.
Descriptions must remain accurate about what this prototype actually does.

The same summary must describe the command in root help and its own help, with
concise supporting context present in both short and long help where needed.
Do not hide essential clarification behind `--help` or the documentation link.
Reorder or simplify prose where helpful, preserving all meaningful rules,
warnings, and copyable examples rather than preserving confusing wording.

**Alternatives:** Merely replacing “declare” with “add” would retain the clutter
and unexplained terminology. Listing every limitation in the summary would make
the command table verbose. Removing limitations entirely would risk misleading
readers about file changes or supported inputs. Use a clear summary followed by
focused detail instead.

### Explain options by their effect and accepted input

Apply the same first-time-reader standard to option descriptions. Removing the
help subcommand makes the help flags the sole help entry point, so “Print help”
should identify the scope instead of describing the output mechanism:

- Root `-h` / `--help`: `Show general help`
- Init `-h` / `--help`: `Show help for hydragen init`
- Add `-h` / `--help`: `Show help for hydragen add`
- Root `-V` / `--version`: `Show version`
- Global `--non-interactive`: `Run without asking questions`

Use context-specific help wording rather than the generic “Show general or
command-specific help” on every page: a root flag shows the overview, while the
flag in a command's help names that command explicitly. Avoid pronouns such as
“this command” and wording such as “the specified command”, which can leave the
target unclear or suggest that the help flag takes a command argument.
For future commands, derive `Show help for <command path>` from the shared
canonical clap command graph, not raw argv, a duplicate command-name list, or
rendered prose. Include the full path, such as `hydragen add`, so scope is clear
even when help is copied or viewed separately from the invocation.
Retain clap's native actions, short/long help variants, flag scope, required
values, and version availability.
Customise generated controls through supported clap argument metadata, not
post-render text replacement or a separate implementation of help/version.

Review all maintained init/add option and positional descriptions, not just the
generated help controls. Lead with what the option changes or supplies; identify
the value in familiar terms. For example, explain `--name` as setting the layer
name and `--answers` as supplying answers as JSON or from a file, then retain the
necessary name/default and answer-map rules in focused supporting guidance.
Do not force a complete constraint list into each short description, but keep
defaults, choices, dependencies between flags, path bases, and safety information
where readers can find them before acting. A shorter description must not imply
that contacts no longer require author, invalid values are accepted, or a
prompt-free route may ask follow-up questions.

Review the descriptions in root and command help, short and long variants, and
plain output. The test is whether a reader can tell when to use an option, what
to pass, and what effect it has, not merely whether every line starts with a verb.
This is a wording pass, not new flags, new defaults, or new argument acceptance.

### Make clear command explanations a standing authoring rule

Add a focused command-help rule under CLI development in `AGENTS.md`, applicable
whenever an agent or contributor adds or revises a command or option. It must
cover the action-first summary, object/target clarity, local explanations of
unfamiliar terms, meaningful detail without duplication, accurate capabilities, and
first-time-reader review. Check whether phrasing implies repeatable creation,
requires multiple items, or requires an argument that is actually optional.
Correct those implications where relevant without packing every usage rule into
the summary.

The review must answer: Can a developer tell which command to choose, what it
acts on, and what will change without reading the design discussion or glossary
first? Review the command list and command-specific help together, including
plain output. Automated assertions can protect wording and content, but cannot
replace this human-language review. Avoid arbitrary word-count limits or an
automatic readability score that can pass unhelpful copy.

This authoring guidance is added during planning; it does not claim the runtime
wording has already changed. Keep exact selected command wording in this change's
specification and examples rather than hard-code it into general contributor
policy. Future commands need equivalent clarity, not identical sentence length
or an unnecessary list of things they do not do. The same guidance directs
contributors to keep help on `-h` / `--help` and disable automatic help subcommands
when defining command trees, rather than reintroduce the redundant route.

### Reuse the shared eligibility policy without changing interaction

Help uses the existing `Presentation.decorated` decision: all standard streams
are terminals, CI is disabled, `TERM` is not `dumb`, and neither nonempty
`NO_COLOR` nor `CLICOLOR=0` disables styling. CI and redirection remain plain even
with `FORCE_COLOR` or `CLICOLOR_FORCE`; explicit disables always win.

`--non-interactive` controls questions, not styling. A help request with that flag
still uses styled help in an otherwise eligible terminal. Plain mode emits no
ANSI, including bold/dim escapes, and no substitute icons. Both modes retain the
same words, whitespace, and layout at the same width after styling is removed.

**Alternative:** Styling when stdout alone is a terminal would be reasonable for
some CLIs but would create a new policy unlike Hydragen's other output. It is
outside this increment; retain the conservative three-stream rule.

### Keep clap's command definition authoritative and diagnostic evidence plain

Keep the baseline command graph and context-recovery evidence plain. Apply styles
only to trusted presentation data, not opaque diagnostic strings or user values.
Help and parser diagnostics share neutral usage syntax presentation; version text
remains unstyled. This supersedes the original help-only syntax-style boundary,
not the canonical plain evidence or parser-outcome classifications.

Build presentation-aware help from the same command definition, using clap's
supported `Styles`, `StyledStr`, and native help rendering/wrapping APIs. A small
CLI-only help module can own the palette, authored sections, and explicit-help
adapter. Do not create a second list of flags, command grammar, or hand-scanned
argv routing.

Use `command` in application-owned parser summaries, consistent with the root
`Commands:` heading. For example, an invalid `hydragen notreal` should report
`Unrecognized command 'notreal'.`, not expose the framework's term `subcommand`.
Apply this at the typed facts adapter, including matching missing-command and
command-conflict summaries, while leaving internal clap kinds/fields and faithful
opaque fallback details unchanged. Do not search-and-replace rendered messages.
Retain the actual escaped invalid token; no default command name may substitute
for it. The user confirmed that the copied `render` output came from a separate
invocation, not an observed attribution bug. Representative unknown-command
tests protect the existing attribution while verifying the wording change.

If the current clap API does not expose the help target and short/long variant
as structured data, resolve the plain `DisplayHelp` document against complete
trusted clap-generated help documents from the built command graph. Match whole
documents only, never headings, user text, or semantic English fragments; share
short/long candidates and render the unambiguous native match with help styles.
Identical candidates may collapse only when they produce identical styled output.
An unresolved or ambiguous document safely keeps its original plain output,
rather than guessing a target. Current supported forms must resolve in tests.
This is a presentation-only analogue of the existing catalog's trusted static
help matching, not another argument parser.

Represent authored appended help as explicit headings, prose, and example blocks
so their roles are assigned before native rendering. Generate plain and styled
content from that one definition; do not regex-highlight a finished help document
or scatter raw ANSI constants through `INIT_HELP` and `ADD_HELP`.

**Alternatives:** Globally enabling clap colours risks altering trusted diagnostic
metadata, pseudo-help recognition, and fallback checks. A custom full help
template risks duplicating clap's usage, choices, ordering, and wrapping logic.
Reparsing argv just to infer the help target adds avoidable parser work and
couples the presentation adapter to invocation handling.

### Preserve layout and content as well as colour

Retain clap's word-boundary wrapping, 100-column maximum/fallback, and next-line
option descriptions for init and add. Keep one clear separation between sections
and readable indentation in both output modes. Use display width excluding ANSI
when verifying 40-, 80-, and 100-column layouts.

Preserve example arguments, values, and quoting after stripping styling.
Deliberate backslash-newline continuations may change physical layout so long
commands remain copyable at narrow widths. The user explicitly approved this
clarification during implementation review: shell-command meaning, not original
line bytes, is the preservation requirement. Maintain examples as authored
command blocks with suitable continuations rather than let prose wrapping split
a command into invalid shell syntax. Do not split a token. Long-token overflow
remains the existing explicit exception, not a reason to stop wrapping prose.

This increment improves wording and exposes the hierarchy; it does not shorten
`-h` by hiding essential guidance in `--help` or replace detailed safety material
with external links. Deliberate content changes are the root usage overview and
help hint, root description, action-focused command summaries, and concise
supporting explanations; the documentation footer is additive.

### Begin terminal output consistently across commands and outcomes

Start an invocation's first visible output with exactly one blank line when all
three standard streams are terminals and CI is disabled. Apply this equally to
help, version, compact success/info/warnings/errors and guided flows, including
`NO_COLOR`, `CLICOLOR=0`, `TERM=dumb` and `--non-interactive`. This is spacing,
not decorative styling or permission to ask questions. Any redirected stream or
enabled CI preserves existing output without a new leading line.

One shared invocation-scoped delivery owner tracks whether output has begun.
Emit the gap on the actual first output's channel; do not write a speculative
stderr line before a stdout-only result. Warnings before a guided introduction,
warning/result combinations and later errors must not restart the invocation's
gap, including when output switches streams. Remove guided init/add's special
leading-newline write rather than adding a second prefix. Do not add gaps between
prompts, before every log, or inside stored values. A silent invocation remains
silent. Keep write/reporting failure semantics and cleanup intact.

### Reuse trusted usage syntax across help and diagnostics

Create one maintained presentation from native command metadata. Help and
root-level parser errors show `Usage: hydragen [OPTIONS] <COMMAND> [ARGS]`;
command-specific errors retain their own required inputs. Use bold cyan Usage
labels, bold command syntax and dim placeholders in eligible styled terminals,
with the same neutral roles as help. Only the error headline is severity-red;
ordinary supporting prose, paths, values and recovery remain normal foreground.

Keep canonical clap usage separately for typed-origin and whole-document
recognition. Do not substitute the display synopsis into that evidence, parse
finished English, infer syntax from arbitrary strings, or inject user-authored
ANSI. Unknown/opaque errors retain safe fallback; never invent a scoped command.
Use native word-boundary wrapping with diagnostic indentation accounted for,
intact long tokens, equivalent styled/plain layout, and no full-help/footer dump.
These shared rules apply to future command definitions, not a special handler
for `notreal` or a duplicated hard-coded root usage string.

### Verify visual quality separately from behavioural correctness

Extend current help and parser tests, and reuse bounded pseudo-terminal support
for actual terminal runs. Cover root/init/add `-h` and `--help`, rejection of
removed help-subcommand forms, native section/option roles, authored sections and
examples, plain/styled equivalence, width limits, the revised root description, one
documentation footer per page, complete literal URLs, action-focused command
summaries and explanations, and every colour gate.
Protect supported version forms, help-on-missing-input failures, diagnostic family
structure, escaping, and no discovery/writes with malformed or duplicate layer
manifests.

During implementation, record actual terminal review in this change's
`verification.md`: commands, widths, environment, streams/status, and comparison
with representative init/add prompts. Review colour and `NO_COLOR`, normal and
narrow widths, and light/dark terminal backgrounds where available. Assess
beauty, enjoyment, functionality, and ease of use explicitly; test success alone
does not establish visual quality. Mark unavailable environments as unverified.

Review the rewritten command explanations as a family, without relying only on
exact-string assertions. Check that the reader can choose `init` or `add`,
understand each operation's object, destination, and actual effect, and discover
`--help` without having to choose between competing help routes.
Include the original `add` summary and the improved copy in the verification
record so the readability decision is concrete, not just “copy improved”.

Review option descriptions alongside those summaries, including generated help
and version controls. Record whether a first-time reader can understand scope,
effect, expected input, and relevant defaults or requirements without knowing
internal parser terminology.

### Reconcile live guidance when implementation lands

The delta specs replace always-plain-help wording in three `cli-interaction`
requirements and the `layer-initialization` help requirement. All unchanged
clauses and scenarios are retained, including unstyled version text. Its terminal
opening gap now follows the shared invocation rule; unchanged output bytes are
not promised for all-terminal execution.

During implementation, update both help/version references in `AGENTS.md` so they
distinguish styled-when-eligible help from unstyled version text, with shared
terminal opening separation for both. Leave
historical archived artifacts unchanged. Record this as a proposed decision in
the shared question list now; mark it implemented only after verification.

The foundations already establish equal experience goals across help and prompts.
Add the user's contrasting help/prompt experience to the existing everyday
development scenario, but do not add a value, prescribe this palette in the
foundations, or imply that the proposed runtime behaviour is implemented.
Integrate the introduction/docs example into that same scenario: a short
description should orient developers, with a route to fuller documentation rather
than an incomplete promise of implemented features. Include the confusing `add`
summary in that same scenario, and reinforce first-time-reader clarity within
the existing DX value rather than add a new value. No new glossary term is
introduced.

## Risks / Trade-offs

- **Dim text can become too faint** → Reserve dimming for secondary syntax;
  keep descriptions and safety guidance normal, and review terminal backgrounds.
- **Presentation corrupts diagnostic context** → Keep the plain parsing graph
  and canonical recovery evidence separate from displayed usage; run diagnostic
  family and escaping regressions.
- **ANSI changes wrapping or example commands** → Render through native styled
  strings and compare stripped output at identical widths, including exact examples.
- **Authored and generated sections drift apart visually** → Assign both the
  same named roles from one palette and review whole help pages.
- **Help-target matching becomes ambiguous with future commands** → Match only
  complete trusted documents, test current forms, and fall back to plain rather
  than guessing. Keep work confined to the explicit-help path.
- **Conservative eligibility omits colour for some human readers** → This keeps
  existing automation behaviour predictable; a broader policy needs its own change.
- **A repository link may move or describe newer features than an installed CLI**
  → Use the maintained public docs entry point, retain essential command guidance
  locally, and keep prototype capabilities explicit in repository documentation.
- **A simpler summary could suggest that add already copies or applies files**
  → Explain the recorded relationship and actual file effects in focused local
  guidance; preserve meaningful limitations without making them the headline.

## Migration Plan

No configuration or data migration is required. Implement help-route
simplification, the shared presentation boundary, authored sections and option
copy, regression coverage, terminal review, and guidance alignment as one focused
increment. Release through the normal CLI workflow, noting the removed help
subcommand and flag-based replacements. There is no hidden compatibility alias.
Rollback restores the old help routes and presentation without changing project
data; operational init/add argument compatibility remains intact.

## Open Questions

No blocking product decision remains for this increment. Exact terminal rendering
and whether clap exposes sufficient help-target metadata must be confirmed during
implementation; the hierarchy, fallback, and diagnostic isolation rules above
bound those choices. Pagers, themes, a compact-help redesign, and broader
stream-based colour policy remain deferred.
