# Layer initialisation specification

## Purpose

Define how `hydragen init` creates a layer manifest in the current directory,
including format selection, metadata validation, repository-location checks,
file safety, and command outcomes.

## Requirements

### Requirement: Initialise a layer without choosing a layer type

The CLI MUST provide `hydragen init` to create a layer manifest in the current
directory. It MUST NOT require or emit a root/dependent type declaration.
Initialisation MUST omit dependencies from the layer manifest, without introducing a
permanent restriction on the layer later declaring dependencies. The basename
MUST remain `layer`, independent of the layer's identifying name.

#### Scenario: Initialise a layer

- **WHEN** a developer runs `hydragen init` with valid input in a supported directory with no occupied supported layer manifest paths at its initial check
- **THEN** the command creates the layer manifest with the chosen format's fixed filename in that directory
- **AND** the layer manifest contains no dependency list or layer-type field
- **AND** success output describes a layer rather than a special root-only project

### Requirement: Accept explicit non-blank metadata without prompts

Initialisation MUST use flag-only input whenever any input flag is supplied or
interaction is unavailable. The input flags MUST be `-n`/`--name`,
`-a`/`--author`, `--author-email`, `--author-url`, `-d`/`--description`, and
`-f`/`--format`. Each short/long pair MUST identify the same option and accept
the same values. Different options MUST be usable with mixed short and long
spellings in one invocation. Contact flags and global `--non-interactive` MUST
remain long-form only.

This route MUST accept `-n`/`--name` as an optional override and author and
description as independently optional, without prompting. Contact flags MUST
require author through `-a` or `--author`. When name is not supplied, init MUST
derive a best-effort suggestion from the current directory's
final component under the directory-name suggestion requirement. Flag-only input
MUST use that validated candidate or fail with specific guidance to provide
`--name` when no candidate exists. Guided input MUST display an available candidate
as its Enter-accepted default or collect a required Name without a default.
Init MUST NOT infer unsupplied author, contacts or description on the flag-only
route. Only when no input flags are supplied and interaction is available MUST
init collect input through the guided CLI interaction flow. It MUST NOT combine
flags and prompt answers in one invocation.

Layer name MUST satisfy the maintained schema's shared lowercase layer-name
definition. Author input MUST become an object with a schema-valid non-blank
name and independently optional email and URL. `-a`/`--author` MUST accept a literal
name or recognised npm shorthand through the explicit author-input requirement.
Description MUST retain its existing non-blank string rule. Flags, guided answers,
directory-derived candidates, and complete candidates MUST use the same maintained
schema. Init MUST preserve explicit accepted values without silently lowercasing,
trimming, or replacing invalid characters, apart from removing recognised shorthand
syntax. Directory suggestion transformations MUST NOT be applied to explicit
answers, flags, existing layer manifests, or directory paths. Init MUST NOT impose
an independent content grammar outside the schema.

Invalid flag values or flags without a value MUST error rather than start a
replacement question. Contact flags without either author spelling MUST be clap
usage failures before operational dispatch. An unusable directory suggestion MUST
NOT prevent eligible guided input. An explicit `-n` or `--name` MUST bypass
suggestion derivation.
Internal schema setup failures MUST remain fatal before prompts or writes.
Absent or interactively skipped optional fields MUST be omitted, not written as
empty strings or `null`. Existing target checks, input routes, and exclusive
creation MUST remain unchanged. Equivalent long/short invocations MUST create
identical layer manifest bytes for the same accepted values and format.

#### Scenario: Only name is supplied

- **WHEN** initialisation receives a schema-valid name flag without author or description flags, in any terminal or CI state
- **AND** all other initialisation conditions are satisfied
- **THEN** it succeeds and creates a layer manifest containing only name without prompts

#### Scenario: One optional field is supplied

- **WHEN** initialisation receives a valid name flag and either a non-blank author name or description flag, in any terminal or CI state
- **AND** all other initialisation conditions are satisfied
- **THEN** it succeeds and records the supplied author as an object or description as a string, preserving accepted component values
- **AND** it omits the other optional field

#### Scenario: All metadata is supplied

- **WHEN** initialisation receives a valid layer name, author, optional contacts, and description as flags
- **THEN** it records the accepted author components in an author object and description unchanged
- **AND** it asks no metadata questions and performs no author discovery

#### Scenario: Name override is omitted

- **WHEN** an invocation is flag-only or interaction is unavailable, and it omits both `-n` and `--name`
- **AND** the directory supplies a validated suggestion and other initialisation conditions are satisfied
- **THEN** the command succeeds using that suggestion, including any documented directory-only transformation
- **AND** it records any supplied author or description, omits unsupplied fields, and asks no questions

