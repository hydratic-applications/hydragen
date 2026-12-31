<h1 align="center"><a name="hydragen"></a><img src="docs/assets/hydragen-wordmark.png" alt="Hydragen" width="400"></h1>

<p align="center">
  <a href="#hydragen"><img src="https://img.shields.io/badge/status-prototype-orange?style=for-the-badge" alt="Status: prototype" height="22"></a>
  <a href="https://rust-lang.org/"><img src="https://img.shields.io/badge/language-Rust-D34516?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="Language: Rust" height="22"></a>
  <a href="#build-and-run-locally"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fhydratic-applications%2Fhydragen%2Fmain%2FCargo.toml&amp;query=%24.package%5B%27rust-version%27%5D&amp;label=Minimum%20Rust&amp;style=for-the-badge&amp;color=D34516&amp;logo=rust&amp;logoColor=white" alt="Minimum supported Rust version on main" height="22"></a>
  <a href="https://deps.rs/repo/github/hydratic-applications/hydragen"><img src="https://deps.rs/repo/github/hydratic-applications/hydragen/status.svg?style=for-the-badge" alt="Dependency status" height="22"></a>
  <a href="https://app.codecov.io/gh/hydratic-applications/hydragen/tree/main"><img src="https://img.shields.io/codecov/c/github/hydratic-applications/hydragen/main?style=for-the-badge&amp;logo=codecov" alt="Code coverage on main" height="22"></a>
  <br>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=for-the-badge" alt="License: GPL-3.0-or-later" height="22"></a>
  <a href="https://github.com/hydratic-applications/hydragen"><img src="https://img.shields.io/badge/GitHub-hydratic--applications%2Fhydragen-blue?style=for-the-badge&amp;logo=github&amp;logoColor=white" alt="GitHub: hydratic-applications/hydragen" height="22"></a>
  <a href="https://github.com/hydratic-applications/hydragen/stargazers"><img src="https://img.shields.io/github/stars/hydratic-applications/hydragen?style=for-the-badge&amp;label=stars&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIyNCIgaGVpZ2h0PSIyNCIgdmlld0JveD0iMCAwIDI0IDI0IiBmaWxsPSJ3aGl0ZSIgc3Ryb2tlPSJ3aGl0ZSIgc3Ryb2tlLXdpZHRoPSIyIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiPjxwb2x5Z29uIHBvaW50cz0iMTIgMiAxNS4wOSA4LjI2IDIyIDkuMjcgMTcgMTQuMTQgMTguMTggMjEuMDIgMTIgMTcuNzcgNS44MiAyMS4wMiA3IDE0LjE0IDIgOS4yNyA4LjkxIDguMjYgMTIgMiIvPjwvc3ZnPg%3D%3D" alt="GitHub stars" height="22"></a>
  <!-- Sponsorship is temporarily disabled. Uncomment this badge to restore it.
  <a href="https://github.com/sponsors/hydratic-applications"><img src="https://img.shields.io/github/sponsors/hydratic-applications?style=for-the-badge&amp;label=sponsors&amp;color=EA4AAA&amp;logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIyNCIgaGVpZ2h0PSIyNCIgdmlld0JveD0iMCAwIDI0IDI0IiBmaWxsPSJ3aGl0ZSIgc3Ryb2tlPSJ3aGl0ZSIgc3Ryb2tlLXdpZHRoPSIyIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiPjxwYXRoIGQ9Ik0yMC44NCA0LjYxYTUuNSA1LjUgMCAwIDAtNy43OCAwTDEyIDUuNjdsLTEuMDYtMS4wNmE1LjUgNS41IDAgMCAwLTcuNzggNy43OGwxLjA2IDEuMDZMMTIgMjEuMjNsNy43OC03Ljc4IDEuMDYtMS4wNmE1LjUgNS41IDAgMCAwIDAtNy43OHoiLz48L3N2Zz4%3D" alt="GitHub sponsors" height="22"></a>
  -->
</p>

Hydragen is a development system for building distinct projects from shared code,
configuration, and project files. Its building block is a **layer**: a project or
reusable set of files that other layers can depend on. The goal is to keep shared
content connected to its sources while making project-specific changes clear.

**This is an initial prototype.** Use `hydragen init` to create a layer manifest
identifying a layer, and `hydragen add` to record verified local-path dependencies
and answers to their questions. `hydragen remove` stops selected direct
relationships and deletes saved answers only when ownership is proven. These
dependency commands change only the current layer manifest: they do not fetch,
copy or delete content, render
a workspace, capture contributions, or change Git. Publishing and registry access
are not implemented.

See [FOUNDATIONS.md](FOUNDATIONS.md) for the product goals and
[GLOSSARY.md](GLOSSARY.md) for the layer model's terminology.
The [name and icon](docs/brand.md) express the project's identity and guiding values.

## Build and run locally

