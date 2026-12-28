## ADDED Requirements

### Requirement: Begin terminal output once per invocation

Every invocation MUST begin its first actual output with one blank line when
stdin, stdout and stderr are all terminals and CI is disabled. This MUST apply
to help, version, parser and operational errors, warnings, informational and
success results, and guided flows. Spacing MUST be independent of colour,
`NO_COLOR`, `CLICOLOR`, `TERM=dumb` and `--non-interactive`. Any non-terminal
standard stream or enabled CI MUST suppress this added gap on both output streams.

A shared invocation-scoped delivery boundary MUST emit the gap on the first
actual output's existing channel, not speculatively on stderr. It MUST NOT emit
another opening gap for later messages, output-channel changes or guided
introductions. Guided init/add MUST no longer own a separate leading newline.
Silent invocations MUST remain silent. First-output attempts MUST be claimed
before writing the prefix so partial or failed writes cannot repeat it during
fallback reporting. Existing warning best-effort, completion flush, committed
filesystem-state reporting and parse-output failure policies MUST remain intact.

#### Scenario: Terminal outcomes share opening separation

- **WHEN** help, version, success, info or an error is the first output in an all-terminal CI-disabled invocation
- **THEN** exactly one blank line precedes it on its own output channel, including with colour disabled or a basic terminal
- **AND** stdout-only outcomes do not create stderr output

#### Scenario: Warnings do not restart spacing

- **WHEN** a warning precedes another warning, a result, an error or a guided introduction, including a switch between stderr and stdout
- **THEN** only the invocation's first output has an opening gap
- **AND** guided interaction retains native session spacing without a second invocation prefix

#### Scenario: Automation remains unchanged

- **WHEN** any standard stream is redirected or CI is enabled, even with forced colour or non-interactive controls
- **THEN** no new invocation gap is emitted on either stream
- **AND** existing output channels, statuses and prompt eligibility remain unchanged

#### Scenario: Prefix delivery fails

- **WHEN** the first prefix or output write fails before or after a completed filesystem operation
- **THEN** existing exit-status and truthful write-state reporting apply
- **AND** fallback delivery does not attempt another opening prefix

### Requirement: Share displayed usage syntax across help and diagnostics

Trusted displayed usage MUST come from one shared native-metadata-derived
presentation for help and parser diagnostics. Root usage MUST display
`Usage: hydragen [OPTIONS] <COMMAND> [ARGS]` everywhere root syntax is relevant,
including unknown-command and missing-command errors. Command-specific usage
MUST retain precise required and optional inputs from the command graph.

Styled usage MUST use the help palette: bold cyan Usage labels, bold command
syntax and dim placeholders. Trusted example syntax and help-command references
MAY use those same neutral roles. Only the error headline MUST use severity-red;
ordinary details, recovery prose, causes, paths and values MUST remain normal
foreground. Plain output MUST retain equivalent content and layout. Native
word-boundary wrapping MUST account for diagnostic indentation at narrow widths,
preserving intact long tokens without blanket usage-line exceptions.

Canonical plain clap usage and complete-document context evidence MUST remain
separate and unchanged. Displayed `[ARGS]` MUST NOT become a parser argument,
canonical-usage override or alternative grammar. Syntax roles MUST be assigned
to trusted typed presentation facts, not recovered by matching finished English
or arbitrary ANSI. Opaque/unknown errors MUST retain safely escaped data and
conservative context without fabricated command ownership. Diagnostics MUST NOT
acquire full help documents, documentation footers or unrelated syntax guidance.

#### Scenario: Root help and an unknown command agree on syntax

- **WHEN** a developer compares root help with `hydragen notreal`
- **THEN** both present the same root synopsis including [ARGS] and the same neutral syntax hierarchy
- **AND** the error keeps its concise diagnostic body, stderr, usage status and actual escaped rejected token

#### Scenario: Precise syntax survives in current and future commands

- **WHEN** init, add or another metadata-defined command produces an attributed parser diagnostic
- **THEN** displayed usage retains that command's native requirements, including add's required source
- **AND** canonical context recognition and unsupported-graph fallback remain independent of displayed syntax

