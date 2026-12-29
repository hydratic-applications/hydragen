## Context

Hydragen already adapts typed parser and operational failures into shared compact
diagnostics. Help establishes a neutral hierarchy: bold-cyan labels, bold trusted
syntax and dim placeholders. Diagnostic supporting content has mostly remained
plain. The result is an inconsistent hierarchy, especially for multi-field
context, grouped failures, choices and warnings.

An initial answer-association fix used authored fields in an independent
collection. That isolated approach did not address shared ordering or actual
delivery. This design instead uses explicit blocks/rows and preserves roles
through warning delivery, rather than maintaining collections whose relative
placement must be inferred.

The separately completed production-site audit has been accepted. It identifies
that actual operational errors and warnings flatten through `diagnostics.rs`
`.body()` before `main.rs` applies headline styling. Direct model rendering alone
therefore does not establish correct CLI output. This design records the accepted
family dispositions and verification criteria, not proof of completed migration
or an assignment of particular files to implementation owners.

This increment supports the foundations' DX and efficiency values: familiar,
quiet output reduces attention costs without adding interaction or changing
safety. The relevant design-question discussion covers CLI experience and success
criteria (question 10).
Operation-specific validation (question 2), guided removal and answer migration
remain separate work. No foundation or glossary change is needed: this is
presentation detail, not a new product belief or layer-model term.

## Goals / Non-Goals

**Goals:**

- Make every CLI-owned diagnostic label consistent across current commands and
  future additions, including warning bodies and dynamic source headings.
- Make semantic grouping explicit, so useful context precedes recovery and
  multiline grouped content cannot escape its group.
- Preserve ordinary values/prose, meaningful recovery, safe escaping and plain
  output while making eligible terminal output easier and more enjoyable to scan.
- Establish durable audit disposition, family coverage and regression guard rules.

**Non-Goals:**

- Changing command grammar, schema acceptance, validation gates, answer
  association, source lookup, filesystem semantics, statuses or exit policies.
- Implementing tolerant removal, guided removal, answer migration or a checking
  command, or adding source reads merely to improve a diagnostic.
- Replacing cliclack controls, status/result layouts, help layout or library
  `Display` implementations with a universal rendering framework.
- Styling arbitrary text that happens to contain a colon or a familiar label.

## Decisions

### 1. Extend the existing CLI interaction capability with bounded precedence

Use `cli-interaction`, which already owns shared diagnostic composition, rather
than create a parallel capability. Modify only its shared-composition and
new-error contract requirements, and add focused requirements for labels, blocks,
warning roles and display construction.

The predecessor
[`unify-cli-diagnostics`](../archive/2026-10-19-unify-cli-diagnostics/specs/cli-interaction/spec.md)
introduced shared composition and restricted severity colour to the headline.
This change retains that severity rule but supersedes the old *headline-only
support styling interpretation*: CLI-authored supporting labels use neutral
bold cyan, not severity colour. Older `cli-interaction` wording that supporting
text/details or `Possible values:`/`Tip:` lines stay normal is refined **only for
those labels**. Prose and data remain normal foreground. It does not license
styling every supporting line.

There is no change to established syntax styling (`Usage:`/`Example:` labels,
bold trusted command syntax and dim placeholders), normal help documentation
layout, native controls or compact success/info result layout. Compact result
section labels do share bold cyan under this refinement: Added, Already present,
Removed and recorded-answer headings. Keep existing count punctuation and dim
count styling, items/order, headline severity and single-result name emphasis.
This boundedly refines older normal supporting-group/label emphasis clauses; it
does not make every status sentence a context field.

Existing main specs also contain unrelated historical rules, including
prompt-free add, branded guided openings and always-plain help. Later changes
already refine those rules. Do not copy or repair them here. Removal and answer
association have pending change capabilities outside the main spec set; this
presentation change preserves their implemented contracts without making their
schemas or file semantics part of this delta.

**Alternative rejected:** broad replacement of baseline requirements would
unnecessarily mix old-spec reconciliation with a presentation change.

### 2. Share one authored-label palette, not one layout for every output

A label is CLI-authored text introducing context, choices, recovery, a source
group in a diagnostic or a compact result section. It includes `Tip:`,
`Possible values:`, `Commands:`,
answer-group/key labels, field/file/base/cause labels discovered in the audit,
typed source-role headings, and Added/Already present/Removed/answer-result
section headings. This is an exhaustive scope rule, not a fixed
whitelist of English spellings.

