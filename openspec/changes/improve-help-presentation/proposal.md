## Why

Hydragen's help deliberately uses uniform plain text even in capable terminals,
making commands, options, examples, and detailed guidance harder to find at a
glance. Developers moving from the styled interactive prompts to help should
encounter the same intentional visual hierarchy, without sacrificing readable
plain output or changing operational behaviour.
The current opening description, “Build projects from shared layers”, also narrows
the product to building projects and can overstate the prototype's capabilities;
help needs a more accurate introduction and a clear route to the full docs.
Command explanations also need plain, focused wording: “Declare verified local
layer dependencies without fetching or rendering” makes readers decode internal
concepts before learning that `add` adds layers to the current layer.

## What Changes

- Give root and subcommand help a restrained visual hierarchy consistent with
  guided input: cyan/bold section headings, bold commands and option spellings,
  normal-foreground explanations, and dimmed secondary syntax annotations.
- Apply that hierarchy to the authored example and guidance sections as well as
  clap-generated usage, commands, arguments, and options.
- Begin every invocation's human terminal output with one blank line, shared
  across commands, outcomes and output streams. Keep captured/redirected and CI
  output unchanged; spacing is independent of colour and basic-terminal settings.
- Reuse the same usage presentation in help and parser errors: include `[ARGS]`
  in root-level usage, retain precise command-specific inputs, and share neutral
  syntax styling and native wrapping without altering canonical parser metadata.
- Replace the root introduction with “A development system for shared code,
  configuration and project files.”
- Show `Usage: hydragen [OPTIONS] <COMMAND> [ARGS]` in root help, followed by
  `Run hydragen <COMMAND> --help for command-specific options and arguments.`
  Keep each command's precise usage generated from clap's argument definitions.
- Rewrite existing command summaries around the user's action: `init` sets up
  the current directory as a layer, `add` adds one or more layers to the current
  layer. Avoid implying repeatable layer creation in one directory or mandatory
  batch input. Add concise supporting explanations where needed, without hiding
  important limitations or requiring prior design knowledge.
- **BREAKING:** Remove the separate `help` subcommand, including its command-list
  entry, rather than keep a hidden alias. Use `-h` / `--help` consistently:
  `hydragen --help` for the overview and `hydragen add --help` for command help.
  Existing `hydragen help` and `hydragen help <command>` invocations will become
  unsupported-command usage errors.
- Apply the same clarity standard to option descriptions, including generated
  help/version controls and maintained input options. Use `Show general help`
  for root help flags and name the command in command-specific help flags, such
  as `Show help for hydragen add`. Use `Show version` for version and
  `Run without asking questions` for
  `--non-interactive`. Keep defaults, accepted inputs, requirements, and safety
  details close to the options they qualify.
- Use `command` rather than clap's internal `subcommand` terminology in
  application-owned parser diagnostic summaries. Retain the actual rejected
  input, display escaping, suggestions, context, streams and exit status.
- Establish a durable `AGENTS.md` authoring and review rule for current and future
  command and option help: action first, clear object and target, unfamiliar terms
  explained locally, accurate wording about repeatability, item counts and
  omitted arguments, and relevant details separated from the concise summary.
- Add a final `Documentation:` section to root, init, and add help, linking to
  `https://github.com/hydratic-applications/hydragen#readme`. Keep essential
  command guidance and safety information available offline in help.
- Reuse the existing conservative styling eligibility and colour-disable rules.
  Keep all help content available in plain output, with the same useful spacing,
  indentation, and width-aware wrapping.
- Explicitly replace the existing always-plain-help policy, while preserving
  unstyled version text, successful help on stdout, parser-error classification,
  parse-before-operation safety, and the absence of logos or session frames.
- Verify supported help forms, plain/styled equivalence, representative widths,
  and visual consistency through tests and actual terminal review.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli-interaction`: Define shared help styling, an accurate root introduction,
  discoverable command arguments, clear command and option explanations,
  future-authoring guidance, documentation footers, plain fallbacks, and
  visual/wording review. Remove the redundant help subcommand and revise the
  always-plain-help policy. Extend shared first-output spacing and syntax
  presentation without changing parsing, streams, statuses or input behaviour.
- `layer-initialization`: Replace the always-plain clause in the help contract
  with the shared help presentation policy while preserving content, wrapping,
  outcomes, and filesystem safety.

## Impact

- CLI presentation and help-route simplification: primarily `src/main.rs`,
  `src/presentation.rs`, and a small help-presentation module if useful. Disable
  clap's automatic help subcommand while retaining its generated help flags.
- Retain clap for parsing, command metadata, generated help, and wrapping; retain
  cliclack for interactive prompts. No new runtime dependency is expected.
- Extend help/usage tests and existing terminal-test support. Protect
  `src/usage_errors.rs` and its catalog from help styling changing their trusted
  plain command metadata or diagnostic behaviour.
- Add command-help authoring guidance to `AGENTS.md` now and align help styling
  policy during implementation; record the design in `openspec/design-questions.md`.
  Integrate the reported help readability and confusing-command examples into
  `FOUNDATIONS.md`, without introducing a new value or prescribing terminal
  colours in the foundations. No glossary change is needed.
- No changes to layer manifests, flags, input routes, dependency handling,
  network access, or writes. No new pager, theme setting, colour flag, branding,
  or command-wide redesign.
