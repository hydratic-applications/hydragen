## Context

Hydragen joins inline items independently in several places. Add's introduction
and answer-only completion use commas without a final conjunction. Duplicate
layer manifest warnings and parser diagnostic inventories have similar joins.
Author/contact source summaries deliberately use comma-only joining today,
although `join_source_hints` already implements English conjunctions for detailed
hints. The reported answer sentence is therefore one instance of a wider rule.

The relevant existing decisions are CLI presentation and dependency feedback
under questions 9 and 10 in `openspec/design-questions.md`. This change supersedes
only their comma-only inline-list choices. It does not reopen question collection,
source attribution, result classification, or operational safety.

The user also requires deliberate layout selection: grammatical inline lists
must not replace vertical lists where individual entries need to be scanned.
This follows the foundations' DX value without requiring a new guiding value.

## Goals / Non-Goals

**Goals:**

- Establish a rule for all current and future application-owned CLI lists.
- Separate layout selection from punctuation within an inline list.
- Make short inline lists grammatical in styled and plain presentations.
- Preserve appropriate vertical layouts, especially counted dependency outcomes
  and source-grouped diagnostic failures.
- Keep ordering, item identity, escaping, emphasis, and operation outcomes intact.

**Non-Goals:**

- Redesign result groups, prompts, help tables, or error composition.
- Add a generic terminal layout engine, localisation, configurable punctuation,
  automatic item-count cutoffs, truncation, or dynamic layout switching.
- Change stored values, JSON/answer syntax, path syntax, priority notation,
  CLI parsing, streams, exit statuses, or persistence.
- Rewrite opaque clap, schema-validator, operating-system, or external-tool text.

## Decisions

### Choose the layout before choosing separators

Use an inline list when items form a short, simple part of a sentence or compact
annotation. Choose a vertical list when entries need individual scanning,
comparison, counts/grouping, per-item explanations, or contain enough detail that
an inline inventory becomes difficult to follow. Natural terminal wrapping does
not turn a long sentence into a well-structured vertical list.

Keep the existing counted `Added` and `Already present` groups, grouped dependency
failures, native selector options, and help layouts. Keep answer-only completion
as the established single sentence, and retain compact source annotations rather
than introduce extra picker rows. Narrow terminals may still wrap these native
layouts; this change does not promise every logical inline list fits one physical
terminal line.

Audit existing sites for layout suitability before changing punctuation. Record
why each is inline, vertical, syntax, or opaque text. If a site needs a larger
layout redesign or conflicts with a specific contract, surface it rather than
silently flattening or redesigning it. No universal numeric cutoff is chosen:
three short layer names and three detailed failure explanations need different
presentations.

Alternative rejected: replace every comma join with an inline formatter. That
would conflate English prose, syntax, alternatives, and vertical layout.

### Use English conjunctions and Oxford commas

For items listed together, render one item unchanged, two as `a and b`, and three
or more as `a, b, and c`. For alternatives, use `or`: `a or b` and
`a, b, or c`. Empty input returns no list text; callers retain ownership of
whether an empty section or sentence is omitted.

This applies to labelled single-line inventories as well as complete sentences
and parenthesised source summaries. `Possible values` and spelling suggestions
describe alternatives, not requirements to use every item. Required or conflicting
arguments and multiple detected filenames describe items together.

Do not change meaningful delimiters in command syntax, JSON, stored references,
paths, priority chains such as `layer.yaml > layer.yml`, or opaque diagnostics.
Static application-owned prose must follow the same grammar where it enumerates
items; do not attempt to detect lists by parsing rendered English.

Alternative rejected: require `and` for all lists. That would imply all possible
input choices must be selected and could make recovery guidance incorrect.

### Share separator logic without taking ownership of data or styling

Add a small shared formatting utility in a maintained module outside `openspec/`
accessible to the binary and library-facing human diagnostics where needed.
Use a typed conjunction (`and`/`or`) rather than arbitrary caller-built joining
rules. Allow renderers to style separators separately from already-rendered
items, so answer-summary names stay bold while conjunctions and commas retain
the surrounding normal-weight status colour.