In eligible terminal diagnostics and compact result sections, every such label and its authored delimiter
uses the shared help bold-cyan style. Escaped data, count values, source
references and ordinary recovery prose use normal foreground in diagnostics;
existing compact result counts remain dim. A typed heading
with an occurrence/count supplies authored fragments separately from numeric and
escaped data fragments; never turn the whole interpolated heading cyan.

One semantic representation feeds styled and plain rendering. Rendering selects
style only after the existing output gates. No English-prefix, colon or ANSI
recognition may identify a role. Opaque library/external details remain escaped
data even when they spell `Tip:` or `Commands:`.

**Alternative rejected:** applying colour to finished lines cannot distinguish
trusted labels from hostile paths, external causes or counts.

### 3. Use one explicit block/row model for compact diagnostic bodies

Keep the model small and local to shared diagnostic composition. A body has a
problem, ordered supporting blocks, optional ordered source groups and one
report-level state. Supporting blocks contain related rows. A row distinguishes
authored label fragments, escaped data, ordinary prose and existing trusted syntax
where appropriate. Authored continuation lines belong to their row; they are not
new inferred blocks. Source groups carry their role/reference/occurrence facts
and their own ordered blocks.

Exact Rust identifiers and module placement are implementation choices after
audit reconciliation. The contract is not: an independent `fields` vector plus
an unrelated details/recovery list with renderer-specific ordering. Nor is it a
general document/layout engine. Reuse existing abstractions where they satisfy
these invariants.

Composition rules:

- Problem first; useful context blocks next; useful correction/recovery after
  context for that problem or source. Parser syntax and final help retain their
  existing relative order. State remains once for the whole report.
- Related rows are consecutive within one block. Distinct logical blocks have
  exactly one literally empty separator, never an indentation-only line.
- Omission leaves no empty label, block, separator or placeholder.
- Base supporting indentation is two spaces; source headings use that level and
  every nonempty line of source-group content uses four spaces. This includes
  every authored multiline recovery line and every renderer-generated wrapped
  continuation. Later lines must not fall back to the outer support indent.
- `Usage:` and an available `Example:` remain adjacent rows in one block.
  No blank line is inserted between them.

For the motivating orphan group, `Answer group:` and `Available answer keys:`
are separate context blocks, with the useful answer location retained in the
diagnostic. Other related facts can share a context block rather than every field
automatically creating a paragraph.

**Alternative rejected:** inserting blank strings into arbitrary vectors makes
grouping accidental and permits context to appear after recovery.

The implementation maps this contract to `Supporting`, an ordered collection of
blocks containing `Row` values, in `src/diagnostic_body.rs`. Both direct diagnostics
and source groups use it. `Field`, `Numbered`, `Source` and `Prose` rows distinguish
authored labels from already-escaped data; `SourceHeading` retains source role,
identity and occurrence separately. Correction is composed as a final typed Tip
block for its owning problem.

Constructors accept strings under a documented escaping convention, not a
compiler-enforced escaped-data type. Callers must therefore escape raw external
leaves before composition, preserve already-escaped values without another pass,
and reserve multiline layout for authored text. A source heading's plain form is
also appropriate as an intentionally normal-foreground value of a labelled
`Conflicting source:` field; that is distinct from flattening an entire diagnostic
before terminal delivery.

### 4. Keep error and warning roles through actual delivery

Both operational errors and warnings must reach final styled/plain delivery with
the same authored-label, data and block roles. A plain `.body()` string may remain
useful for plain audiences, but must not be the intermediate source for styled
output through `main.rs` and Presentation. Adapt typed facts or carry the shared
body through that boundary; do not flatten and reparse. Test actual delivery for
both severities, not merely direct calls to the body's render helper.
Use the compact body model for compact warnings; where a native guided warning
wrapper is already used, keep that wrapper and pass semantic body content without
inventing a second session.

Preserve the red error and yellow warning headlines, deduplication, ordering before dependent
failures, stderr and best-effort delivery. A warning remains a warning; this
change neither introduces tolerant-validation warnings nor changes which findings
block an operation.