#### Scenario: No usable directory-name default

- **WHEN** no name override is supplied and the directory supplies no usable suggestion
- **THEN** eligible guided init opens a required Name prompt without a default
- **AND** flag-only init fails with cause-specific `--name` guidance without prompts, author discovery or writes
- **AND** an explicit `-n` or `--name` bypasses suggestion derivation and is validated unchanged

#### Scenario: Metadata is blank

- **WHEN** any metadata value supplied as a flag is empty or consists entirely of whitespace
- **THEN** the command exits unsuccessfully and identifies the invalid field and flag
- **AND** it creates no files or replacement prompts

#### Scenario: Metadata includes format-sensitive characters

- **WHEN** accepted optional metadata includes quotes, backslashes, newlines, whitespace, or non-ASCII characters alongside a valid layer name
- **THEN** the created layer manifest is valid in the chosen format and decoding it recovers the original accepted component strings

#### Scenario: Uppercase name is supplied explicitly

- **WHEN** init receives `--name Shared-Config` or `-n Shared-Config`
- **THEN** it rejects the name with uppercase-specific correction without silently converting it to `shared-config`
- **AND** creates no file and opens no replacement prompt
- **AND** it omits unrelated naming rules when uppercase letters are the only failure

#### Scenario: Invalid guided name can be corrected

- **WHEN** a guided answer violates a name constraint, whether or not a suggestion exists
- **THEN** schema-derived prompt feedback explains the applicable correction without referring to flags
- **AND** the developer can edit the answer before any layer manifest is written

#### Scenario: Equivalent spellings produce the same file

- **WHEN** otherwise equivalent invocations supply `-n example -a "Example Author" -d "Shared setup" -f FORMAT` and their long-form equivalents in isolated supported directories
- **AND** `FORMAT` is any of `yaml`, `yml`, `toml`, `json`, or `jsonc`
- **THEN** both invocations create the same fixed filename and identical layer manifest bytes
- **AND** the generated field order and omission rules remain unchanged

#### Scenario: Short author satisfies contact requirements

- **WHEN** init receives `-n example -a "Example Author" --author-email author@example.com --author-url https://example.com`
- **AND** all other initialisation conditions are satisfied
- **THEN** it records the author name and both contacts using the existing author object representation without prompts
- **AND** `-a` also retains the existing shorthand interpretation, equal-contact deduplication, and differing-contact rejection rules

#### Scenario: Mix short and long spellings for different options

- **WHEN** init receives `-n example --author "Example Author" -d "Shared setup" --format toml`
- **AND** all other initialisation conditions are satisfied
- **THEN** it produces the same result as the equivalent all-long invocation

#### Scenario: Invalid short input does not change error handling

- **WHEN** a short input option lacks its required value, `-f` supplies an unsupported format, or a short metadata value fails the maintained schema
- **THEN** init reports the corresponding parser or content failure through the existing diagnostic path without prompts or writes
- **AND** content diagnostics continue to identify the canonical long flag

### Requirement: Derive a conservative directory-name suggestion

Init MUST derive a directory-name suggestion only from the current directory's
native final path component, decoded without replacement characters. The complete
path, parent directory names, author identities and project names MUST NOT become
fallback names. A missing component or unusable encoding MUST mean no suggestion.

Before lowercase and separator conversion, init MUST remove supported Latin accents
where canonical Unicode decomposition yields an ASCII Latin letter and attached
accent marks. Equivalent supported precomposed letters and decomposed accent
spellings MUST produce the same candidate.
Supported accents MUST be combining marks that maintained Unicode composition data
can combine with an ASCII Latin letter. A supported precomposed letter MUST
canonically decompose to an ASCII letter and one or more supported accents and
canonically recompose to that original character. An original combining mark MUST
be attached to an ASCII or supported precomposed Latin letter, possibly through
other supported accents, and MUST decompose entirely into supported accents.
Digits, dots, spaces, underscores and hyphens MUST break that attachment.
Original-character and attachment evidence MUST be retained; whole-string
canonical decomposition followed by blanket mark removal MUST NOT be used.
It MUST NOT remove standalone combining marks, discard unsupported letters or
symbols, use compatibility decomposition for character substitutions, or
transliterate arbitrary scripts.