Callers supply ordered items and own quoting, escaping, filtering, and existing
deduplication. The utility must not sort, deduplicate, trim, parse labels, infer
conjunctions, add sentence punctuation, read terminal state, or emit output.
Reuse it for existing natural-language source-hint joining if that removes a
duplicate grammar implementation without changing hint meaning.

Initial audit targets:

- `src/presentation.rs`: add introduction and answer-only completion.
- `src/diagnostics.rs`: duplicate layer manifest filename inventories.
- `src/usage_errors/facts.rs`: required/conflicting argument inventories and
  alternative possible-value/command/suggestion lists.
- `src/author_discovery/mod.rs`: author and contact source-family summaries;
  preserve grouping, first-source order, contact attribution, and host suffixes.
- Other human-readable inventories, including the missing-layer-manifest
  filename alternatives in `src/layer_manifest.rs`.

Keep `src/usage_errors.rs`'s raw context evidence separate from presentation:
do not mechanically rewrite its evidence serialization.

Alternative rejected: per-call-site matching on item count. It is small initially
but makes future commands repeat and potentially diverge from the standing rule.

### Make the rule discoverable and testable

During implementation, add standing guidance to `AGENTS.md` covering layout
selection, conjunctions, Oxford commas, syntax exclusions, and future commands.
Replace its conflicting comma-only rules for introductions, answer summaries,
and source summaries rather than append contradictory instructions. Align
`docs/cli-diagnostics.md` where examples or guidance are affected.

Record the bounded decision and link here in `openspec/design-questions.md`.
Do not edit historical archived or completed change artifacts to make them appear
to have chosen this policy originally. Account for the completed but unsynced
`simplify-add-answer-summary` change when synchronising specs: its comma-only
answer joining is superseded, while all other completion rules remain intact.

Review examples as a first-time user in captured output and actual bounded
terminal sessions, including `NO_COLOR` and narrow widths. Check visual appeal
and ease of scanning, not just exact-string assertions.

## Compatibility Impact

- **Affected surface:** Human-readable list wording in results, introductions,
  warnings, diagnostic details, and source annotations. No changes to accepted
  inputs, persisted data, documented output channels, exit statuses, write
  behaviour, or source order.
- **Before / after:** `Saved answers for tooling, rules to app.` becomes
  `Saved answers for tooling and rules to app.`; three receiving layers become
  `Saved answers for tooling, rules, and ui to app.` Source summaries similarly
  gain conjunctions. Vertical result groups retain their existing structure.
- **Planned impact:** `development`, matching current pre-1.0 development policy.
  No historical preservation, migration route, or version bump is required.
  This is not permission to change documented automation under a cosmetic label.
- **Evidence to collect:** Shared-utility tests for zero, one, two, three, and
  longer lists with both conjunctions; integration assertions for affected
  message families; unchanged vertical groups, streams, statuses, saved values,
  and outcome classification; plain/styled and narrow-terminal review.
- **Uncertainty:** The site audit may find further human-readable inventories or
  a documented exact-output expectation. Resolve those against the policy and
  surface any protected-contract conflict before implementation continues.
  Implementation results and remaining gaps are recorded in `verification.md`.
- **Implementation record:** Add a schema-valid
  `changes/versioning/improve-cli-inline-lists.json` with concrete evidence.
  Do not load OpenSpec files from runtime code or tests, alter archived assets,
  or claim protected publishing integration is complete.

## Risks / Trade-offs

- Longer source annotations may wrap sooner → retain native wrapping and stable
  rows; review 40-, 60-, and 80-column layouts without truncation or extra rows.
- An `and` may incorrectly replace alternatives → choose conjunction from typed
  message meaning at each audited site, not from rendered strings.
- Styled separators may accidentally become bold or lose status colour → test
  separator and item styling separately, including stripped-text equivalence.
- A broad punctuation change could flatten useful groups → retain explicit
  vertical-layout regressions and document layout decisions in the site audit.
- Exact human-text consumers may notice changed bytes → document the intended
  wording change and preserve supported automation contracts.

## Migration Plan

No data migration is needed. Implement the shared utility, update audited
presentation sites and current guidance together, then verify grammar and layout
regressions. Reverting this isolated presentation increment would not require
rewriting layer manifests or answers.

## Open Questions

None block this increment. Localisation, automatic layout thresholds, and larger
layout redesigns remain outside scope; broader design questions remain open.