**Alternative rejected:** styling only the model while main delivery flattens it
does not fix user-visible output; fixing errors alone also leaves warnings
inconsistent.

### 5. Make escaped-data construction explicit

Use constructors or an equally explicit, reviewable convention distinguishing
authored labels/layout, raw external data and already-escaped display data.
Raw arguments, paths, names, question IDs, keys, suggestions and causes cross the
existing display-escape boundary exactly once before composition. The renderer
does not escape an assembled body again. Existing escaped adapters must be marked
or routed as already escaped rather than passed through the raw constructor.

Keep authored line breaks separate from data line breaks: hostile newlines,
carriage returns, ANSI/OSC, Unicode separators and bidi controls become inert
visible escapes under the existing policy. Preserve ordinary Unicode, literal
backslashes, quoting and stored values. Do not add a content-validity rule or
reinterpret payloads. No unchecked constructor may let user data become a
label/style instruction; a static authored label or typed authored-fragment
variant is appropriate. Numeric counts remain typed, not extracted from strings.

**Alternative rejected:** accepting arbitrary strings as trusted label fragments
or globally escaping final output either allows injection or double escaping.

### 6. Keep tips useful and remove the orphan migration tip

Keep cause-specific correction where it helps. Do not attach a generic recovery
paragraph simply because a block is available. An unassociated answer-group
diagnostic reports the actual group, location and available declaration-derived
keys but omits the generic key-migration tip. It does not guess a replacement key,
delete data or change the association failure. Existing migration documentation
still explains deliberate manual conversion; removing repetitive runtime advice
is not removal of that documentation.

This applies the general relevance rule, not a bespoke orphan layout. Review
other audited generic recovery candidates and remove only clearly redundant or
noisy advice, preserving useful facts and correction. Other
useful tips, including exact-reference removal recovery and cause-specific init
guidance, remain. Preserve saved-answer nonreplacement, optional omission/presence,
inline/file no-fallback, setup/resource failures, collision handling, native
paths/permissions, syntax, staging cleanup and completed state. Recovery follows
context, including when it spans authored lines inside a group.

**Alternative rejected:** suppressing all tips would remove actionable correction;
retaining a generic migration instruction suggests an answer ownership decision
the tool cannot establish.

### 7. Require a closed audit disposition and a durable regression guard

Carry the accepted audit into a durable production-site inventory covering output
construction and delivery, including shared wrappers and caller bypasses. For each site/family,
record location, role/trust boundary, disposition, rationale, coverage and any
remaining action:

- **Migrate:** CLI-owned diagnostic content not yet using semantic labels/blocks.
- **Already consistent:** existing shared rendering satisfies the contract;
  retain representative coverage rather than rewrite needlessly.
- **Native:** help, prompt/control, provenance or status/result layout intentionally
  remains native; record why and cover its non-regression boundary.
- **Opaque:** library/external/unexpected text has no trustworthy internal roles;
  escape it as data and retain safe fallback coverage.

Confirm this inventory against the implementation before assigning concrete migration ownership. No
production site may remain silently unclassified at completion. A family can
contain several dispositions; “native” is not an exemption for an adjacent
application-owned compact diagnostic label.

Maintain a family matrix and executable guard in maintained locations outside
`openspec/`. The matrix links every audited family to tests and exemptions, not
just a handpicked list of label strings. A practical guard combines semantic
composition assertions, production-boundary coverage, and a focused source check
or equivalent enforcement against command-local label/layout construction.
Demonstrate that a representative newly introduced ad hoc label/bypass is caught.
Any exception is explicit, narrow, reasoned and covered; a broad allowlist of whole
files, English/ANSI role parsing or checking only the new helper is insufficient.
No source/test/build code may read OpenSpec artifacts as runtime or test assets.

Required family coverage:

| Family | Required evidence |
| --- | --- |
| Parser: root/init/add/remove | Choices, Commands, tips, verified usage/help ownership, unknown-context fallback, usage/example adjacency, parser-first routing |
| Metadata, names and init prerequisites | Fields/flags, actual schema cause and fallback, occupied target, directory suggestion; no new input interpretation |
| Content and source questions | Decode/schema/setup, metadata/association labels, typed violation path/keyword/guidance, question origins/locations/resources/constraints/reasons, supplied/saved values and multiline recovery |
| Add verification and remove selection | Direct and ordered groups, typed roles/occurrences/counts, aliases/bases/conflicts, unknown/ambiguous selection, exact-source-independent route |
| Edit/write/cleanup/reporting | No write, partial creation, staging failure/leftover, already created/updated, returned completion write/flush failure; one truthful state |
| Warnings | Duplicate discovery, failed observation and other audited warning families; retained semantic roles through final delivery, deduplication/order/best effort |
| Compact result sections | Added/Already present, Removed and answer-result headings bold cyan; typed dim counts, preserved item/order and plain wording, single-result status semantics |
| Native/exempt and opaque boundaries | Help, version, prompts/retry/Skip/cancel, dynamic question headers/provenance, progress, single-result status emphasis, library/external causes |

The accepted audit's migration sites include content/schema metadata and
association; question origin/location/resource/constraint/details/reason fields;
add conflicts and typed source/group headings; operation flags, completion,
staging and cleanup; remove matches/source groups; known parser choices,
conflicts, required-input and suggestions plus fallback outer labels; central
Tip/grouping; actual error/warning delivery; and compact result headings.
Help's native palette, usage/example syntax, severity headlines and invocation
gates are already consistent. Guided controls, source summaries, dynamic question
headers/JSON-entry prose and author-wait progress are intentionally native.
Library `Display` and external parser/schema/I/O payload contents remain opaque.
This is an accepted audit summary, not a claim that any migration or terminal
verification has finished. Preserve prose such as relative-base statements,
secondary-cleanup sentences and completion state without promoting it to labels.
Scoped/published AnswerKey display already escapes; explicitly avoid a second pass.

Cross-family conditions include direct/grouped multi-field context, related rows,
omitted labels, context before correction, narrow wrapping, ordinary Unicode and
hostile values; plain/styled equivalence; colour gates and every redirected stream;
first-output opening separation; streams, statuses, prompt eligibility and file
state. Normal and narrow real-terminal review complements captured tests.
Existing assertions forbidding all supporting ANSI must distinguish neutral
authored labels from prose/data, not simply be deleted. Preserve source ownership
and literal-empty-separator assertions.

**Alternative rejected:** snapshots or a label-name regex alone cannot detect
untyped warning flattening, omitted families or legitimate native exemptions.

## Risks / Trade-offs

- **Over-styling supporting content** → Style authored label fragments only;
  include hostile data and dynamic-count tests and native/status boundaries.
- **Dropping context or changing group ownership** → Compare semantic fixtures
  and plain bodies, retain four-space continuation checks and all independent
  failures, and place context before recovery explicitly.
- **Flattened warning delivery** → Test through final warning output, not just
  a body helper; preserve best-effort handling and ordering.
- **Overbuilding a layout framework** → Limit blocks/rows to current diagnostic
  needs; retain native help/control/status renderers and trusted syntax.
- **Regression guard blind spots or false positives** → Keep a family inventory,
  explicit narrow exemptions and an intentionally failing bypass example.
- **Mistaking approved product direction for implemented validation** → Verify
  unchanged failure, source-access and file-state semantics independently of text.

## Migration Plan

1. Carry the accepted production audit into durable dispositions and the family
   matrix. Record remaining coverage gaps and confirm concrete migration boundaries.
2. Refine the shared body and display-data contract, then integrate warning
   delivery and migrate relevant families. Preserve other working-tree changes.
3. Add/update maintained guards and family coverage without loosening prose/data
   safety or operational assertions. Review normal/narrow/plain terminal output.
4. Generalise the diagnostic reference and contributor checklist, replacing the
   orphan-only candidate explanation with the shared rule. Record the bounded
   predecessor refinement and actual verification limitations.

There is no persisted-data migration or deployment ordering requirement.
If implementation needs revision, revise the presentation increment only;
do not reset unrelated working-tree changes or “fix” data to fit the renderer.
Implementation and terminal execution evidence must be recorded separately,
including actual toolchains and unverified conditions.

## Open Questions

- Per-site verification closure, maintained guard/matrix file locations and
  concrete helper names are bounded implementation choices, not permission to
  weaken this contract.
- No unrelated design question is resolved. The shared question list records the
  bounded presentation refinement without marking separate validation or removal
  policies implemented.
