## Why

Command-specific help is harder to scan than the concise root overview: long,
closely packed explanations mix everyday usage with implementation details and
generic caveats. Developers need focused instructions and clear visual grouping,
and contributors need a shared standard that prevents future help from becoming
another exhaustive reference.
The same standard should keep all CLI text direct and natural, rather than
formal, repetitive, or shaped like an AI-generated explanation.

## What Changes

- Review and simplify all current command help (`init`, `add`, and `remove`),
  including option and positional descriptions, without changing command behaviour.
- Keep the root overview's existing wording and layout as the baseline.
- Separate distinct ideas with blank lines and use consistently indented bullets
  for parallel choices or rules; do not treat automatic wrapping as structure.
- Keep purpose, useful examples, essential defaults, input routes, path bases,
  and important effects in help. Move reference-level detail to focused maintained
  documentation rather than repeat implementation specifications in the terminal.
- Remove the generic contact-publication caveat identified by the user from
  init help, alongside redundant exclusions, historical migration commentary,
  and discovery internals that do not help choose or invoke the command.
- Establish a shared help-writing and layout reference, linked from `AGENTS.md`,
  with concrete examples and a first-time-reader review checklist for current
  and future commands.
- Establish a CLI-wide voice standard for help, prompts, validation feedback,
  progress, results, warnings, errors, and recovery tips. Review existing
  application-authored text and make targeted wording fixes, without redesigning
  those other interfaces or rewriting text that is already clear.
- Verify short/long, plain/styled, and narrow/normal-width help together, preserving
  parsing, output streams, exit statuses, and the existing visual hierarchy.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli-interaction`: Require task-focused command help, explicit paragraph/list
  structure, natural CLI-wide wording, and maintained authoring/review guidance.

## Impact

- Implementation targets: authored help and shared block composition in
  `src/help.rs`, argument descriptions in `src/main.rs`, and associated help tests.
- Other CLI text producers are in scope for editorial review and targeted wording
  fixes only; input handling, rendering structure, and diagnostic facts stay intact.
- Documentation targets: `AGENTS.md`, a shared `docs/cli-writing.md` voice guide,
  a focused `docs/cli-help.md` reference,
  existing usage references where detailed material belongs, and a concise
  foundations clarification with the user's command-help scenario.
- Planning targets: the help-experience entry in `openspec/design-questions.md`
  and this change's delta specification. Earlier implemented help work remains
  historical context, not a reason to preserve noisy prose.
- No new runtime dependencies, command forms, input rules, filesystem operations,
  or persisted-data changes. A new compatibility assessment will accompany
  implementation; this proposal alone does not require one or implement the CLI.