After that step, supported transformation input MUST contain only ASCII letters,
digits, dots, underscores, hyphens and ordinary ASCII spaces. Any remaining
unsupported character MUST mean no suggestion for the entire component, not
deletion of that character to salvage a partial name. Init MUST remove surrounding
ordinary spaces, lowercase ASCII letters, and replace each consecutive run of
underscores and ordinary spaces with one hyphen. Existing dots, hyphens and digits
MUST otherwise remain unchanged. It MUST NOT split CamelCase, perform broader
transliteration, remove other characters, strip forbidden prefixes, truncate to a
limit, invent a name or infer a scope.

A candidate MUST contain at least one ASCII letter or digit to be offered as a
useful suggestion and MUST pass the maintained schema's complete layer-name
validation. Unsupported input or candidate content failure MUST yield no
suggestion, not an operation failure on the guided route. Internal schema
preparation failures MUST remain errors. These usefulness rules MUST NOT restrict
the validity of explicit layer names or replace schema-backed content validation.

The same deterministic candidate MUST be used in guided and flag-only routes
when no explicit name is supplied. Suggestion derivation MUST NOT rename the
directory, perform author discovery or network access, or write files.

#### Scenario: Reported uppercase directory with digits

- **WHEN** init runs in `/Users/Leyton/Developer/Personal/hydragen-tests/HT001` without an explicit name
- **THEN** the candidate is `ht001`, retaining the digits and excluding every parent-path component
- **AND** guided init offers it as an editable default rather than failing before Name

#### Scenario: Separators become hyphens

- **WHEN** directory names are `My_Project`, `My Project`, or ` My__ Project `
- **THEN** each supplies the candidate `my-project`
- **AND** a separately supplied valid `--name my_project` is preserved as `my_project`

#### Scenario: Numeric and already suitable directory names

- **WHEN** directory names are `123`, `ht001`, `my--project`, or `my.project`
- **THEN** they supply those exact strings as candidates if schema-valid
- **AND** digits do not cause rejection or removal

#### Scenario: Uncertain transformation is omitted

- **WHEN** a directory has no final component, invalid UTF-8, remaining unsupported text such as `東京-project` or `straße`, control characters, unsupported punctuation, only separators, or a transformed result that fails schema validation such as `.hidden` or an overlong name
- **THEN** no suggestion is offered
- **AND** init neither guesses a replacement nor treats the missing suggestion as a guided-init failure

#### Scenario: Straightforward Latin accents are removed

- **WHEN** directory names are `Café`, `Crème_Brûlée`, or `São Paulo`
- **THEN** they supply `cafe`, `creme-brulee`, or `sao-paulo` respectively
- **AND** those candidates are still validated through the maintained schema
- **AND** the directory spelling is unchanged

#### Scenario: Canonically equivalent accent spellings agree

- **WHEN** a directory component spells `café` using either precomposed `é` or `e` followed by a combining acute accent
- **THEN** both spellings supply `cafe`
- **AND** standalone combining marks or unsupported characters do not disappear to manufacture an otherwise usable name

#### Scenario: Accent removal remains suggestion-only

- **WHEN** `café` is supplied explicitly through `--name` or typed into Name
- **THEN** the maintained schema validates that exact value without accent removal
- **AND** directory suggestion conversion does not change explicit-input acceptance or stored spelling

#### Scenario: Original characters and accent attachment bound conversion

- **WHEN** a component contains a standalone accent, an accent after a digit or separator, a variation selector, an enclosing/keycap mark, an unrelated script mark, a compatibility letter/ligature, or original Kelvin (`K`) or Angstrom (`Å`) signs
- **THEN** the entire component supplies no suggestion rather than deleting or substituting that character
- **AND** supported multi-accent letters such as `ǜ` and their decomposed letter-and-accent spellings still supply the same ASCII candidate

#### Scenario: Automation uses the same candidate

- **WHEN** `hydragen init --format json` runs in `HT001` or `My_Project`
- **THEN** it uses `ht001` or `my-project` respectively without any question or author discovery
- **AND** it writes only after the existing target and complete-candidate checks succeed

#### Scenario: Explicit name bypasses unusable directory spelling

- **WHEN** a schema-valid name is explicitly supplied in a directory with no usable suggestion
- **THEN** init validates and uses that explicit value unchanged without attempting to repair the directory name

### Requirement: Write a minimal readable layer manifest in the selected format

A successful initialisation MUST write a UTF-8 layer manifest in the selected
format, ending in a newline. YAML and YML MUST use a readable YAML mapping with
a nested mapping for author. TOML MUST use readable top-level key/value entries
with quoted strings and a root inline table for author, without a `[layer]` wrapper.
JSON and JSONC MUST use two-space indented JSON with a nested author object. JSONC
output MUST NOT require generated comments or a header. The object/mapping MUST
contain `name`, plus `author` and `description` only when supplied. Author MUST
use the object form even when only its name is supplied, without asking which
representation to write. Its only generated fields MUST be `name` and supplied
`email` and `url`. Init MUST NOT add a version, schema address, dependency field,
format field, or other properties.