The minimum supported Rust version (MSRV) is **1.89.0** for this checkout's locked
builds and tests. We recommend current stable Rust and Cargo, available through
[rustup](https://rustup.rs/); the minimum is not an exact toolchain pin. Running an
already-built CLI does not require Rust.

The MSRV shield reads `Cargo.toml` from `main`, not necessarily your checkout, and
updates after normal badge-cache refreshes. For local build requirements, use this
section and your checkout's [`Cargo.toml`](Cargo.toml).

From this repository's root:

```sh
cargo build --locked
```

To try the built command in a disposable directory without installing it:

```sh
HYDRAGEN="$PWD/target/debug/hydragen"
DEMO="$(mktemp -d)"
cd "$DEMO"
"$HYDRAGEN" init --name shared-agent-rules
```

Alternatively, install it from your checkout's root:

```sh
cargo install --path . --locked
```

Ensure Cargo's installation directory, usually `~/.cargo/bin`, is on your `PATH`.
The built CLI works offline and does not require an AI service. Init and add do
not require Git; repository badge commands require Git to confirm the working-tree
root.

## Initialise a layer

Run init in the directory that will be the layer's repository root. It can be an
existing Git repository or a directory where you intend to create one later;
Hydragen does not initialise Git. Inside an existing repository, run it at the
root, not in a subdirectory.

### Guided setup

In an interactive terminal:

```sh
hydragen init
```

The prompts ask for Name, optional Author, Author email, Author URL, and
Description, then Layer manifest format. Name offers a best-effort suggestion from
the current directory's name: for example, `HT001` → `ht001`, `My_Project` →
`my-project`, or `café` → `cafe`. Press Enter to accept it or type another name.
If no safe suggestion is available, Name starts empty and requires your answer.
Suggestions do not rename directories or come from project/account identities.

Author offers names directly declared in the directory's `package.json`,
`Cargo.toml`, and `pyproject.toml` first, whether they name individuals or teams.
In a Git repository, an organisation matching the `origin` fetch remote comes next,
before Git, GitHub profile, and system-account suggestions; other memberships come
last. With no declared author, the matching organisation is initially selected.
This uses only organisations already discovered on the selected GitHub host. If
the remote is missing, unsupported, ambiguous, or unmatched, the usual identity
ordering remains. Repository association suggests relevance, not verified authorship.
It is more specific to the project than the identity of whoever runs init, but
does not override an author the project already declares. All alternatives remain
available, and remote context does not supply author contact details. See the
[ranking rationale](openspec/changes/archive/2026-11-30-prefer-contextual-init-authors/design.md#prefer-explicit-attribution-before-inferred-context).

Identical names appear once, each with a short source summary such as
`(Git, GitHub, and local account)` or `(GitHub organisation and GitHub remote)`.
The text stays fixed as you move the selection, making the list easier to scan.
Summaries describe suggestion sources. Choose a name,
**Enter another author**, or **Skip**. Enter accepts the current selection; Skip
omits author and moves to Description. With no suggestions, or after choosing
Enter another author, an empty optional text prompt lets you type a name or press
Enter to omit author. GitHub organisation membership alone, without project
attribution or a matching repository remote, does not make a name the initial
selection.

After choosing an author name, each contact step offers associated suggestions,
custom entry, and Skip when suggestions exist, or an empty optional text input
otherwise. Equal names can have several contact choices, each displaying a short
source summary that stays fixed during navigation. Entering another author gives
no inferred contacts. You can also type npm shorthand, such as
`Alex <alex@example.com> (https://alex.example)`;
contact values supplied there skip their later prompts. Skipping Author skips
both contact steps. Empty optional text omits the field.

Suggestions are prepared while you answer Name. If they are not ready at Author,
a short wait shows progress before continuing with the available names; choices
do not change once displayed. Optional GitHub profile and organisation lookups may
make network requests through the GitHub CLI (`gh`), using only its existing
authentication. Hydragen never starts login or requests extra permissions. Lookup
failures are silent; init still works offline and without `gh`. Contact choices
freeze with names, so email and URL steps do not add lookup waits. GitHub email
suggestions use only public data available under existing permissions; unavailable
profile-email permission does not disable organisation suggestions. Local Git and
project declarations may contain private addresses. **Author contact details may
become public when you share the layer manifest.** Choose only information you
intend to include.

Press Enter in the empty Description prompt to omit it, or in the format selector
to accept YAML (`layer.yaml`). Escape or Ctrl-C cancels prompts or suggestion
waiting without creating a project file. Nothing is written until all answers,
including format, are complete.

Every suggestion and entered name must satisfy the
[layer-name rules](#the-layer-manifest). Names you type or supply with `--name`
are validated unchanged, not converted like directory-derived suggestions.

### Using flags

Supply any of `--name`, `--author`, `--author-email`, `--author-url`,
`--description`, or `--format` to run without questions. Omitted name uses the same
transformed directory-name suggestion as guided setup; if none is available,
supply a valid `--name`. Unsupplied author and description stay absent, and format
defaults to YAML. This route performs no author or contact discovery. `--author` accepts a
name or npm shorthand; contact flags require `--author`. If a contact flag and
shorthand supply the same field, their values must agree.

For shorter terminal commands, use `-n` for `--name`, `-a` for `--author`, `-d`
for `--description`, and `-f` for `--format`. These work identically to the long
forms and can be mixed with them. Contact flags and `--non-interactive` have no
short forms.

```sh
hydragen init --name shared-agent-rules \
  --author "Example team" \
  --description "Coding-agent instructions shared across our projects."
```

With this checkout's development version (0.1.0), this creates `layer.yaml`:

```yaml
name: shared-agent-rules
author:
  name: Example team
description: Coding-agent instructions shared across our projects.
hydragen: =0.1.0
```

Init generates `hydragen` automatically, with no extra prompt or flag:
exact for 0.x or prerelease builds, or from the running final stable release to
the next major, exclusive. This is a conservative support declaration, not a
discovered oldest working version. See [layer compatibility](docs/layer-compatibility.md)
for syntax and maintenance.

To choose another format in a fresh directory, use `--format` with `yaml`, `yml`,
`toml`, `json`, or `jsonc`. For example, `hydragen init --format toml` creates
`layer.toml` using the directory-name suggestion, without asking questions.

### Scripts and CI

Use `--non-interactive` to explicitly disable prompts:

```sh
hydragen init --non-interactive
```

Without input flags, this uses the same transformed directory-name suggestion and
YAML format, omitting author and description. If no suggestion is available, it
fails with guidance to supply `--name`, without writing a file.
Prompts are also disabled in CI or when any standard stream is not a terminal.
These modes perform no author discovery, and init does not read piped answers.

Init confirms the created layer manifest filename once. Guided feedback uses
standard error; flag-only success uses standard output.

## Add local dependencies

Suppose `my-project`, `shared-agent-rules`, and `shared-config` are sibling
directories, each already initialised as a layer. From `my-project`, run:

```sh
hydragen add ../shared-agent-rules ../shared-config
```

For a layer manifest initially containing `name: my-project` and
`hydragen: =0.1.0`, the resulting `layer.yaml` is:

```yaml
name: my-project
hydragen: =0.1.0
dependencies:
  - ../shared-agent-rules
  - ../shared-config
```

Use explicit paths: `./shared-config`, `../shared-config`, or a native absolute
path, not a bare directory name. Path spelling is stored unchanged; directory
names can contain spaces or uppercase even though declared layer names cannot.

You can run add from a nested directory. It searches upward to the filesystem
root for the nearest directory with a supported layer manifest filename, crossing
Git boundaries if necessary. An invalid selection fails there rather than falling
back to a parent layer. **Relative source paths resolve from the selected layer
manifest's directory, not your current directory.** Running the example from
`my-project/src` therefore still selects the two siblings of `my-project`.

Before any update, add validates the current layer, all existing direct local
dependencies, and the whole requested batch, including each layer's declared
support for the running CLI. Each target directory must have its
own valid layer manifest; its parents are not searched.
Dependency names must be unique and cannot equal the current layer's name. Broken
existing dependencies or any batch error prevent all additions.

New references append in argument order without reordering existing entries.
Re-adding the same named local directory is harmless, even with a different path
spelling: the existing reference stays unchanged. A name claimed by a different
directory or an existing published dependency is a conflict, not an implicit
replacement. Repeated new sources are added only once.

A layer cannot depend on itself. Before adding a new local relationship, add also
checks whether the source already leads back to the destination through local
dependencies. For example, adding `layer-b` to `layer-a` is refused if `layer-b`
already depends on `layer-a`. A pre-existing cycle elsewhere in the source does
not itself reject the addition; this is not a full dependency-graph audit.
If missing or invalid local sources or a finite check limit prevent completion,
add reports that the check could not finish and makes no changes. Published
references are not followed offline. Re-adding an existing dependency does not
run this additional chain check.

Success names the destination layer and identifies requested dependencies by
their retained reference and local name, such as
`Added ../layer-a (layer-a) to layer-b.` The same labels appear in
`Added`, `Already present`, saved-answer results and guided question context.
An alias re-add shows the existing stored path, not the new argument spelling.
`Already present` means declared
before this invocation. Repeated sources with complete valid saved answers and
an already-canonical layer manifest produce a no-change result without rewriting
the file; saving missing answers for an existing dependency is a real update.
When references are added, the dependency result is sufficient; it does not
append a separate answer-saving summary. An answer-only update names only the
dependencies receiving new values, for example
`Saved answers for ../shared-buttons (shared-buttons) to my-project.`
Inline labels use `and` and an Oxford comma; counted outcome groups remain
vertical. Add always requires explicit source arguments and never uses the
network or changes Git.

### Answer a dependency's questions

A source layer can declare supported choices in its layer manifest. For example,
`shared-buttons/layer.yaml`:

```yaml
name: shared-buttons
hydragen: =0.1.0
questions:
  button_variant:
    prompt: Which button variant should this project use?
    choices: [primary, secondary]
```

Run `hydragen add ../shared-buttons` from `my-project`. After verifying the whole
batch, add asks missing questions through native terminal controls when all
standard streams are terminals, CI is disabled, and `--non-interactive` is absent.
It reuses valid saved answers and asks only about explicitly requested direct
layers, not their dependencies. Questions with finite choices use a selector;
simple types use text or confirmation, and complex values use strict JSON input.

For a consumer initially containing its name and `hydragen: =0.1.0`, choosing
`secondary` records both the reference and answer:

```yaml
name: my-project
hydragen: =0.1.0
dependencies:
  - ../shared-buttons
answers:
  "../shared-buttons":
    button_variant: secondary
```

The outer **answer key** is the exact stored path for a local dependency, or the
versionless name (including scope) for a published declaration. Saved answers,
inline JSON, and answer files use the same keys. Re-adding a local dependency
through a different path keeps its original reference and answer key.
**Breaking change:** older local name-keyed groups need manual conversion in both
saved and supplied answers. See [answer keys and migration](docs/layer-questions.md#answer-keys-and-declaration-association)
before using an existing setup; Hydragen does not migrate or merge groups.

Each question uses JSON Schema to describe valid values for one answer. `prompt`
and `choices` are the only aliases, for `title` and `enum`; canonical schemas work
too. Questions are required by default; put `optional: true` at an object
question's root to allow omission. Required answers cannot be empty strings.
At an optional text prompt, empty Enter skips; optional choice/boolean prompts
offer Skip, initially selected. Skips save no answer and may be offered again
when that source is explicitly re-added.

Provided values still need to satisfy the question schema: `false`, `0`, and
`null` are values, not skips. An optional JSON input or enum can intentionally
supply `""` if allowed. Text is not trimmed. `default` is descriptive only: it
never supplies or prefills an answer. Invalid saved answers, including optional
ones, fail; add does not replace them.

New answers stay in memory until collection is complete, then references and
answers are saved together through one atomic update. Escape or Ctrl-C cancels
the whole collection without saving either. A valid value must also fit the
destination format: TOML cannot store `null`, even nested, so add refuses rather
than converting or dropping it. Answers are recorded for future application;
they do not yet change dependency content.

### Supply answers without prompts

`--answers <VALUE>` is a **distinct, always prompt-free route**, accepting an
inline JSON object or a file containing that object:

```sh
hydragen add ../shared-buttons --answers answers.json
hydragen add ../shared-buttons --answers '{"../shared-buttons":{"button_variant":"secondary"}}'
```

Both forms use the same strict JSON map, without an `answers` wrapper:

```json
{"../shared-buttons": {"button_variant": "secondary"}}
```

Add validates supplied keys and values and combines them with valid saved answers.
The combined set must answer every required question on the requested layers;
missing optional answers are allowed. Unknown keys, invalid provided values,
missing required answers, or conflicts with saved values fail without questions
or writes; equal saved/supplied values are harmless. **Relative
answer-file paths use your invocation directory**, unlike relative source paths.
For a UTF-8 argument, a leading `{` after JSON whitespace (space, tab, carriage
return, or line feed) selects inline input; everything else is an unchanged
native file path. Use `./{filename}` or an absolute path for a literal
brace-prefixed filename. Invalid inline JSON never
falls back to reading a file or asking questions.
Without `--answers`, disabled interaction also fails if required saved answers
are missing; add does not read piped answers.

**Do not supply secrets.** Answers are stored unencrypted in the layer manifest
and may be shared or committed. There is no secret-input facility, and invalid
input diagnostics may include answer content. Quote inline JSON for your shell;
command arguments may appear in shell history and process lists. Files are
preferable for larger inputs because command arguments have size limits. See the
[layer-question reference](docs/layer-questions.md) for schema support, input
behaviour, and limits.

## Remove dependencies

Remove one or more direct dependencies by their declared names or exact stored
references:

```sh
hydragen remove shared-agent-rules
hydragen remove ../shared-config @team/rules@1.2.0
```

Remove never prompts or asks for confirmation. It deletes selected declarations.
Whole saved answer groups are deleted only when all their possible owners are
proven selected.
Legacy or uncertain answers stay unchanged. For example, removing `../layer-a`
silently retains an unmatched old `answers.layer-a` group rather than guessing
that it belongs to that path. Success comes before relevant post-write warnings;
preserved data alone does not warrant a warning. Re-adding does not restore
deleted answers.
Source directories, project and workspace files, and contributions are untouched;
removal does not check whether contributions still work without the dependency.

An exact stored reference takes priority over name lookup. Copy the reference
unchanged from `dependencies`: alternative path spellings and symlink aliases do
not match. All occurrences of an identical stored string are selected together
and reported once, even if that string is an invalid reference. Exact selection
and answer cleanup do not depend on reading sources, so missing or invalid
sources do not prevent this route. Published declarations can be removed offline.

Otherwise, selection uses declared names, not directory basenames. Name lookup
needs every direct local source's identity to rule out conflicting names—even
when the requested name is published. If any identity is unavailable or the name
is ambiguous, use exact stored references instead. Identical references form one
selection; different references sharing a name remain ambiguous. Any unsafe or
unknown selection rejects the whole batch without changing declarations, answers
or formatting. Unrelated metadata or question problems do not block a safely
proven removal. The current layer still needs a valid `hydragen` declaration
supporting this CLI; removal never inserts or repairs it. Required source-name
lookup also checks declared support, while an exact-reference removal does not
depend on source eligibility. Success does not certify remaining configuration.
Repeated selections within one invocation are removed once.

Results identify the unchanged entry from `dependencies`, whichever selector
you used. For local paths, an available declared name is supplementary:
`Removed ../layer-a (layer-a) from layer-b.` Remove reuses a name already read for
selection or makes a best-effort lookup of the selected local source for display.
If that lookup fails, the result uses the path alone, without an extra warning.
Published references keep their full stored version, without parentheses.

Like add, remove uses the nearest enclosing layer manifest. If that file cannot
be safely read or interpreted, it does not try another filename or an ancestor
layer. See the [answer cleanup reference](docs/layer-questions.md#removing-a-dependency-and-its-answers)
for detailed cleanup and retention rules. Results use the destination's valid
name, or its actual selected layer manifest path when no valid name is available.
Diagnostic filesystem paths default to the selected layer's root, not a nested
invocation directory, with base context or necessary absolute recovery paths
where needed. Stored references remain unchanged.

## Output and automation

Unguided add and all remove results use standard output; guided completion uses
standard error once, without a duplicate stdout result. For add, a formatting-only
update reports that the layer manifest was formatted; a repeat already in the
standard layout reports no changes. No-change results are informational and still
exit successfully.
Warnings and errors from all commands use standard error, and errors return a
nonzero exit status. Global
`--non-interactive` is accepted before or after each command; remove is always
prompt-free, with or without it.

When all standard streams are terminals and CI is disabled, the first output
starts with one blank line. Help shares the terminal styling controls below and
remains readable without colour; redirected output stays plain without the added
gap. Use `hydragen <COMMAND> --help` for command-specific guidance.

Terminal status messages use colour only when all standard streams are terminals,
CI is disabled, and `TERM` is not `dumb`. A nonempty `NO_COLOR` or `CLICOLOR=0`
disables styling; these controls and CI/redirection take precedence over forced
colour. `--non-interactive` disables questions, not otherwise eligible styling.

## The layer manifest

The layer manifest lives at the layer's repository root. It requires `name` and
`hydragen`, and can include optional `author`, `description`, an ordered `dependencies` list,
`questions` defining its own inputs, and `answers` grouped by declaration-derived
answer key. Every saved group must match a direct dependency declaration, and
declarations must derive unique keys; these checks need no source or network access.
An omitted or empty dependency list means the layer has no dependencies; omitted
or empty question/answer maps define no questions or recorded answers.

For easy scanning, the preferred field order is `$schema` (an optional editor or
validator schema reference), `name`, `author`, `description`, `hydragen`,
`dependencies`, `questions`, `answers`, then lexical extra keys, skipping absent
fields. This guides canonical output and examples, not validity: any otherwise
valid field order is accepted without ordering warnings. Successful writes format
the whole destination; TOML's value/table grouping governs physical placement.

`hydragen` declares supported **Hydragen CLI versions**, not the layer's own
version or its dependency versions. Operational commands reject missing, invalid,
or unmet declarations before questions or writes, without automatic repair or a
force/ignore route.
Use a declared supported CLI release, or review and test the layer before editing
its requirement. Compatible CLI updates do not change the field automatically.
Existing development layers need explicit author review; older binaries may ignore
the field and cannot be retroactively protected. See
[layer compatibility](docs/layer-compatibility.md) for the focused reference.

**Layer names must be lowercase.** Use lowercase ASCII letters, digits, `.`, `_`,
and `-`, optionally as `@scope/name`, with at most 214 characters in the complete
name. Unscoped names and scopes cannot start with `.` or `_`; the name after a
scope can. Whitespace, uppercase, and other characters are rejected, never silently
rewritten. These rules apply to init name flags, guided Name input, completed
directory-derived suggestions, and strict layer manifest loading. Remove can
preserve an invalid destination name without an unrelated warning; it does not
make that name valid. Existing invalid names need deliberate correction. A layer's
declared name is separate from its directory name and the fixed layer manifest filename.

Author accepts an object with a required non-blank `name` and optional `email` and
`url`, or a non-blank string, including npm shorthand. When author is supplied,
init always writes an object, even for a name-only author. Existing non-blank
author strings are accepted unchanged without parsing their contents. Object
contacts and contacts supplied to init use offline syntax checks, not ownership
or reachability checks. A URL must include a scheme, such as `https:` or `mailto:`.
Description remains a non-blank string. Omit unsupplied author and description
instead of empty strings or `null`; answer values follow their question schemas.
Older Hydragen binaries that support only string authors cannot read the object form.

Supported formats are **YAML** (`layer.yaml` or `layer.yml`), **TOML**
(`layer.toml`), **JSON** (`layer.json`), and **JSON with comments** (`layer.jsonc`).
The filename is fixed by the format, not by the layer's name.
The JSONC decoder limits nesting to 512 arrays/objects, counting the root object;
property names do not add depth. Content validation can impose tighter limits.

**YAML compatibility change:** Explicit type tags must resolve to standard YAML
identities. Replace former aliases such as `!str` and `!int` with `!!str` and
`!!int`; binary data remains unsupported. See the
[YAML migration reference](docs/yaml-layer-manifests.md), including custom tag handles.

If more than one layer manifest is present, the priority order is:

**`layer.yaml` > `layer.yml` > `layer.toml` > `layer.json` > `layer.jsonc`**

Hydragen warns about duplicates. Layer manifests are not merged, and an invalid
higher-priority layer manifest does not cause fallback to another file. Keep only
the layer manifest you intend to use.

Existing published declarations such as `shared-config@1.2.0` or
`@example/shared-config@1.2.0-beta.1+build.7` are accepted for offline syntax and
name checks only, not verified existence. They require complete, strict
[Semantic Versioning (SemVer) 2.0.0](https://semver.org/spec/v2.0.0.html) versions,
including optional prerelease and build identifiers; ranges, tags such as `latest`,
and implicit versions are not supported. Local paths have no version, and no
lockfile is generated. Adding published dependencies, publishing, and
registry-backed guided search/version selection are deferred. Future published
add must reject a different version of an already-declared layer, not overwrite
it; a separate explicit upgrade/version-change workflow has not been chosen.

There is no CLI read or validate command yet. For detailed content rules, see the
[layer manifest schema](schemas/layer-manifest.schema.json) and
[compatibility specification](openspec/changes/establish-layer-compatibility/specs/layer-compatibility/spec.md);
the [dependency declaration specification](openspec/specs/layer-manifest/spec.md)
covers reference rules.

## Existing files and failures

Init creates only the layer manifest and leaves other project files unchanged. It
refuses to run if any supported layer manifest filename is already occupied,
including by a directory or symlink. It never overwrites an existing entry; there
is no force option.

If a write fails, a partial new layer manifest may remain. Inspect the path
reported in the error before retrying.

Hydragen owns the layer manifest's presentation. Successful init/add/remove operations
use consistent, pretty formatting for the whole file in its chosen format,
preserving unrelated configuration values, answers and extra fields—not
hand-edited layout or comments. JSONC output uses pretty JSON, so its comments
are removed. A successful add also fixes formatting when the dependency is already
present; only an unchanged result already in the standard layout avoids rewriting
the file.

Add and remove update only the selected current layer manifest, which must be a
regular file, not a symlink. Dependency and answer-input files are read only.
Failed prerequisites or preservation checks, cancellation, help and version leave
files untouched. Add still requires full validity; remove can preserve unrelated
invalid values without reporting unrelated configuration findings. It still
requires safe selection, answer ownership and exact preservation.
Updates use a hidden staging file beside the layer manifest and atomic replacement,
preserving file permissions. Handled failures before replacement leave the original
intact; cleanup failures identify any staging file left behind. Replacement changes
only the selected path: other hard links still refer to the original file, and
already-open handles can keep reading it where the platform permits replacement
while it is open.

If completion reporting returns a write or flush error, the command exits
unsuccessfully and attempts an error message identifying the layer manifest as
already created, already updated, or unchanged for a no-op. Warning and error
message delivery on standard error is best effort; failed warning delivery does
not turn a completed write into a failure. A successful output call does not
guarantee receipt: the runtime can silently accept an unavailable standard stream.
Reporting failures do not undo completed file changes.

Abrupt termination can leave a hidden staging file. Atomic replacement does not
guarantee survival of every power failure or preserve all filesystem metadata.
There is no lock or concurrent-edit check: simultaneous writers can overwrite
each other's updates. Avoid editing the layer manifest concurrently with add or remove.
See the [canonical formatting design](openspec/changes/pretty-layer-manifest-updates/design.md)
and the [addition](openspec/specs/layer-dependency-addition/spec.md) and
[removal specifications](openspec/changes/validate-removal-prerequisites/specs/layer-dependency-removal/spec.md)
for the detailed contract; the formatting design supersedes the older source-layout
preservation rules.

## Help

```sh
hydragen --help
hydragen init --help
hydragen add --help
hydragen remove --help
hydragen --version
```

## Show supported Hydragen versions

A layer support badge displays the layer manifest's complete `hydragen`
declaration, such as `>=1.0.0 <2.0.0`. It describes the author's declared
support—not a release version, certification, or proof of tested compatibility.

For a **public YAML/YML, TOML, or JSON** layer manifest, a dynamic Shields badge
can read an explicitly chosen public source and branch. For **private repositories
and public JSONC**, use a stored-text Shields URL containing the declaration.
Viewing that image discloses the declaration, icon, and style to Shields, not
private source or credentials. Your GitHub login does not give Shields access to
private files.

**Illustrative downstream preview** (`>=1.0.0 <2.0.0`, not Hydragen project
status or a tested-support claim; remote rendering has not been verified):

[![Declared Hydragen support][illustrative-layer-support]](https://github.com/hydratic-applications/hydragen)

**Public YAML example:** replace `OWNER`, `REPO`, and `BRANCH` in the encoded
source URL, then verify that the exact `layer.yaml` is anonymously accessible.
This placeholder source is not an existing published layer. The image reads
its full `hydragen` value after publication and normal cache refreshes.

```markdown
[![Declared Hydragen support](https://img.shields.io/dynamic/yaml?url=https%3A%2F%2Fraw.githubusercontent.com%2FOWNER%2FREPO%2Frefs%2Fheads%2FBRANCH%2Flayer.yaml&query=%24.hydragen&label=Hydragen&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB3aWR0aD0iMTAyNCIgaGVpZ2h0PSIxMDI0IiB2aWV3Qm94PSIwIDAgMTAyNCAxMDI0IiBmaWxsPSJub25lIiB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciPgo8cGF0aCBkPSJNNzY4IDUxMkM5MDkuMzg1IDUxMiAxMDI0IDYyNi42MTUgMTAyNCA3NjhDMTAyNCA5MDkuMzg1IDkwOS4zODUgMTAyNCA3NjggMTAyNEM2MjYuNjE1IDEwMjQgNTEyIDkwOS4zODUgNTEyIDc2OEM1MTIgNzI2LjQ0IDUyMS45MDMgNjg3LjE5MiA1MzkuNDc5IDY1Mi40ODlMNzExLjQ5OSA4MjQuNTA5Qzc0Mi43NDEgODU1Ljc1IDc5My4zOTQgODU1Ljc1IDgyNC42MzYgODI0LjUwOUM4NTUuODc4IDc5My4yNjcgODU1Ljg3OCA3NDIuNjEzIDgyNC42MzYgNzExLjM3MUw2NTIuNjU4IDUzOS4zOTRDNjg3LjMyIDUyMS44NzEgNzI2LjUwNyA1MTIgNzY4IDUxMlpNNjUyLjY1OCA1MzkuMzk0QzYwMy45MzEgNTY0LjAyNyA1NjQuMTQ4IDYwMy43ODIgNTM5LjQ3OSA2NTIuNDg5TDM3MS41MSA0ODQuNTJDNDIwLjIxNyA0NTkuODUxIDQ1OS45NzIgNDIwLjA2OSA0ODQuNjA1IDM3MS4zNDFMNjUyLjY1OCA1MzkuMzk0Wk0yNTYgMEMzOTcuMzg1IDAgNTEyIDExNC42MTUgNTEyIDI1NkM1MTIgMjk3LjQ5MyA1MDIuMTI4IDMzNi42OCA0ODQuNjA1IDM3MS4zNDFMMzEyLjYzNSAxOTkuMzdDMjgxLjM5MyAxNjguMTI4IDIzMC43MzkgMTY4LjEyOCAxOTkuNDk3IDE5OS4zN0MxNjguMjU1IDIzMC42MTIgMTY4LjI1NSAyODEuMjY1IDE5OS40OTcgMzEyLjUwN0wzNzEuNTEgNDg0LjUyQzMzNi44MDcgNTAyLjA5NSAyOTcuNTYgNTEyIDI1NiA1MTJDMTE0LjYxNSA1MTIgMCAzOTcuMzg1IDAgMjU2QzAgMTE0LjYxNSAxMTQuNjE1IDAgMjU2IDBaIiBmaWxsPSIjMTVDOEVCIi8%2BCjwvc3ZnPgo%3D&color=20262e&labelColor=20262e&style=flat)](https://github.com/hydratic-applications/hydragen)
```

**Private/stored-text example:** this encodes the illustrative declaration
`>=1.0.0 <2.0.0`, not private source. Replace it with your layer's complete
declaration using the [guide's snippet helper](docs/badges.md#manual-markdown-setup).
Both examples embed the unchanged original icon and use the default `flat` style.

```markdown
[![Declared Hydragen support](https://img.shields.io/static/v1?message=%3E%3D1.0.0+%3C2.0.0&label=Hydragen&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB3aWR0aD0iMTAyNCIgaGVpZ2h0PSIxMDI0IiB2aWV3Qm94PSIwIDAgMTAyNCAxMDI0IiBmaWxsPSJub25lIiB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciPgo8cGF0aCBkPSJNNzY4IDUxMkM5MDkuMzg1IDUxMiAxMDI0IDYyNi42MTUgMTAyNCA3NjhDMTAyNCA5MDkuMzg1IDkwOS4zODUgMTAyNCA3NjggMTAyNEM2MjYuNjE1IDEwMjQgNTEyIDkwOS4zODUgNTEyIDc2OEM1MTIgNzI2LjQ0IDUyMS45MDMgNjg3LjE5MiA1MzkuNDc5IDY1Mi40ODlMNzExLjQ5OSA4MjQuNTA5Qzc0Mi43NDEgODU1Ljc1IDc5My4zOTQgODU1Ljc1IDgyNC42MzYgODI0LjUwOUM4NTUuODc4IDc5My4yNjcgODU1Ljg3OCA3NDIuNjEzIDgyNC42MzYgNzExLjM3MUw2NTIuNjU4IDUzOS4zOTRDNjg3LjMyIDUyMS44NzEgNzI2LjUwNyA1MTIgNzY4IDUxMlpNNjUyLjY1OCA1MzkuMzk0QzYwMy45MzEgNTY0LjAyNyA1NjQuMTQ4IDYwMy43ODIgNTM5LjQ3OSA2NTIuNDg5TDM3MS41MSA0ODQuNTJDNDIwLjIxNyA0NTkuODUxIDQ1OS45NzIgNDIwLjA2OSA0ODQuNjA1IDM3MS4zNDFMNjUyLjY1OCA1MzkuMzk0Wk0yNTYgMEMzOTcuMzg1IDAgNTEyIDExNC42MTUgNTEyIDI1NkM1MTIgMjk3LjQ5MyA1MDIuMTI4IDMzNi42OCA0ODQuNjA1IDM3MS4zNDFMMzEyLjYzNSAxOTkuMzdDMjgxLjM5MyAxNjguMTI4IDIzMC43MzkgMTY4LjEyOCAxOTkuNDk3IDE5OS4zN0MxNjguMjU1IDIzMC42MTIgMTY4LjI1NSAyODEuMjY1IDE5OS40OTcgMzEyLjUwN0wzNzEuNTEgNDg0LjUyQzMzNi44MDcgNTAyLjA5NSAyOTcuNTYgNTEyIDI1NiA1MTJDMTE0LjYxNSA1MTIgMCAzOTcuMzg1IDAgMjU2QzAgMTE0LjYxNSAxMTQuNjE1IDAgMjU2IDBaIiBmaWxsPSIjMTVDOEVCIi8%2BCjwvc3ZnPgo%3D&color=20262e&labelColor=20262e&style=flat)](https://github.com/hydratic-applications/hydragen)
```

[illustrative-layer-support]: https://img.shields.io/static/v1?message=%3E%3D1.0.0+%3C2.0.0&label=Hydragen&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB3aWR0aD0iMTAyNCIgaGVpZ2h0PSIxMDI0IiB2aWV3Qm94PSIwIDAgMTAyNCAxMDI0IiBmaWxsPSJub25lIiB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciPgo8cGF0aCBkPSJNNzY4IDUxMkM5MDkuMzg1IDUxMiAxMDI0IDYyNi42MTUgMTAyNCA3NjhDMTAyNCA5MDkuMzg1IDkwOS4zODUgMTAyNCA3NjggMTAyNEM2MjYuNjE1IDEwMjQgNTEyIDkwOS4zODUgNTEyIDc2OEM1MTIgNzI2LjQ0IDUyMS45MDMgNjg3LjE5MiA1MzkuNDc5IDY1Mi40ODlMNzExLjQ5OSA4MjQuNTA5Qzc0Mi43NDEgODU1Ljc1IDc5My4zOTQgODU1Ljc1IDgyNC42MzYgODI0LjUwOUM4NTUuODc4IDc5My4yNjcgODU1Ljg3OCA3NDIuNjEzIDgyNC42MzYgNzExLjM3MUw2NTIuNjU4IDUzOS4zOTRDNjg3LjMyIDUyMS44NzEgNzI2LjUwNyA1MTIgNzY4IDUxMlpNNjUyLjY1OCA1MzkuMzk0QzYwMy45MzEgNTY0LjAyNyA1NjQuMTQ4IDYwMy43ODIgNTM5LjQ3OSA2NTIuNDg5TDM3MS41MSA0ODQuNTJDNDIwLjIxNyA0NTkuODUxIDQ1OS45NzIgNDIwLjA2OSA0ODQuNjA1IDM3MS4zNDFMNjUyLjY1OCA1MzkuMzk0Wk0yNTYgMEMzOTcuMzg1IDAgNTEyIDExNC42MTUgNTEyIDI1NkM1MTIgMjk3LjQ5MyA1MDIuMTI4IDMzNi42OCA0ODQuNjA1IDM3MS4zNDFMMzEyLjYzNSAxOTkuMzdDMjgxLjM5MyAxNjguMTI4IDIzMC43MzkgMTY4LjEyOCAxOTkuNDk3IDE5OS4zN0MxNjguMjU1IDIzMC42MTIgMTY4LjI1NSAyODEuMjY1IDE5OS40OTcgMzEyLjUwN0wzNzEuNTEgNDg0LjUyQzMzNi44MDcgNTAyLjA5NSAyOTcuNTYgNTEyIDI1NiA1MTJDMTE0LjYxNSA1MTIgMCAzOTcuMzg1IDAgMjU2QzAgMTE0LjYxNSAxMTQuNjE1IDAgMjU2IDBaIiBmaWxsPSIjMTVDOEVCIi8%2BCjwvc3ZnPgo%3D&color=20262e&labelColor=20262e&style=flat

From the Git working-tree root containing the layer manifest:

```sh
hydragen repo check badge
hydragen repo refresh badge
```

These implemented commands maintain an **existing stored-text badge**. Check is
read-only; refresh updates only its declaration. Both are offline, prompt-free,
and leave the layer manifest unchanged. They fully validate layer manifest content
without requiring the reporting CLI version to satisfy its declaration.
Neither verifies remote rendering nor updates dynamic badges. Include declaration
and refreshed README changes together in your PR; there is no automatic
corrective commit.

**Automatic installation is not yet available.** `hydragen repo install badge`
fails before repository inspection or mutation. The installation frontends are
implemented and locally verified, but production installation, reusable consistency
CI, and optional required-check setup remain unavailable until genuine published
tooling and a public tagged workflow identity are established.
Do not rerun init to modify an existing layer.

See the [badge guide](docs/badges.md) for manual Markdown setup, all five formats
and native styles, privacy, and the installation/enforcement design.
`flat` is the default style; native `for-the-badge` uppercases declaration text,
which can obscure case-sensitive prerelease identifiers.

## Development

From the checkout's root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

Product requirements and design decisions live in [OpenSpec](openspec/); those
documents are not build or runtime inputs.

Before final 1.0.0, Hydragen has no obligation to preserve or migrate historical
development behaviour. From 1.0.0, stable patch/minor releases preserve supported
contracts; deliberate breaking changes require a reviewed major. See the
[versioning policy](docs/versioning.md) for the distinction between development
changes, runtime layer-version checks, and compatibility and publishing safeguards
needed before final 1.0.0. That release workflow remains pending. Pre-1.0 increments
require no assessment ledger or version bump.

CLI package and reusable badge-checker release preparation is documented in the
[manual release guide](docs/releasing.md); publication requires explicit approval.

CI separates **Testing** from coverage. Testing reports **Run tests on stable
Rust** and **Run tests on minimum supported Rust** independently on Linux, using
the minimum from `Cargo.toml` for the latter. A separate **Build and test on Windows
(stable and minimum Rust)** job builds and runs ordinary locked tests with both
compilers, using the same validated minimum. Its automated native process checks
do not replace manual real-console checks for mode restoration after completion,
timeout, Escape or Ctrl-C.

PRs use **Coverage**; pushes to `main` use **Coverage on main**. In either,
**Generate coverage report** retains one shared report even below
target. **Check total coverage** and **Check changed-line coverage** independently
require at least **90%**, using unrounded line counts. A PR with no changed measured
executable lines reports changed-line coverage as not applicable.
**Upload main coverage to Codecov** is present only in Coverage on main, sending
the same report on main pushes or manual runs of that workflow on `main`. It does
not appear as a skipped PR check. [Codecov](https://app.codecov.io/gh/hydratic-applications/hydragen/tree/main)
provides report browsing and the token-free `main` shield, not percentage gates.
The shield may be unavailable while report access is private.

To check the MSRV declaration, README guidance, and dynamic shield configuration
locally without network access, use Python 3.11 or newer:

```sh
python3 scripts/check_rust_version.py
python3 -m unittest discover -s tests/rust_version -v
```

With the [coverage tools installed](docs/coverage.md#local-coverage), generate a
report locally without uploading:

```sh
mkdir -p target/coverage
cargo +stable llvm-cov --locked --workspace --all-targets --lcov --output-path target/coverage/lcov.info
```

See [coverage setup and checks](docs/coverage.md) for helper tests, measurement
scope, fork behaviour, and troubleshooting.

## License

Hydragen is licensed under **GNU GPL version 3 or later** (`GPL-3.0-or-later`).

Copyright (C) 2026 Leyton Blackler

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program in [LICENSE](LICENSE). If not, see
<https://www.gnu.org/licenses/>.

Using Hydragen does not, by itself, require your independently authored projects
or layers to use the GPL. Third-party content retains its applicable terms;
see [third-party notices](THIRD_PARTY_NOTICES.md) for material included here.