### Requirement: Present explicit help with a shared readable hierarchy

Supported explicit root and subcommand help MUST use one shared presentation
policy for `-h` and `--help`. The separate help subcommand MUST be disabled under
the flag-only help-interface requirement below. In eligible
terminals, generated and authored section headings MUST be bold cyan, command
names and option spellings MUST be bold normal foreground, example command lines
MUST use bold emphasis, and placeholders and secondary syntax annotations MUST
be dim normal foreground. Descriptions, detailed guidance, and safety/privacy
information MUST remain normal foreground rather than dimmed prose. Help MUST
NOT use status-severity colours to imply an operational result.

Eligibility MUST follow the shared policy: all three standard streams are
terminals, CI is disabled, `TERM` is not `dumb`, and neither a nonempty `NO_COLOR`
nor `CLICOLOR=0` disables styling. CI, any redirected standard stream, basic
terminals, and explicit disables MUST retain plain output even with forced
colour. Global `--non-interactive` MUST NOT independently disable help styling.

Plain help MUST contain no ANSI styling, including bold or dim escapes, and no
substitute decoration. At the same width, removing styling from styled help MUST
yield the same words, whitespace, and layout as plain help. Both routes MUST
retain useful section spacing, indentation, content, defaults, choices, and
copyable shell examples, without a logo, product/version banner, status icon,
guided-session frame, spinner or prompt. Opening separation MUST follow the
shared once-per-invocation terminal-output rule.

Clap MUST remain authoritative for arguments, usage, supported help forms, and
native wrapping. Help styling MUST NOT introduce an argv scanner, a second
argument grammar, or semantic matching of finished help prose. Presentation-only
target recovery MUST use structured metadata or complete trusted native help
documents; unresolved or ambiguous recovery MUST preserve original plain help
rather than guess a command. Supported current help forms MUST resolve correctly.
Shared syntax styling MUST NOT change trusted plain parser metadata,
help-on-missing-input failure classification or version text. Usage in parser
diagnostics MUST follow the shared displayed-syntax requirement.

Root and subcommand help MUST wrap ordinary prose at word boundaries, respecting
narrower detected widths and a 100-column maximum/fallback. Init and add option
descriptions MUST remain on following lines. Styling MUST NOT count toward
display width. Long unbreakable tokens MUST remain intact, and example commands
MUST retain their argument boundaries, quoting, and deliberate continuations.

#### Scenario: Scan root help in an eligible terminal

- **WHEN** a developer requests root help through a supported explicit form in an eligible terminal
- **THEN** usage and section labels use bold cyan, command/option spellings are bold, and secondary syntax is dim
- **AND** explanatory text remains normal foreground with no operation frame or status icon
- **AND** stdout carries help with status zero and no operational dispatch

#### Scenario: Authored init and add guidance follows the same hierarchy

- **WHEN** a developer requests init or add help in an eligible terminal
- **THEN** generated and authored section headings use the same heading style, and example commands receive bold emphasis
- **AND** input-route rules, defaults, source/answer bases, and safety/privacy guidance retain their full meaning in normal foreground
- **AND** stripping styling preserves the copyable example commands, including quoting and continuations

#### Scenario: Explicit colour disabling beats forced colour

- **WHEN** any supported help form runs with nonempty `NO_COLOR` or `CLICOLOR=0`, including alongside forced colour
- **THEN** all help is plain, without ANSI colour, bold, dimming, or substitute icons
- **AND** section spacing, indentation, content, streams, and successful status remain intact

#### Scenario: Automation and mixed streams stay plain

- **WHEN** help runs with CI enabled, `TERM=dumb`, or any non-terminal standard stream, including while colour is forced
- **THEN** stdout help remains plain and opens no terminal or input session
- **AND** a non-terminal stdin or stderr prevents styling even when stdout is a terminal

#### Scenario: Non-interactive does not mean unstyled

- **WHEN** help runs with global `--non-interactive` in an otherwise eligible terminal
- **THEN** help retains its shared styling without asking questions