The emitted root fields MUST appear in `name`, `author`, `description` order,
skipping omitted optional fields, in every supported format. Generated author
fields MUST use `name`, `email`, `url` order, skipping omissions. Input flag order
MUST NOT change those output orders. These output guarantees MUST NOT make other
field orders invalid when reading existing layer manifests.

Serialisation MUST preserve accepted component strings, including values that
would otherwise be interpreted as YAML booleans, numbers, or nulls. Serialisation
and complete metadata validation MUST finish before opening the output file.

#### Scenario: Inspect a newly created layer manifest

- **WHEN** initialisation succeeds in any supported format
- **THEN** its fixed filename matches the selected extension and its content is readable in that format with a final newline
- **AND** its only root properties are name and any author or description supplied by the developer
- **AND** those properties appear in name, author, description order with absent fields skipped
- **AND** a supplied author is an object with its supplied known fields in name, email, url order

#### Scenario: A string resembles a YAML typed scalar

- **WHEN** accepted metadata is a string such as `true`, `123`, `null`, or `2026-10-16`
- **THEN** generated YAML uses appropriate quoting or escaping to preserve the original string when decoded, including within author

#### Scenario: Minimal TOML output preserves string metadata

- **WHEN** init successfully creates a TOML layer manifest with quotes, backslashes, newlines, or date-like text in accepted metadata
- **THEN** `layer.toml` quotes or escapes the strings appropriately, using a root inline table for author, and decoding recovers the exact accepted values
- **AND** description remains a root string, omitted optional fields remain absent, and no `[layer]` wrapper or starter comments are generated

#### Scenario: Input order does not dictate generated field order

- **WHEN** flag-only init supplies description before author and name, or guided init supplies equivalent metadata
- **THEN** both routes emit name, author, description in that order for the selected format
- **AND** supplying only name and description emits those two fields in that order without adding author

### Requirement: Use the current directory with a repository-location guard

Initialisation MUST target the current directory, without redirecting to an
ancestor or creating another directory. For conventional Git layouts, it MUST
find the nearest `.git` directory or file in the current directory or its
ancestors. It MUST permit initialisation when that entry is in the current
directory or no such entry exists. It MUST reject initialisation when that entry
exists only in an ancestor, identifying the repository root. Unexpected errors
checking those entries MUST cause failure without writing a layer manifest.

This guard covers ordinary Git working trees and layouts using a `.git` file;
it is not validation of Git internals. Bare repositories and layouts selected
only through Git environment variables are outside this increment's supported
layout.

#### Scenario: Initialise before creating a Git repository

- **WHEN** the current directory and its ancestors contain no `.git` directory or file
- **AND** all other initialisation conditions are satisfied
- **THEN** initialisation creates the layer manifest in the current directory without creating a Git repository

#### Scenario: Initialise at an existing repository root

- **WHEN** the current directory contains a `.git` directory
- **AND** all other initialisation conditions are satisfied
- **THEN** initialisation creates the layer manifest in that directory

#### Scenario: Initialise at a Git worktree root

- **WHEN** the current directory contains a `.git` file
- **AND** all other initialisation conditions are satisfied
- **THEN** initialisation creates the layer manifest without modifying the `.git` file

#### Scenario: Refuse a nested repository location

- **WHEN** the nearest `.git` directory or file is in an ancestor of the current directory
- **THEN** initialisation fails with guidance identifying the repository root
- **AND** it creates no layer manifest in either directory

#### Scenario: Repository-location checks fail

- **WHEN** checking a possible `.git` entry fails for a reason other than the entry being absent
- **THEN** initialisation reports the filesystem failure and creates no files

### Requirement: Preserve existing layer manifests and project files

At its initial target check, init MUST reject an occupied path at any supported
layer manifest filename, regardless of the requested output format or content validity.
This includes regular files, directories, and symlinks, including dangling
symlinks. The command MUST NOT read, validate, repair, merge, rename, or replace an
existing layer manifest. An initial duplicate discovery MUST be reported according to
the layer manifest warning policy before refusal.

Creation MUST remain exclusive for the exact chosen output path, including if an
entry appears after the initial check. The initial check MUST NOT reserve the
directory or create a lock. A different supported filename appearing after that
check MUST NOT by itself prevent creation or turn a successful write into an
error. Init MUST NOT repeat an all-format refusal check at the final write.
A successful invocation MUST create only its selected layer manifest and MUST leave
all pre-existing project files unchanged.

