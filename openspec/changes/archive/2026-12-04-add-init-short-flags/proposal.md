## Why

Init's core input options currently require long flags even for routine terminal
use. Four memorable short forms would reduce typing while retaining readable
long forms and Hydragen's existing separation between guided and flag-only input.

## What Changes

- Add `-n` for `--name`, `-a` for `--author`, `-d` for `--description`, and `-f`
  for `--format` on `hydragen init`.
- Treat each short form as another spelling of the same option, with identical
  validation, defaults, author shorthand handling, and flag-only execution.
- Show these short forms in clap-generated init help.
- Keep clap's existing `-h`/`--help` and `-V`/`--version` behaviour. Do not add
  lowercase `-v`.
- Keep `--author-email`, `--author-url`, and `--non-interactive` long-form only.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `layer-initialization`: Accept four short input flags as equivalents of the
  existing long options, without changing generated layer manifests or safety.
- `cli-interaction`: Preserve flag-only execution and discovery boundaries for
  short flags, and make the short forms discoverable in init help.

## Impact

The change affects clap argument declarations and their tests in `src/main.rs`,
relevant CLI integration and terminal tests, a concise usage update in `README.md`,
and input-route guidance in `AGENTS.md`. It requires no new dependency, schema
change, layer manifest migration, or change to add.

## Non-goals

Do not add short flags for every option, introduce verbosity, customise clap's
help/version defaults, change repeated-option precedence, or redesign diagnostics,
guided input, metadata validation, or file creation.