#### Scenario: Equivalent forms preserve their native help variant

- **WHEN** help is requested with root/init/add `-h` or `--help`
- **THEN** each form retains clap's command target and short/long help semantics while receiving the shared presentation policy
- **AND** style differences do not change accepted arguments or help content

#### Scenario: Help remains readable at review widths

- **WHEN** root, init, and add help are rendered at 40, 80, and 100 columns in styled and plain modes
- **THEN** ordinary prose respects the width using display columns rather than ANSI byte counts
- **AND** stripping styles at a given width yields the same plain layout
- **AND** examples retain valid shell syntax, and unbreakable tokens remain intact without exempting surrounding prose from wrapping

#### Scenario: Shared presentation preserves diagnostic and version outcomes

- **WHEN** an invocation produces a parser failure, including help-on-missing-input, or requests version instead of explicit help
- **THEN** it retains its established diagnostic or unstyled-version route, stream and status, with shared opening separation and displayed syntax where relevant
- **AND** ordinary diagnostic supporting prose remains normal foreground and opaque data remains safely escaped

### Requirement: Orient help readers and link to full documentation

Root help MUST replace `Build projects from shared layers` with
`A development system for shared code, configuration and project files.` in root
`-h` and `--help` output. The description MUST appear before Usage in normal
foreground and wrap as ordinary prose. It MUST NOT become a logo, product/version
banner, or assertion that the
prototype builds projects or renders shared content. Init and add MUST use the
action-focused descriptions required below, without repeating the root description.

Root, init, and add help MUST end with exactly one `Documentation:` section
containing the complete literal URL
`https://github.com/hydratic-applications/hydragen#readme` on its own indented line.
Both `-h` and `--help` output MUST include the footer. The heading MUST follow the
shared heading style; the URL MUST remain normal foreground and fully visible in
both styled and plain output.
The URL MUST remain an intact token even if it exceeds a narrow terminal width.

The URL MUST be maintained as shared static help content, not discovered from
the invocation directory, Git configuration, or network. Displaying it MUST NOT
fetch documentation, start a browser, or emit OSC hyperlink controls. It MUST NOT
appear as a new footer in version output, operational results, or compact
parser-error bodies. Essential command guidance, examples, defaults, input-route
rules, and safety/privacy information MUST remain locally available in help;
the link MUST supplement rather than replace them.

#### Scenario: Understand the root introduction

- **WHEN** a developer requests root short or long help through a supported explicit form
- **THEN** the revised development-system description appears before Usage rather than the old build-projects tagline
- **AND** it uses readable normal-foreground prose and wraps at narrow widths

#### Scenario: Find the repository documentation from any primary help page

- **WHEN** a developer requests root, init, or add help through `-h` or `--help`
- **THEN** exactly one final Documentation section contains the complete repository README URL
- **AND** init/add show their action-focused descriptions and preserve all meaningful guidance
- **AND** the footer is equally discoverable in plain output, with no ANSI when styling is disabled

#### Scenario: A documentation URL exceeds the terminal width

- **WHEN** a help page is displayed in a 40-column terminal
- **THEN** the documentation URL remains complete and unchanged on its own line even if it exceeds the width
- **AND** surrounding prose continues to wrap normally

#### Scenario: Documentation navigation remains passive and optional

- **WHEN** help runs offline or in an unrelated checkout with a different Git remote
- **THEN** it displays the same static URL without Git or network discovery, browser launch, or OSC controls
- **AND** all essential usage and safety information remains available without following the link
- **AND** version, operational, and parser-error output do not acquire documentation footers

### Requirement: Offer help through flags without a separate help subcommand

Root and operational commands MUST expose help through `-h` and `--help`, using
clap's native help handling and existing short-versus-long help semantics.
`hydragen --help` MUST show the general overview and
`hydragen <COMMAND> --help` MUST show that command's help. Help flags MUST
retain successful stdout output and run before operational dispatch.