When an entry occupies the layer manifest path, the CLI diagnostic MUST name its
actual filename and identify the current directory as its location, without
repeating the absolute directory path. Its headline MUST read `This directory
already has a layer manifest (layer.<extension>).`, substituting the occupied
filename even when another format was requested. One supporting line MUST read
`Initialisation creates a new layer manifest; it won’t overwrite an existing one.`
The refusal MUST contain only these two lines, without separate generic inspection,
different-directory, or no-files-changed advice. Initialisation MUST still leave
existing entries unchanged. Naming the entry's layer manifest role MUST NOT imply
that its contents were read or validated; the same refusal applies to malformed
files, directories, and symlinks. It MUST NOT recommend blind deletion, offer
force/overwrite confirmation, or suggest an unimplemented command. Other errors
and the library's diagnostic path context MUST remain unchanged.

#### Scenario: A layer manifest already exists

- **WHEN** any supported layer manifest path is occupied when init performs its initial check, whether its contents are valid or not
- **THEN** initialisation fails with a two-line refusal identifying the existing layer manifest and its filename and explaining that init creates rather than overwrites a layer manifest, even if another format was requested
- **AND** the existing entry and bytes remain unchanged

#### Scenario: A directory or symlink occupies a layer manifest path

- **WHEN** a directory or symlink, including a dangling symlink, occupies any supported layer manifest path at the initial check
- **THEN** initialisation fails without replacing the entry or changing a symlink target
- **AND** its diagnostic names the occupied filename and current directory with guidance accurate for an arbitrary entry, without assuming valid layer manifest contents

#### Scenario: Repeat initialisation

- **WHEN** initialisation is run again in a directory where it previously succeeded
- **THEN** the second invocation fails without changing the layer manifest or other files, even if it requests a different format
- **AND** it explains that initialisation creates rather than overwrites a layer manifest, without offering replacement or appending generic recovery advice

#### Scenario: Preserve an existing project

- **WHEN** initialisation succeeds in a directory containing source files, configuration, and Git metadata
- **THEN** all pre-existing files remain unchanged
- **AND** no workspace, contribution files, Git metadata, lock files, or other project files are created

#### Scenario: Another process creates the exact target first

- **WHEN** another process creates an entry at the chosen layer manifest path before init opens its output
- **THEN** initialisation fails rather than overwriting that entry
- **AND** it does not retry with another format
- **AND** it gives the same two-line refusal without claiming that the other process made no changes

#### Scenario: Another format appears after the initial check

- **WHEN** init's initial check finds no occupied supported layer manifest paths
- **AND** a different supported layer manifest filename appears before the final write
- **AND** exclusive creation and writing of the chosen target otherwise succeed
- **THEN** initialisation succeeds without deleting or modifying either layer manifest
- **AND** its final observation reports duplicates if both paths are then observed

### Requirement: Provide predictable command outcomes and help

Successful initialisation MUST exit with status zero after writing completes and
report exactly one success message: `Layer initialised, layer manifest created at:
layer.<extension>`, using the actual created layer manifest filename without
repeating the absolute directory. Guided init MUST report completion through its cliclack
session on standard error, with no separate success/path line on standard output.
Flag-only init MUST report its result on standard output without a session header
or prompt frame. Prompts, warnings, and errors MUST use standard error.

Operational terminal feedback MUST use a green checkmark (`✓`) for success,
a yellow triangle (`▲`) with `Warning:` for warnings, and a red cross (`✕`) with
`Error:` for failures where styling is enabled. The success filename MUST be bold.
Only diagnostic headlines MUST receive severity colouring; supporting details
and recovery guidance MUST remain readable in the normal foreground.

Output styling MUST be independent of input mode. Flag-only output to an eligible
terminal MUST use compact styled feedback without starting guided input.
Decorative statuses MUST require all standard streams to be terminals, CI to be
disabled, and `TERM` not to be `dumb`. A non-empty `NO_COLOR` or `CLICOLOR=0`
MUST disable decorative status styling even if colour is forced. A global
`--non-interactive` flag MUST disable questions without independently disabling
otherwise eligible compact styling.
Captured and unattended output MUST retain the same meaning as plain text,
without ANSI decoration, status icons, banners, prompts, or spinners even when a
forced-colour environment variable is supplied. Colour-disabled preferences MUST
be respected without enabling or disabling questions. Existing layer manifest and
filesystem error details MUST NOT be discarded to simplify the presentation.

