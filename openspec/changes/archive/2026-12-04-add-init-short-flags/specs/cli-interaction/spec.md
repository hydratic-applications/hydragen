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
MUST fail usage validation, not trigger a default author or a question. The inferred format
MUST NOT count as an input flag. Prompt eligibility MUST remain separate from
compact status styling and colour preferences.

The initial add command MUST require source arguments and remain prompt-free in
every environment. Missing arguments MUST be a clap usage failure, not a guided
flow. `--non-interactive` MUST remain accepted without changing add's required
arguments or disabling otherwise eligible compact status styling.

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
- **THEN** init does not prompt or attempt to read answers from another terminal

#### Scenario: CI has a terminal

- **WHEN** init runs without input flags, CI mode is enabled, including by `CI=1` or `CI=true`, and all standard streams are terminals
- **THEN** init still runs non-interactively
- **AND** it uses the directory-name suggestion and YAML default without asking questions

#### Scenario: CI is explicitly disabled

- **WHEN** `CI` is unset, empty, `0`, or `false` in any letter case
- **THEN** that value alone does not prevent otherwise eligible terminal interaction

#### Scenario: Add never asks for missing sources

- **WHEN** add runs without source arguments in an interactive terminal or automation
- **THEN** clap reports the missing arguments without prompts, layer manifest discovery, or file changes

#### Scenario: Add accepts the global interaction control

- **WHEN** valid local-source arguments are supplied with `--non-interactive` before or after add
- **THEN** add remains argument-only
- **AND** compact status styling follows the shared presentation policy independently

#### Scenario: Contact flags never start guided discovery

- **WHEN** either contact flag is supplied, with or without its required author flag through either spelling
- **THEN** the invocation never starts guided input, project/identity discovery, Git/gh probes, workers, or network requests
- **AND** missing required author is a usage error rather than an interactive completion

#### Scenario: Short input flags never start author discovery

- **WHEN** init receives any of `-n`, `-a`, `-d`, or `-f`, alone or mixed with other input flags
- **THEN** it never starts author preparation, project/identity discovery, Git/gh probes, workers, or network requests
- **AND** invalid or incomplete input fails without questions to complete it

## ADDED Requirements

### Requirement: Discover init short forms without changing clap defaults

Clap-generated init help MUST show `-n` with `--name`, `-a` with `--author`,
`-d` with `--description`, and `-f` with `--format`, retaining their existing
descriptions and value requirements. Contact flags and `--non-interactive` MUST
remain long-form only. Init-specific short options MUST NOT become global options
or add options.

The CLI MUST retain clap's existing automatic help and enabled version behaviour:
`-h`/`--help` for help and root `-V`/`--version` for version. It MUST NOT add
lowercase `-v` or extend version reporting to additional commands in this change.
Help and version MUST retain plain successful stdout output without operational
dispatch; invalid short options MUST use the shared parser-error presentation.

#### Scenario: Find shortcuts in init help

- **WHEN** a developer requests `hydragen init -h` or `hydragen init --help`
- **THEN** help shows all four short/long input pairs with useful descriptions and the supported format choices
- **AND** it remains readable at the established help review widths without a branded opening

#### Scenario: Retain help and version defaults

- **WHEN** a developer requests root help with `-h` or `--help`, or root version with `-V` or `--version`
- **THEN** the CLI exits successfully with plain output on stdout before operational dispatch
- **AND** `hydragen -v` remains an unsupported-option usage failure

#### Scenario: Short init options stay scoped to init

- **WHEN** a developer supplies `-n`, `-a`, `-d`, or `-f` as a root option or an add option rather than an init option
- **THEN** clap rejects the unsupported option before operational dispatch
- **AND** it does not discover or modify a layer manifest