The canonical command definition MUST disable clap's automatically generated
help subcommand. The actual command graph, root command list, and diagnostic
command choices MUST NOT expose `help` as a command. There MUST NOT be a hidden
help alias, custom help dispatcher, or argv rewrite retaining that route.
`hydragen help` and `hydragen help add` MUST instead fail as unsupported commands
through the shared parser-error route, on stderr with clap's usage-error status,
before discovery, schema preparation, prompts, or writes.

#### Scenario: Request general or command-specific help consistently

- **WHEN** a developer requests root, init, or add help with `-h` or `--help`
- **THEN** the CLI displays the appropriate general or command-specific help on stdout with status zero and no operational work
- **AND** root lists init and add as commands, with help available under Options rather than as a third command

#### Scenario: Removed help-command forms are rejected

- **WHEN** a developer invokes `hydragen help` or `hydragen help add`
- **THEN** the invocation fails as an unsupported command through the shared usage-error presentation on stderr
- **AND** no hidden alias handles it, no command choices advertise it, and no operational work occurs

### Requirement: Discover command-specific options and arguments from root help

Root `-h` and `--help` output and root-level parser diagnostics MUST show
`Usage: hydragen [OPTIONS] <COMMAND> [ARGS]`. In help, this MUST be followed
directly beneath by
`Run hydragen <COMMAND> --help for command-specific options and arguments.`
Diagnostics MUST retain their concise command-help recovery instead of
inserting this help-page hint.
The hint MUST precede the command list and options, remain normal-foreground
guidance, and wrap as ordinary prose. The `[ARGS]` placeholder MUST follow shared
secondary-syntax styling, with identical content in plain output.

The overview MUST use `[OPTIONS]` for global options and `[ARGS]` as a generic
indication of command-specific options and positional arguments. It MUST NOT
change any command's required or optional inputs or imply that required inputs
can be omitted. Precise command usage MUST remain generated from clap's argument
definitions; add MUST still show its required `<SOURCE>...` input.

This refinement MUST be confined to displayed syntax presentation. It MUST NOT add a
catch-all root argument, alter command names or canonical parser usage, duplicate
command-specific argument grammars, or change canonical usage and command
context recovery. Displayed error usage MUST follow the shared syntax policy.
Trusted native-help recognition MUST remain consistent with
the revised root help in both plain and styled modes.

#### Scenario: Find out how to pass command-specific input

- **WHEN** a developer requests root help through a supported explicit form
- **THEN** usage includes `[ARGS]` after `<COMMAND>` and the command-help hint appears beneath it before the command list
- **AND** both the overview and hint remain readable in styled and plain output at representative widths

#### Scenario: Retain precise per-command requirements

- **WHEN** a developer follows the hint to `hydragen add --help`
- **THEN** add help shows its native usage with required `<SOURCE>...` rather than replacing it with generic optional `[ARGS]`
- **AND** bare add still fails for missing sources, init remains usable without input arguments, and root/command help remain available through `-h` and `--help`

#### Scenario: Preserve parser handling while refining help usage

- **WHEN** a parser failure or help-on-missing-input outcome occurs after the root help refinement
- **THEN** existing diagnostic streams, statuses, canonical usage evidence and command-context recovery remain intact while displayed syntax follows the shared policy
- **AND** no catch-all argument accepts input that the original parser would reject

### Requirement: Explain commands in concise user-focused language

The root command list and corresponding command help MUST use these summaries:
`init` — `Set up the current directory as a layer`;
`add` — `Add one or more layers to the current layer`.
Summaries MUST lead with the user's action, name the object, and make the target
clear where it matters, rather than lead with internal validation terminology
or excluded operations. The old add summary, `Declare verified local layer
dependencies without fetching or rendering`, MUST be replaced.

Init and add help MUST include concise supporting context sufficient to
understand their actual effects without prior design knowledge. Init MUST explain
that it creates a layer manifest, the file identifying the layer, in the current
directory rather than a separate project directory, and will not overwrite an
existing layer manifest. It MUST NOT imply that repeated init invocations can
create multiple layers inside that directory. Add MUST make clear that a single
source or several sources are accepted and MUST explain that it
records which other layers the current layer depends on in that layer's layer
manifest, how the current layer is identified by the nearest layer manifest in
the invocation directory or its parents, and that source arguments identify
local layer directories. Root guidance MUST teach `hydragen --help` for the
overview and `hydragen <COMMAND> --help` for a particular command, without
advertising the removed help subcommand or implying that general help includes
all subcommand details.

