## Context

Root help already provides a concise overview with clear section separation. The
user wants that quality carried into command help, not a new visual theme.

`src/help.rs` contains typed `Heading`, `Prose`, and `Example` blocks. Its shared
`authored` composer separates headings with blank lines but adjacent prose blocks
with only one newline. Long init, add, and remove sections therefore appear as
continuous walls of text even though their source strings are separate.
`src/main.rs` supplies clap's argument descriptions and next-line option layout.

Content compounds the layout problem. Init describes author lookup internals,
contact selection steps, old-binary representation issues, and naming details;
add mixes ordinary usage with answer-key migration and parser routing details;
remove explains ownership proofs rather than their practical result. Some tests
assert those complete sentences, including the contact-publication caveat the
user specifically wants removed.
The user also reports a broader pattern: wording and structure across the CLI
can sound generated rather than like clear instructions from another developer.
This is a request about usefulness and voice, not about detecting who wrote text.

The implemented `improve-help-presentation` change remains relevant even though
its requirements have not all been archived into the main interaction spec.
This change refines its content-preservation and authoring decisions: preserve
essential usage guidance locally, not every existing sentence in help. Its
styling, clap authority, width handling, syntax-first behaviour, and root overview
remain unchanged. Shared design question 10 is relevant; no new agent interface
or operational input policy is being selected.

## Goals / Non-Goals

**Goals:**

- Make it easy to find purpose, examples, input choices, and important effects.
- Reduce reading effort through both better copy and intentional grouping.
- Keep enough offline guidance to invoke each command correctly and safely.
- Give agents and human contributors concrete, reusable writing and layout rules.
- Use direct, natural language across CLI text, with targeted corrections to
  existing messages and a standing standard for future work.
- Preserve readable plain output and the existing restrained styled hierarchy.

**Non-Goals:**

- No root-help redesign, new flags, altered short/long help semantics, pager,
  collapsible sections, interactive help, branding, or new runtime dependency.
- No changes to parsing, prompt behaviour, author discovery, validation, compatibility
  eligibility, dependency selection, answer ownership, or filesystem behaviour.
- No redesign of non-help output structures or interaction. Other CLI copy gets
  editorial review and targeted wording fixes, not a compulsory rewrite of every
  message. README and unrelated technical references remain out of scope.
- No implementation of pending guided removal or proposed answer-map shorthand.

## Decisions

### Write like a developer helping another developer

Apply one voice standard to application-authored help, prompts, field feedback,
progress, results, warnings, errors, and tips. Say what the developer can do,
what happened, or what they need to do next. Prefer familiar verbs and concrete
objects over abstract descriptions of the tool's internal process.

The standard must identify observable writing problems rather than simply say
“do not sound AI-written”:

- Cut ceremonial introductions, unnecessary praise, and narration of routine work.
- Avoid inflated or bureaucratic wording, such as “utilise” for “use” or
  “in order to” for “to”, where the simpler form means the same thing.
- Remove repeated caveats, restatements of the headline, and reminders of obvious
  general computing facts. Keep a qualification when it changes what the reader
  should do or understand.
- Do not force every message into the same multi-section template or produce
  balanced lists of things the command does and does not do. Use the existing
  required output structure; omit optional blocks that have no useful content.
- Avoid chatbot enthusiasm, apologies, jokes, and filler reassurance. Natural
  means calm and direct, not chatty or deliberately casual.
- Keep precise technical terms when needed, explaining unfamiliar ones locally.
  Preserve uncertainty, relevant safety facts, and truthful write-state reporting.

Illustrative edits, not replacement contracts for existing result templates:

- “Please provide the desired layer name in order to proceed.” →
  “Enter a layer name.”
- “The supplied value does not meet the required lowercase naming convention.” →
  “Use lowercase letters.” when uppercase is the actual known problem.
- “The dependency removal operation has been completed successfully.” →
  “Removed ../shared-ui (design-system) from app.”

Create `docs/cli-writing.md` as the single shared voice guide, with examples from
several output types. `docs/cli-help.md` adds help-specific content and layout
rules and links to that guide. The diagnostic reference retains authority over
diagnostic composition and facts; the voice guide must not introduce a competing
error template. Integrate the links into `AGENTS.md`.

During implementation, inventory current application-owned text across all
implemented commands, review representative complete outputs in context, and
fix identified tone problems where a wording-only correction is safe. Record
which families were reviewed and what was changed or intentionally retained.
Preserve the root help baseline and already-clear messages. Opaque external
diagnostics, source-authored question text, literal values, command syntax,
stable machine output, and established required result/control labels are not
material for blanket rewriting. Any proposed change conflicting with a protected
wording contract must be surfaced explicitly rather than silently treated as tone.

