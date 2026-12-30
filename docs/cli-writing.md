# Writing CLI text

Write like a developer helping another developer use a tool. State the useful
action, result, problem, or next step in familiar language. Be calm and direct,
not ceremonial, bureaucratic, or deliberately chatty.

This guide covers application-authored help, prompts, validation feedback,
progress, results, warnings, errors, and tips. Use the
[help reference](cli-help.md) for help content and layout, and the
[diagnostic reference](cli-diagnostics.md) for diagnostic structure and facts.
This guide does not supply a competing error template.

## Make each message useful

- Lead with a concrete action or fact. Prefer “Enter a layer name” to narration
  about collecting the information needed to proceed.
- Use the simpler expression when it means the same thing: “use” rather than
  “utilise”, or “to” rather than “in order to”. Keep precise technical terms when
  they matter, and explain unfamiliar ones where the reader needs them.
- Cut ceremonial openings, praise, apologies, jokes, filler reassurance, and
  routine narration. Natural does not mean enthusiastic or casual.
- Keep a qualification if it changes what the reader should do or understand.
  Remove repeated caveats and explanations that merely restate the headline.
- Let content determine the structure within the existing output contract.
  Do not fill optional sections with redundant text or invent matching lists of
  what every command does and does not do.

## Examples

These are editorial illustrations, not instructions to replace required result
templates or control labels.

**Prompt**

Before: “Please provide the desired layer name in order to proceed.”

After: “Enter a layer name.”

**Progress**

Before: “We are now performing the author suggestion discovery process.”

After: “Finding author suggestions…”

**Validation feedback**

Before: “The supplied value does not meet the required lowercase naming convention.”

After: “Use lowercase letters.”

That correction is appropriate only when uppercase is the actual known problem.
Do not replace other validation failures with it.

**Result**

Before: “The dependency removal operation has been completed successfully.”

After: “Removed ../shared-ui (design-system) from app.”

**Recovery tip**

Before: “Please ensure that the appropriate dependency identifier has been specified.”

After: “Check the name or copy its entry from dependencies in layer.yaml.”

Use the actual selected layer manifest filename, not always `layer.yaml`, and
keep any independently useful source or recovery context.

## Preserve meaning and boundaries

Editorial changes must retain known causes, uncertainty, source attribution,
escaped values, useful recovery, safety information, and whether files were
created or updated. Shorter text must not claim that nothing changed after a
completed write or turn an incomplete check into proof of a cause.

Do not blanket-rewrite external diagnostics, source-authored question text,
literal paths or values, command syntax, stable machine output, or protected
result/control wording. Preserve native controls and established output roles,
streams, and exit statuses. If a desired edit conflicts with a required wording
contract, surface it for a decision rather than treating it as a tone fix.

## Review complete output

Read the message in its actual context, including adjacent prompts, results, or
diagnostic blocks. Would another developer naturally say this in that situation?
Can the reader find the useful fact or action without reading repeated ceremony?
Retain already-clear text; a review is not a requirement to rewrite everything.
Record reviewed families, targeted edits, intentionally retained wording, and
unreviewed conditions when completing a CLI-wide review.

This is editorial judgement, not a judgement about authorship. Do not add AI-text
detectors, banned-word linters, punctuation bans, mandatory contractions, or
universal sentence-length limits. Tests protect facts and behaviour; complete
output review assesses voice and reading effort.