Short and long help MUST retain essential context, useful examples, input/path
rules, and important limitations and safety/privacy information. Detailed
limitations MUST appear with the guidance they qualify rather than clutter
command summaries. Help MUST NOT imply that add already copies or applies files;
it MUST explain the recorded relationship and actual no-copy/no-render boundary
in focused guidance. Unfamiliar terms needed to use the command MUST be explained
locally rather than require a separate glossary or design document. Rewording
MUST preserve supported behaviour, not introduce a new operational capability.

#### Scenario: Choose a command from root help

- **WHEN** a developer reads the root command list
- **THEN** init and add use the specified concise action-focused summaries
- **AND** add explicitly accepts one or more layers without leading with verification, fetching, or rendering terminology
- **AND** init describes setting up the directory itself, and help flags are discoverable in Options

#### Scenario: Understand init without prior implementation knowledge

- **WHEN** a developer requests short or long init help
- **THEN** its summary matches the root command list and concise context explains the layer manifest it creates in this directory
- **AND** it explains that an existing layer manifest will not be overwritten without suggesting repeatable layer creation, another project directory, or Git setup

#### Scenario: Understand the target and effect of add

- **WHEN** a developer requests short or long add help, including from a nested directory
- **THEN** its summary matches the root command list and context explains the current-layer search and the relationship recorded in its layer manifest
- **AND** local source inputs and an example are understandable without knowing Hydragen's rendering model
- **AND** useful path rules and no-copy/no-render limitations remain available in the relevant detailed guidance

#### Scenario: Discover single-source and batch addition

- **WHEN** a developer reads add's summary and examples
- **THEN** the summary explicitly says one or more layers and the examples demonstrate both one source and several sources
- **AND** the wording does not suggest that multiple sources are required

### Requirement: Explain options by their effect and accepted input

Help MUST use these descriptions for the shared controls:
root `-h` / `--help` — `Show general help`;
init `-h` / `--help` — `Show help for hydragen init`;
add `-h` / `--help` — `Show help for hydragen add`;
root `-V` / `--version` — `Show version`;
global `--non-interactive` — `Run without asking questions`.
The help descriptions MUST clarify the scope where the flag is displayed
rather than use `Print help` or advertise a separate help command.
Command-specific help descriptions MUST name the full canonical command path,
derived from the shared clap command graph, rather than use ambiguous references
such as `this command` or `the specified command`. They MUST NOT imply that the
help flag accepts a separate command argument.

All maintained init/add option and positional descriptions MUST be reviewed and
worded for a reader deciding how to use the command. Descriptions MUST state the
user-visible effect or supplied input in plain language, identify unfamiliar
value concepts where needed, and keep defaults, choices, required values,
relationships between flags, path bases, and safety information close to the
guidance they qualify. Concise descriptions MUST NOT omit meaningful requirements
or imply changed acceptance, defaults, discovery, or prompt behaviour.

Clap's native help/version actions, short-versus-long help semantics, flag
spellings and scope, required values, and operational handling MUST remain
unchanged. Generated-control copy MUST use supported argument metadata
customisation, not post-render prose replacement or a custom help/version
implementation. Plain and styled help MUST convey the same explanations.

#### Scenario: Understand the help flag at each command level

- **WHEN** a developer reads root help or init/add help
- **THEN** help flags say Show general help at root, Show help for hydragen init in init help, and Show help for hydragen add in add help
- **AND** version and non-interactive controls use their specified action-focused descriptions
- **AND** the short and long spellings keep their native actions and do not introduce another help route

#### Scenario: New commands keep explicit help scope