Usage, validation, location, input, cancellation, and create/write failures MUST
exit with a nonzero status and actionable diagnostics on standard error, without
claiming success. A duplicate warning alone MUST NOT cause failure. Top-level and
init help and version output MUST remain available without writing project files,
requiring metadata, discovering layer manifests, or opening a prompt session.

Root and init help MUST adapt ordinary explanatory prose and option descriptions
to the detected terminal width, using word-boundary wrapping and readable
continuation hierarchy rather than depending on terminal autowrap. Init option
descriptions MUST start on a following line so their hierarchy remains clear at
the representative 40-, 80-, and 100-column review widths. Help MUST remain plain
and preserve all meaningful usage, defaults, input-route rules, and examples.
Examples MUST retain argument boundaries and quoting so they can be copied as
valid shell commands, with deliberate continuations when needed. A token too
long to fit without splitting MUST remain intact rather than be truncated or
changed. The review widths MUST NOT be treated as a general minimum-width promise.

Help MUST cap normal wrapping at 100 columns while respecting narrower detected
widths. When terminal width cannot be determined, help MUST use a 100-column
fallback layout, without asking questions or opening another terminal. Width
adaptation MUST NOT alter the command's meaning, exit behaviour, or output channel.

#### Scenario: Request help

- **WHEN** a developer runs `hydragen --help` or `hydragen init --help`
- **THEN** the command exits successfully and displays relevant usage
- **AND** it creates no project files, discovers no layer manifests, and opens no prompts
- **AND** init help explains the directory-name default, optional metadata, format choices, YAML default, and the non-interactive override
- **AND** it explains that any input flag, including format alone, selects flag-only input without follow-up questions
- **AND** it includes interactive and flag-based examples

#### Scenario: A filesystem write fails

- **WHEN** creating or writing the layer manifest fails
- **THEN** the command exits unsuccessfully and reports the affected path and failure
- **AND** it does not print a success message
- **AND** it does not alter pre-existing project files

#### Scenario: Non-interactive terminal output

- **WHEN** valid flag-only init runs with its result attached to an eligible terminal
- **THEN** stdout contains one green-check success naming the created layer manifest file
- **AND** there is no branded opening, prompt, or session frame
- **AND** warnings and errors use compact styled stderr diagnostics without changing their meaning or exit-status rules

#### Scenario: Captured or unattended output

- **WHEN** init runs in CI or emits output to a non-terminal stream
- **THEN** the affected output remains plain text even under forced-colour settings
- **AND** flag-only success names the created layer manifest on stdout while diagnostics use stderr
- **AND** there are no status icons, prompts, branded openings, or terminal-control sequences

#### Scenario: Interactive output

- **WHEN** init collects answers in an interactive terminal and successfully creates the layer manifest
- **THEN** cliclack renders the session and single success message on stderr
- **AND** the success names the created layer manifest filename rather than the absolute directory
- **AND** stdout has no duplicate success or layer-manifest-path result

#### Scenario: Every selected format identifies the file actually created

- **WHEN** successful init uses any supported layer manifest format
- **THEN** the success message names that format's actual fixed layer manifest filename
- **AND** it neither hardcodes layer.yaml for other formats nor echoes an absolute directory

#### Scenario: Colour-disabled feedback

- **WHEN** the developer disables colour for otherwise eligible terminal output
- **THEN** feedback remains understandable without coloured text
- **AND** input-route selection, output streams, status meanings, and filesystem outcomes remain unchanged

#### Scenario: Mixed terminal and redirected streams

- **WHEN** any standard stream is redirected while another remains a terminal
- **THEN** compact status output on both output streams is plain even if colour is forced
- **AND** no questions or branded opening appear

#### Scenario: Explicit disable wins over forced colour

- **WHEN** an otherwise eligible terminal invocation sets non-empty NO_COLOR or CLICOLOR=0 together with forced colour
- **THEN** its status output has no decorative styling or status icons
- **AND** its input-route and stream choices are unaffected

#### Scenario: Request version

- **WHEN** a developer runs `hydragen --version`
- **THEN** it exits successfully with version information and no layer manifest discovery, prompts, or project-file changes

#### Scenario: Help at representative terminal widths

- **WHEN** root or init help is requested with `-h` or `--help` at detected widths of 40, 80, or 100 columns
- **THEN** ordinary prose and descriptions wrap at word boundaries with readable hierarchy, preserving all content
- **AND** init descriptions follow their option names on subsequent lines
- **AND** deliberate example continuations retain valid shell argument boundaries and quoting
- **AND** output is plain stdout, status is zero, and no prompts or files are created

