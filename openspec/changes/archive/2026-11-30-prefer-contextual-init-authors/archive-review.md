# Author changes close-out — 2026-11-30

## Scope and outcome

This close-out synchronizes the implemented author behaviour into the maintained
specifications and archives four completed changes together. It does not merge
PR #17 or change its base branch. The four changes have complete planning artifacts
and tasks: presentation refinement (8/8), concise labels (9/9), author contacts
(25/25), and contextual ranking (11/11).

The earlier presentation refinement is retained as history, not restored as
current behaviour. Its focused-only source hints, icons and natural-language
punctuation were superseded by stable compact source summaries. The original
verification records remain dated evidence of their respective implementations.

## Specification reconciliation

The specifications were reconciled in this order:

1. `refine-author-choice-presentation`: recognize the already integrated historical
   presentation requirement without reintroducing it under its old name.
2. `simplify-author-choice-labels`: retain the existing rename to
   `Present concise author sources and quiet provenance labels` and its stable
   on/off-focus source summaries.
3. `extend-init-author-details`: incorporate author string/object validity,
   explicit shorthand/contact flags, generated objects, associated contact choices,
   conservative source evidence, public-email permission limits and privacy rules.
4. `prefer-contextual-init-authors`: apply project/context/identity/membership
   ranking and the Author-only remote marker last, preserving contacts and budgets.

The maintained `cli-interaction`, `layer-initialization`, and `layer-manifest`
specifications describe the composed behaviour. Existing unrelated requirements
and all pre-existing scenario headings are preserved. The historical focused-icon
requirement is not duplicated: the concise requirement is its agreed replacement.

Two older passages were reconciled beyond direct delta replacement to avoid conflicts:

- GitHub membership without corroborated repository context remains ineligible
  for an initial default. The GitHub source requirement now explicitly defers
  organisation ordering and corroborated eligibility to contextual ranking; it
  does not add candidates, requests, contacts or host selection.
- The initialisation service boundary permits the bounded, local, read-only
  repository-context inspection already implemented for guided discovery. It
  continues to forbid other Git operations, transports and mutation.

These are consistency corrections to reflect agreed design, not new product
decisions. The foundations already express the evidence hierarchy and example;
no additional foundations or glossary change is needed.

## Archive and link handling

Each complete change directory, including `.openspec.yaml`, was moved to
`openspec/changes/archive/2026-11-30-<change-name>/`. Incoming links in
`README.md`, `AGENTS.md` and `openspec/design-questions.md` were updated, along
with the relative contact-design link to its newly dated concise-presentation
sibling. All 27 original artifacts were compared against checkpoint `6a34d78`:
their contents are unchanged except that one relative link. The new close-out
record is the 28th file. Original delta specifications, historical schema snapshots
and older archives remain unchanged.

## Validation boundary

The implementation checkpoint `6a34d78` passed 790 Rust tests, with zero failures
and three existing ignores, plus all 42 coverage-policy tests, strict lint, build,
formatting and affected OpenSpec validation. See the dated
[resume verification](verification.md#resume-verification--2026-11-30).

This follow-up changes documentation and archive locations only. Completed checks:

- All nine maintained specifications passed strict OpenSpec validation after the
  archive moves. All four selected deltas passed strict validation before moving;
  their archived contents are unchanged.
- Structural checks retained every pre-existing maintained requirement and
  scenario heading. Unrelated requirement bodies are unchanged, except the
  initialisation service-boundary clarification explained above. Latest author
  delta bodies match after whitespace normalization, except the explicitly
  reconciled GitHub membership/default passages.
- All 406 local Markdown link targets and heading fragments checked outside code
  examples resolve across root documentation, `docs/` and `openspec/`.
- The four selected changes no longer appear in the active change list. Unrelated
  active changes remain untouched.
- Revised text was reviewed for first-time-reader clarity; whitespace checks pass.
  No source, tests, schema, dependency files or workflows changed after the tested
  implementation checkpoint, so the Rust suite was not repeated for these moves.

Earlier hosted checks do not validate the new branch head; publication starts
fresh CI. Runtime evidence remains macOS-only, with simulated GitHub responses
and the three existing ignores, as described in the resume verification.