- **WHEN** a future command's help is authored under the shared guidance
- **THEN** its help-flag description names its full canonical command path rather than relying on this or a separately specified target
- **AND** the label derives from the command graph without scanning argv or maintaining another command list

#### Scenario: Understand an input option without implementation knowledge

- **WHEN** a developer reads an init/add option or positional description in short or long help
- **THEN** the text explains what it changes or supplies, with relevant input requirements and defaults available locally
- **AND** command behaviour, accepted values, flag dependencies, path bases, and safety rules remain accurate in both plain and styled output

### Requirement: Apply command-help authoring guidance to future commands

`AGENTS.md` MUST include a standing rule for adding or revising command and option help:
write concise action-first summaries with clear objects and relevant targets,
explain unfamiliar terms where needed, keep detail focused on the reader's task,
and state only implemented capabilities. Important limitations, examples, and
safety information MUST remain visible in the relevant detailed guidance rather
than be removed for brevity or collected in overloaded summaries.

The rule MUST require first-time-reader review of command-list descriptions and
command-specific help together, including plain output. Review MUST check whether
the reader can choose the right command, identify its object and destination, and
understand what changes without prior conversations, source inspection, or
unexplained technical terms. Automated wording assertions MUST supplement rather
than replace this review. The guidance MUST NOT impose arbitrary word counts or
require every future command to repeat irrelevant exclusions.
Review MUST also check whether wording misleadingly implies repeatable creation,
mandatory multiple-item input, or a required argument that is actually optional.
Relevant distinctions MUST be clear without turning summaries into exhaustive
usage instructions.
For options and positional inputs, guidance MUST require explaining the
user-visible effect or supplied value, the relevant scope, and locally available
defaults and requirements. It MUST also establish `-h` / `--help` as the help
interface and disable automatically generated help subcommands when defining
command trees.

#### Scenario: An agent introduces or revises a command

- **WHEN** an agent or contributor follows the CLI development guidance
- **THEN** the guidance requires an understandable action-focused summary and focused supporting explanations
- **AND** it requires review from the perspective of a developer consulting help because they are unsure what to run
- **AND** that review checks repeatability, single-versus-multiple input, and omitted-argument behaviour where relevant
- **AND** it covers option scope, effect, expected input, and useful local defaults or requirements
- **AND** passing exact-string or layout tests alone does not establish that the wording is clear

### Requirement: Use command terminology in application-owned parser summaries

Application-owned parser diagnostic summaries MUST use `command`, consistent
with help's `Commands:` heading, rather than expose clap's internal `subcommand`
term for invalid, missing, or conflicting commands. This wording MUST come from
the existing typed error adapter, not interpretation or replacement of finished
English diagnostics. Internal clap kinds and fields MUST remain unchanged.

Invalid-command summaries MUST identify the actual rejected, safely escaped
input. Existing suggestions, command context, useful details, shared layout,
streams and exit statuses MUST remain intact. Faithful opaque fallback details
MUST NOT be rewritten to force this terminology.

#### Scenario: An unknown command uses familiar wording and the actual token

- **WHEN** a developer invokes `hydragen notreal` or `hydragen render`
- **THEN** the application-owned headline says Unrecognized command and names the actual supplied token, not a fixed example command
- **AND** plain and styled output retain the shared error route, useful recovery, stderr and nonzero usage status without operational work

#### Scenario: Other command diagnostics stay consistent

- **WHEN** typed missing-command or command-conflict facts are adapted
- **THEN** their application-owned summaries also use command while retaining actual context, escaping and recovery
- **AND** internal error kinds and opaque fallback content are not reclassified or text-replaced

### Requirement: Verify help presentation as a CLI experience

Implementation MUST include behavioural coverage and actual terminal review of
styled and plain root/init/add help at representative narrow and normal widths,
alongside representative guided prompts. Review MUST assess beauty, enjoyment,
functionality, and ease of use with explicit rationale rather than infer visual
quality from passing tests.

This change's verification record MUST identify commands, terminal conditions,
widths, output channels and statuses, observed results, and unverified conditions.
It MUST cover colour-disabled output and consider readability on light and dark
terminal backgrounds, recording unavailable backgrounds as unverified. Live
contributor guidance MUST distinguish help's shared styling eligibility from
always-plain version output without changing parser-error or automation policy.