#### Scenario: Captured help without a detectable width

- **WHEN** help is captured and no terminal width can be determined
- **THEN** it uses the 100-column fallback layout and preserves the same usage information
- **AND** it does not read answers or open another terminal and remains plain stdout with status zero

#### Scenario: A help token exceeds the available width

- **WHEN** a help token cannot fit at the reviewed width without splitting
- **THEN** the full token is preserved even if it exceeds that width
- **AND** surrounding prose still wraps normally without treating an entire long description as an unbreakable token

### Requirement: Initialisation works without external runtime services

Initialisation MUST NOT require network access, AI services, the Git executable,
or an external schema validator.

Only an eligible guided invocation MAY run optional read-only Git configuration
queries and local repository-context inspection for author suggestions, and
optional read-only GitHub requests through
`gh`'s existing authentication, within the sources, startup checks, deadlines,
cancellation and cleanup rules defined by the CLI interaction specification.
Local Git lookup MUST remain local; remote requests MUST be limited to that
optional GitHub source. Unavailable tools, credentials, connectivity or usable
results MUST NOT prevent initialisation, require authentication, or produce a
discovery warning. Other available names and optional author entry/omission MUST
remain usable. Flag-only execution and early-exit paths defined by the CLI
interaction specification MUST NOT perform author discovery, including Git
commands, `gh` availability/authentication probes, or GitHub requests.

Init MUST NOT run Git commands outside those permitted discovery reads, initialise
Git, open a Git transport, or modify a repository's history, configuration, or
staging area. It MUST NOT execute project configuration,
package managers or build tools to discover authors, initiate authentication,
request additional permissions, or switch GitHub accounts. Optional discovery
MUST NOT become an initialisation prerequisite.

#### Scenario: Run in an offline non-interactive environment

- **WHEN** valid initialisation is run without terminal input, network access, AI services, or a Git executable
- **AND** all filesystem and location conditions are satisfied
- **THEN** it succeeds using the same command-line interface and layer manifest format

#### Scenario: Guided init can suggest a local Git author while offline

- **WHEN** eligible guided init has a usable local Git author setting but no network access
- **THEN** optional author discovery can offer that name through read-only local Git configuration queries
- **AND** init does not initialise Git, change repository history/configuration/staging, or execute project tools
- **AND** GitHub unavailability does not prevent choosing, entering, or omitting author and completing init

#### Scenario: Guided init works without Git or GitHub access

- **WHEN** eligible guided init runs without Git or usable authenticated GitHub access
- **THEN** discovery silently retains other available names or opens the shared empty optional Author input when none exist
- **AND** the developer can enter or omit author and complete init without authentication questions, Git initialisation, or project-tool execution

### Requirement: Select a supported initialisation format

Init MUST accept `--format` with exactly the lowercase values `yaml`, `yml`,
`toml`, `json`, and `jsonc`, corresponding to the fixed supported filenames. Flag-only
execution MUST default omitted format to `yaml`. Guided execution MUST offer the
same default in its final selector. Format MUST NOT become layer manifest metadata or
allow arbitrary paths, basenames, or extensions. A format flag MUST select only
the newly created file's format, not override precedence for existing layer manifests.

#### Scenario: Default output format

- **WHEN** init runs flag-only without an explicit format and all other conditions are satisfied
- **THEN** it creates `layer.yaml` containing YAML

#### Scenario: Explicit output format

- **WHEN** init receives any supported format flag and all other conditions are satisfied
- **THEN** it creates the matching fixed filename with content in that format and no other layer manifest

#### Scenario: TOML-only flag invocation

- **WHEN** init receives `--format toml` without metadata flags and all other initialisation conditions are satisfied
- **THEN** it creates `layer.toml` using the directory-name default, without questions
- **AND** author and description are omitted

#### Scenario: Invalid or missing format value

- **WHEN** `--format` has no value or has an unsupported value
- **THEN** clap reports a usage error without questions, writes, or layer manifest discovery

### Requirement: Observe duplicate layer manifests after successful creation

After a successful layer manifest write, init MUST make a best-effort read-only
observation of the supported paths. If multiple paths are observed, it MUST attempt
to emit one duplicate warning identifying the current selection according to layer
manifest priority and MUST still report success for the file actually created.
The warning MUST NOT claim to prove another process ran. Init MUST NOT roll back,
delete, or rewrite either layer manifest or create a lock to prevent this situation.