Read messages aloud or assess whether a developer would naturally say them in
that situation. This is an editorial judgement, not proof of AI authorship.
Do not add AI-text detectors, a banned-word linter, punctuation bans, mandatory
contractions, or universal sentence-length limits. Automated tests check retained
facts and behaviour; whole-output review checks voice and reading effort.

**Alternatives:** A list of supposedly AI-specific words misses repetitive
structure and can reject useful technical language. Making the CLI conversational
adds a different kind of noise. Rewriting all text regardless of quality creates
unnecessary churn and risks losing established meaning.

### Select content by the developer's next action

Help answers: what does this command do, what should I supply, what happens when
I run it, and which important rule could make my invocation behave unexpectedly?
Lead with purpose, keep useful examples, and group supporting instructions under
short task-oriented headings. Avoid repeating generated option descriptions in
separate prose unless that prose explains a relationship between options.

Keep these facts available in both current help variants:

- **Init:** creates the identifying layer manifest in this directory without
  overwriting an existing one; prompts with no input flags when interaction is
  available; any input flag selects execution without follow-up questions;
  non-interactive/CI/redirected conditions suppress prompts; omitted name uses a
  safe directory-derived suggestion when possible and otherwise needs explicit
  input; explicit names are not rewritten; metadata is optional; author shorthand
  and contact-flag requirements are explained near those options; format choices
  and the YAML default remain discoverable.
- **Add:** requires explicit local source paths, records dependencies rather than
  copying their files, finds the current layer in this directory or its parents,
  and resolves relative sources from that layer's directory. Reuses saved answers;
  missing required answers need eligible prompts or complete explicit input.
  `--answers` accepts a JSON object or file without prompts, with an actual grouped
  example, exact retained-path keys, and answer-file paths based on the invocation
  directory. Missing optional answers are allowed. Include the brace-prefixed-file
  disambiguation beside this input, and concise advice to use a file for large
  input and not to supply secrets through this mechanism.
- **Remove:** accepts names or exact dependency entries, finds the enclosing layer,
  requires exact stored path spelling rather than resolving path aliases, and can
  use exact entries when sources are unavailable or names cannot be resolved.
  Unknown or ambiguous requests stop the batch without changes. Removal deletes
  declarations and exclusively owned saved answers, retains shared or uncertain
  data, and leaves source/content files alone. It remains prompt-free.
- **Writes:** help must not imply source-preserving edits; keep a concise notice
  for add/remove that the destination layer manifest is reformatted and comments
  are not retained. Do not expand this into a serializer tutorial.

Short examples should demonstrate distinct tasks, not enumerate every flag
permutation. Keep both a single-source and batch add example, and a shell-quoted
answers example. Related facts may share a short paragraph; a sentence does not
automatically deserve a paragraph of its own.

Move exhaustive name grammar, discovery sources/ranking and contact mechanics,
answer-key migration, validation/proof details, and compatibility maintenance to
focused maintained references. Reuse `docs/layer-questions.md` and
`docs/layer-compatibility.md` where appropriate; verify coverage before removing
detail from help. Other durable init details can live in the human-facing usage
portion of the new help reference rather than inflating README.

Remove the quoted “Included contacts may become public…” caveat from help rather
than rephrase or relocate the same warning within the page. It is not an
instruction about using init. Explicit contact selection, no private-email
enumeration, and no permission escalation remain unchanged; this is not a
decision to weaken privacy controls or delete useful reference documentation.

**Alternative:** Preserve every old sentence and add spacing. This increases
scrolling without addressing irrelevant content. Conversely, moving all detail
online leaves essential path and input rules undiscoverable offline.

### Express paragraphs and lists explicitly in the shared block model

Retain the small typed help composition in `src/help.rs`. Treat `Prose` as a
semantic paragraph and add a typed bullet-list block rather than storing bullet
characters in unrelated strings or interpreting finished English.

- Separate paragraphs and transitions between block kinds with one empty line.
- Keep a heading directly above its first block with no extra empty line.
- Indent authored section contents by two spaces, consistent with existing help.
- Render a bullet item with `- ` after that base indentation; its wrapped
  continuations align beneath its text, not its hyphen.
- Keep adjacent short bullets within one list on consecutive lines. Lists
  separate alternatives, steps, or comparable rules; they are not a replacement
  for every paragraph.
- Preserve example argument boundaries, quoting, and deliberate continuations.
  Separate distinct example invocations with a blank line; keep continuation
  lines together.
- Keep option descriptions on the following line and the native clap usage,
  argument, option, possible-value, and default layouts.

Illustrative authored section (the final copy must undergo whole-page review):

```text
Input:
  - With no input flags, init asks for the layer details.
  - Supplying any input flag runs without follow-up questions.

  In CI, with redirected input or output, or with
  --non-interactive, init does not ask questions.
```

