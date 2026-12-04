## Context

Hydragen uses clap to parse arguments in `src/main.rs`. At the start of this
change, init's name, author, description, and format options had long spellings only. Its
flag-only route is selected from the parsed option values, not by scanning the
original argument text. This lets short forms reuse the same execution path.

The user has agreed to four short forms and to retaining clap's default help and
version shortcuts. This increment refines the input-route decision under
[design question 9](../../../design-questions.md) and the CLI experience criteria
under question 10; it does not reopen other product questions.

The change supports the foundations' DX and efficiency values by reducing typing
without adding a new workflow or weakening readability in scripts. No new product
principle or term is introduced, so FOUNDATIONS.md and GLOSSARY.md need no change.

## Goals / Non-Goals

**Goals:**

- Provide `-n`/`--name`, `-a`/`--author`, `-d`/`--description`, and
  `-f`/`--format` on init.
- Make both spellings use identical parsing, validation, defaults, and writes.
- Keep short-flag invocations prompt-free and discovery-free.
- Make the shortcuts discoverable in help without crowding the README.

**Non-Goals:**

- Short forms for contact flags or `--non-interactive`.
- Verbosity, lowercase `-v`, or custom help/version handling.
- New options for add, global init input flags, custom argument preprocessing,
  validation grammars, or repeated-option precedence.
- Changes to guided prompts, colour controls, diagnostics composition, layer
  manifest content, or filesystem safety.

## Decisions

### Add four explicit short spellings to existing clap arguments

Use clap's `short = 'n'`, `short = 'a'`, `short = 'd'`, and `short = 'f'` on
the existing init fields. These are short spellings of the same argument, not
separate fields or values reconciled after parsing. Long and short options can be
mixed in one invocation.

The letters are easy to associate with the existing option names. Keep
`--author-email`, `--author-url`, and `--non-interactive` long-only: the contact
names make their purpose explicit, and the automation control benefits more from
readability than brevity.

Alternatives considered: keeping every option long-only misses the requested
convenience; assigning every option a letter creates more shortcuts to learn.
Custom argument rewriting would duplicate clap and risk changing error handling.

### Preserve the same input route and argument identity

Continue deriving flag-only execution from the existing parsed fields. In
particular, `-f toml` alone selects flag-only input, and `-n valid-name` bypasses
directory-name suggestion derivation. No short flag starts author preparation or
adds prompts to complete omitted data.

Because `-a` populates the existing author field, it satisfies contact flags'
existing `requires = "author"` relationship and uses the same literal-name/npm
shorthand interpreter. The schema remains the only content validator.

Keep clap's existing handling when an option is repeated through the same or
different spellings; do not add last-value-wins behaviour. Keep canonical long
flag names in schema/operational diagnostics rather than tracking the spelling
typed by the developer. Parser errors remain clap-derived and use the shared
diagnostic presentation.

An alternative route selected by raw short-flag text would duplicate existing
logic and could diverge for attached values or mixed spellings.

### Retain clap help/version defaults and generated help

Do not modify clap's automatic help or the existing version setting. Root
`-h`/`--help` and `-V`/`--version` keep their current success/stream behaviour;
lowercase `-v` remains unsupported. This does not introduce version reporting
at subcommands that do not already provide it.

Let clap show the four short/long pairs in init help. Update affected help tests,
and review narrow and ordinary terminal widths together with representative
errors. Preserve useful option descriptions, format choices, plain output, and
the absence of a branded opening for help or flag-only execution.

Add one compact mention/example to the existing README usage explanation and
clarify equivalent spellings in AGENTS.md. Do not create a separate tutorial for
each shortcut.

### Test equivalence at parser, command, and terminal boundaries

Use parser tests for all four mappings, mixed spellings, missing values, invalid
formats, repeated spellings, contact requirements, and unchanged help/version.
Compare resulting layer manifest bytes for equivalent successful long/short
invocations across all five formats using isolated directories.

Use existing integration coverage for invalid metadata, explicit name overrides,
and author shorthand/contact conflicts. Extend discovery-route tests with the
short forms. In bounded terminal tests, verify that each short input flag
suppresses prompts, including `-f` alone, with child cleanup on failure.
Implementation tests must use maintained project assets, never OpenSpec files.

### Preserve the newer directory-name suggestion behaviour during integration

PR #20 reached `main` before this change's pull request was created. Its
directory-only name suggestions supersede the earlier fail-on-invalid-default
behaviour. Short forms reuse that newer path unchanged: `-f` without a name
uses the same validated suggestion as `--format`, and explicit `-n` bypasses
suggestion derivation just as `--name` does. An unavailable suggestion still
does not block eligible guided input.

Merge the two increments without restoring the older default rules. The archived
deltas and main specifications retain the newer suggestion requirements alongside
the short-form equivalence rules; no suggestion implementation or acceptance
policy is introduced by the short-flag change.

## Risks / Trade-offs

- Short letters become part of the public CLI interface → limit them to the four
  agreed, mnemonic init options; do not reserve or implement future shortcuts.
- Wider option labels could wrap help awkwardly → review existing narrow and
  ordinary help-width tests and actual terminal output for readability.
- A parser change could accidentally bypass a contact requirement or select
  guided input → attach short forms to existing fields and test both boundaries.
- The current shell cannot run plain `cargo` without an explicit toolchain →
  locate an installed supported toolchain during implementation; report a blocker
  rather than changing the user's global toolchain configuration.

## Migration Plan

This is an additive CLI change. No data migration, dependency change, or new
schema is needed. Existing commands continue to work; older binaries will not
accept the new spellings. Reverting the argument additions removes the shortcuts
without changing any layer manifest they created.

## Open Questions

None for this increment. This decision does not establish a rule that every
future option must have a short form.