If the final observation cannot complete, init MUST attempt to warn that the layer
manifest was created but duplicate checking failed, without changing creation's
successful status. Completion write/flush errors returned by the established
fallible reporting path MUST retain reporting-error semantics, including nonzero
exit and an attempted diagnostic identifying completed creation rather than
claiming no files changed. Warning/error diagnostic delivery MUST retain existing
best-effort handling without new propagation or status changes; failure to deliver
the warning MUST NOT change completed-write status. Successful output calls do not
guarantee receipt. The observation MUST NOT promise detection of files created
after it ran.

#### Scenario: Created file is not the highest-priority layer manifest

- **WHEN** init creates `layer.json` after an initially empty check and its final observation also finds `layer.yaml`
- **THEN** it attempts a warning that `layer.yaml` takes priority
- **AND** it exits successfully and reports that it created `layer.json` when the established fallible completion path returns no write/flush error
- **AND** both layer manifests remain unchanged by the observation

#### Scenario: Final observation fails

- **WHEN** the selected layer manifest is successfully created and written but final duplicate checking encounters an inspection error
- **THEN** init attempts the best-effort warning and reports the created path with successful status when the established fallible completion path returns no write/flush error
- **AND** it does not report cancellation, remove the file, or claim no files changed

#### Scenario: Concurrent initialisation selects different formats

- **WHEN** two init operations both initially observe no supported layer manifest paths and later create different supported filenames
- **THEN** both creations can succeed without locks or late all-format rejection
- **AND** each operation attempts a warning about whatever duplicates its own final observation sees

### Requirement: Interpret explicit author shorthand without inferring missing contacts

Custom Author text and `--author` MUST recognise full, unambiguous npm shorthand
with a name and `<email>`, `(URL)`, or both in that order. URL suffix detection
MUST require an explicit URI scheme. Recognised components MUST use their shared
schema definitions; invalid captured components MUST report their component
failure rather than silently become literal name text. Input not recognised as
shorthand MUST be treated as the literal author name and validated through the
name definition. Empty guided input MUST mean author omission; explicitly empty
flags MUST remain invalid. Parsed author objects MUST always have a valid name.

Interpretation MUST remove only recognised contact delimiters and the separating
whitespace immediately before the suffix, preserving name and contact payloads
without other normalisation. Name-only input MUST remain unchanged. Explicit
object names, Git/account name values, and selected discovery labels MUST NOT be
reinterpreted as shorthand. File loading MUST retain the original string/object
representation instead of applying init's input conversion.

`--author-email` and `--author-url` MUST supply explicit contacts without discovery.
If shorthand and a contact flag supply the same field, exact equal valid values
MUST be accepted once; differing values MUST fail before writes with both input
sources identified. Every explicit value MUST be validated before equality
deduplication. Init MUST NOT silently select an override or start questions.

#### Scenario: Name and email shorthand

- **WHEN** explicit Author input is `Alex <alex@example.com>`
- **THEN** init constructs name `Alex` and email `alex@example.com`
- **AND** guided init skips Author email and asks an empty optional Author URL input

#### Scenario: Name and URL shorthand

- **WHEN** explicit Author input is `Alex (https://alex.example)`
- **THEN** init constructs name `Alex` and URL `https://alex.example`
- **AND** guided init asks an empty optional Author email input and skips Author URL

#### Scenario: Complete shorthand

- **WHEN** explicit Author input is `Alex <alex@example.com> (https://alex.example)`
- **THEN** init constructs the three author fields and guided init goes directly to Description
- **AND** no author-representation question or duplicate contact prompt appears, while the final layer manifest format selector remains

#### Scenario: Literal custom name

- **WHEN** explicit Author input is `Example team` or `Alex (team)`
- **THEN** it becomes the literal name unchanged
- **AND** guided contact inputs have no suggestions or defaults

#### Scenario: A detected contact violates its schema

- **WHEN** recognised shorthand contains a schema-invalid email or URI
- **THEN** guided input receives useful component-specific retry feedback and flag-only input fails with `--author` context
- **AND** no file is written and the value does not silently become an accepted literal name

#### Scenario: Explicit contact flags agree or conflict

- **WHEN** `--author 'Alex <alex@example.com>'` is supplied with `--author-email alex@example.com`
- **THEN** init records that email once without prompts or discovery
- **AND** using a different or invalid explicit email fails before writing, identifying the relevant flags and cause

#### Scenario: Contact flag has no author

- **WHEN** a contact flag is supplied without `--author`
- **THEN** clap reports a usage failure before current-directory resolution, discovery, schema setup, prompts, or writes
- **AND** a directory-name default cannot substitute for the missing author name