Use clap's existing native wrapping and shared width resolution; encode list
indentation in authored content so styled/plain wrapping remains equivalent.
Do not introduce a second generic wrapping engine or change diagnostic rendering
to solve help layout. If native wrapping cannot preserve a list's hanging indent,
resolve that narrowly within help composition and prove width/style equivalence
before accepting it; do not ship misaligned wrapped bullets.

**Alternatives:** A blank line after every sentence creates unnecessary vertical
space and breaks coherent explanations. Bullets everywhere reproduce the same
wall of text with punctuation. Per-command manual indentation drifts over time.

### Make the standard discoverable and review the whole experience

Create `docs/cli-help.md` as the focused reference for help content selection,
section structure, paragraph/list/example layout, and representative before/after
copy. Clearly separate contributor guidance from any retained human usage detail.
Link it from a concise revision of the existing `AGENTS.md` help rules instead of
appending another overlapping policy. Require agents to use shared composition
and review all affected command help alongside the root overview.

Integrate a short principle into the foundations' existing DX help paragraph:
distinct ideas need visible separation, and help supports a task rather than
reproducing a technical reference. Include direct, natural wording across the
CLI in that same DX value, without imposing a persona. Extend the existing help
scenario with the user's init/add walls-of-text example and generic contact
caveat. Do not create a ninth value or a glossary term for presentation machinery.

Tests must protect essential facts, paragraph/list structure, and observable
behaviour, not freeze discarded verbose wording. Replace obsolete help-only
sentence assertions deliberately, explaining their replacement evidence; retain
operational, safety, and parsing assertions. Tests and runtime code must not
read OpenSpec assets. Record actual terminal review of root/init/add/remove
`-h` and `--help` at 40, 80, and 100 columns, including colour-disabled output,
and disclose unavailable conditions. Judge beauty, enjoyment, functionality,
and ease of use explicitly; passing wrapping tests is not a readability verdict.

**Alternative:** An agent instruction alone cannot prevent rendering drift,
while snapshots alone cannot determine whether prose is useful. Use shared
composition, targeted tests, and human-oriented review together.

## Compatibility Impact

- **Affected surface:** Help copy and cosmetic grouping, plus targeted editorial
  fixes to other application-authored CLI messages. Existing consumers see
  shorter task-focused sections with paragraph/list separation instead of dense
  technical prose. Root help remains the regression baseline.
- **Preserved contracts:** Command names, arguments and flags, required inputs,
  short/long help actions, stdout/status-zero explicit help, no project access or
  writes on help, plain/styled eligibility, width cap/fallback, diagnostic and
  version behaviour, all operational semantics and persisted values.
- **Expected impact:** `patch`, because this corrects help clarity without changing
  supported behaviour. Confirm during implementation under `docs/versioning.md`;
  current pre-1.0 development creates no historical-copy preservation obligation.
  No version bump is proposed.
- **Executed evidence:** Maintained help tests in `src/help.rs`, `src/main.rs`,
  and CLI integrations cover essential facts, layout, style/width equivalence,
  parsing and stream boundaries. Full stable and Rust 1.89.0 serial suites each
  passed 1,232 tests with zero failures and one existing child-only driver ignored.
  The 48-output terminal matrix preserved all 12 root outputs byte-for-byte and
  all 24 styled/plain pairs after terminal-control normalization. Non-help
  family regressions preserve source attribution, escaping, recovery and write
  state. See [verification evidence and limits](verification.md) and the maintained
  `changes/versioning/clarify-command-help.json` assessment for concrete references.
- **Review boundary:** Generic cautions and reference detail can leave help
  deliberately; essential invocation and safety facts cannot disappear under a
  cosmetic-change label. Stop for a decision if implementation reveals a public
  contract change. Release-publishing integration remains separate pending work.

## Risks / Trade-offs

- [Over-pruning makes help misleading] → Use the retained-fact inventory above,
  validate reference coverage, and review sample invocations without source code.
- [Whitespace alone makes help much taller] → Edit content first, group related
  facts, and assess total reading/scrolling effort rather than a line-count target.
- [Bullets wrap incorrectly or differ by styling] → Test continuation alignment
  and styled/plain equivalence at narrow widths through the real help renderer.
- [Old phrase tests prevent improvement or are removed too broadly] → Replace only
  intentionally superseded help-copy assertions; retain behavioural evidence.
- [Guidance grows into another wall of text] → Revise existing rules, keep the
  checklist short, and put examples in the focused reference.

## Migration Plan

Implement as one focused increment: shared layout, rewritten pages, maintained
guidance, and regression evidence together. No user data migration is needed.
Reverting this increment restores earlier copy/layout without changing layer
manifests; do not revert unrelated work. Do not change archived designs or tests
of historical stable behaviour to make the implementation pass.

## Open Questions

No blocking product choice remains for this proposal. Final wording and the
number of useful paragraphs/examples will be refined in rendered review, within
the retained-fact and layout requirements above. Future commands use the same
standard without requiring identical headings or irrelevant exclusions.