#### Scenario: Review help alongside guided output

- **WHEN** implementation is considered complete
- **THEN** a verification record compares actual terminal help and representative prompts and assesses all four experience goals
- **AND** tests cover colour gates, width/content equivalence, supported help forms, and unchanged diagnostic/version behaviour
- **AND** unsupported or unobserved terminal conditions are disclosed, not assumed verified

## MODIFIED Requirements

### Requirement: Discover init short forms without changing clap defaults

Clap-generated init help MUST show `-n` with `--name`, `-a` with `--author`,
`-d` with `--description`, and `-f` with `--format`, retaining their existing
descriptions and value requirements. Contact flags and `--non-interactive` MUST
remain long-form only. Init-specific short options MUST NOT become global options
or add options.

The CLI MUST retain clap's help flags and enabled version behaviour:
`-h`/`--help` for help and root `-V`/`--version` for version, while disabling the
separate help subcommand under the flag-only help-interface requirement. It MUST NOT add
lowercase `-v` or extend version reporting to additional commands in this change.
Help MUST use the shared help presentation policy; version MUST remain plain.
Both MUST retain successful stdout output without operational dispatch; invalid
short options MUST use the shared parser-error presentation.

#### Scenario: Find shortcuts in init help

- **WHEN** a developer requests `hydragen init -h` or `hydragen init --help`
- **THEN** help shows all four short/long input pairs with useful descriptions and the supported format choices
- **AND** it remains readable at the established help review widths without a branded opening

#### Scenario: Retain help and version defaults

- **WHEN** a developer requests root help with `-h` or `--help`, or root version with `-V` or `--version`
- **THEN** the CLI exits successfully on stdout before operational dispatch, with help following shared help styling and version remaining plain
- **AND** `hydragen -v` remains an unsupported-option usage failure

#### Scenario: Short init options stay scoped to init

- **WHEN** a developer supplies `-n`, `-a`, `-d`, or `-f` as a root option or an add option rather than an init option
- **THEN** clap rejects the unsupported option before operational dispatch
- **AND** it does not discover or modify a layer manifest

### Requirement: Parse arguments before layer discovery and preserve explicit help

All parser failures MUST be handled before current-directory layer discovery,
layer-manifest loading, schema preparation, prompts, or writes. A missing or
invalid layer manifest MUST NOT replace the argument error or produce a duplicate
warning for a command whose syntax was rejected. Only successful operational
parsing MUST allow layer prerequisites to be checked.

Supported explicit help and version invocations MUST remain successful output on
their established stream, with no error headline, status icon, branding, layer
discovery, validator setup, prompts, or writes. Help MUST follow the shared help
presentation policy; version MUST remain plain. Width-aware help, `-h`/`--help`,
and accepted version forms MUST remain available. The removed help subcommand
MUST fail under the flag-only help-interface requirement rather than be treated
as successful help. A clap help-on-missing-input failure MUST NOT be treated as
a successful explicit help request.

#### Scenario: Missing source outside a layer

- **WHEN** bare add is run where no enclosing layer manifest exists
- **THEN** the missing-source usage error is reported first without searching for a layer

#### Scenario: Valid syntax outside a layer

- **WHEN** add receives a source argument where no enclosing layer manifest exists
- **THEN** normal operational discovery reports the missing current layer manifest
- **AND** it does not report a missing-source usage error

#### Scenario: Help in a directory with invalid duplicate layer manifests

- **WHEN** supported root or subcommand help or version is requested in a directory with invalid or duplicate layer manifest paths
- **THEN** it succeeds with help following the shared presentation policy or plain version output and no layer warnings or errors
- **AND** no files are changed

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

Explicit help MUST retain its own documentation layout under the shared help
presentation policy, separate from diagnostic rendering. Operational failures
MUST retain existing safety/state information and MUST NOT acquire irrelevant
parser usage/examples merely to fill a template.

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
