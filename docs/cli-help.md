# Authoring command help

This is a contributor reference for current and future Hydragen commands, not a
replacement for usage documentation. Follow the [CLI writing guide](cli-writing.md)
for voice. Use `hydragen --help` for the overview and append `--help` to a command
for its details; `-h` remains available too.

## Select content by the next action

Help should answer four questions: what does this command do, what should I
supply, what happens when I run it, and which important rule could surprise me?

Lead the summary with a familiar action verb, its object, and the destination
when relevant. Explain unfamiliar terms locally. For options and positional
inputs, say what they change or supply and what value to pass. Group supporting
instructions under short task-oriented headings; commands need not share
identical headings.

Keep essential defaults, input-route rules, prompt availability, flag
dependencies, path bases, useful examples, and important effects available
offline. Explain relationships between options without repeating their generated
descriptions. Examples should demonstrate distinct tasks rather than every flag
permutation.

For example, “Declare verified local layer dependencies without fetching or
rendering” leads with internal checks and exclusions. “Add a local layer as a
dependency of the current layer” leads with the task; supporting guidance can
then explain how the current layer is found and that files are not copied.
These illustrate the writing approach, not exact required summary strings.

Move exhaustive grammar, discovery mechanics, historical migrations, validation
proofs, and maintenance instructions to maintained references after checking
coverage. Do not move entire retired help paragraphs into a new wall of text.
Keep meaningful consequences local: add/remove help still needs the destination
reformatting and comment-removal notice, for example. Removing the generic init
contact-publication caveat from help does not remove privacy controls or useful
reference documentation.

## Compose semantic blocks

Use shared typed composition in `src/help.rs`, not command-specific spacing or
interpretation of finished English. A prose block represents a paragraph, not
automatically one sentence. A typed bullet-list block holds comparable choices,
rules, or steps; ordinary explanations can remain prose.

- Separate paragraphs and transitions between block kinds with one empty line.
  Place a heading directly above its first content block.
- Indent authored section contents by two spaces. A bullet adds `- ` after that
  indent; wrapped continuations align beneath the item's text, not the hyphen.
  Keep adjacent short items on consecutive lines.
- Separate distinct example invocations with one empty line. Keep a continued
  invocation together, preserving quoting and argument boundaries.
- Keep native clap usage, argument/option, possible-value, and default layouts,
  including next-line option descriptions. Use shared width handling and native
  wrapping; do not add another generic wrapping engine or change diagnostics.

An illustrative narrow layout, not a snapshot of final command copy:

```text
Input:
  - With no input flags, init asks
    for the layer details.
  - Any input flag runs without
    follow-up questions.

  In CI or with redirected streams,
  init does not ask questions.
```

Those breaks demonstrate hanging indentation. Authors supply semantic blocks,
not manually wrapped sentences. At any given width, removing styling must leave
the same words, whitespace, and grouping. Long tokens remain intact.

## Review checklist

1. Can a first-time reader choose the command and find inputs, defaults,
   destination, and effects without prior discussions or source inspection?
2. Are essential invocation and safety facts local? Do focused references cover
   durable detail removed from help? Does the wording imply repeatability,
   multiple required items, or a required argument that is actually optional?
3. Does each paragraph express one coherent idea? Are lists genuinely comparable,
   continuations aligned, and examples distinct and safe to copy?
4. Review affected pages alongside the root overview, both `-h` and `--help`,
    plain/styled, at 40, 80, and 100 columns. Check that command detail has not
    needlessly expanded the root overview. Assess beauty, enjoyment, functionality,
    and ease of use explicitly.
5. Check facts and structure in tests, then review complete actual-terminal
   output for voice and reading effort. Record observed conditions and gaps;
   passing assertions alone do not prove readability.

Help must still succeed on stdout before project access, schema preparation,
prompts, or writes. Preserve parsing, streams, exit statuses, help/style/width
controls, version output, and diagnostic boundaries. Tests and runtime code must
not load OpenSpec assets.

## Existing usage references

Check these before adding retained detail here:

- [Initialisation usage](../README.md#initialise-a-layer): input routes, directory
  name suggestions, author discovery and contacts, shorthand, and formats.
- [Layer manifest glossary](../GLOSSARY.md#layer-manifest): name grammar and
  accepted author representations.
- [Questions and answers](layer-questions.md): schemas, exact keys, aliases,
  migration, prompt-free input and path bases, removal, and persistence/privacy.
- [Layer compatibility](layer-compatibility.md): generated support declarations,
  enforcement, maintenance, and older-binary limits.
- [Existing files and failures](../README.md#existing-files-and-failures):
  formatting, comment loss, atomic updates, and concurrency limitations.
