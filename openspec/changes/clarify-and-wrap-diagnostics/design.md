## Context

`Diagnostic` already carries explicit supporting rows, source groups and recovery.
Actual errors and warnings retain these roles through delivery. However,
`Presentation::diagnostic` treats only the first physical line as the headline,
and removal's `task_first` replaces the reason with a generic failed-action line.
Only trusted usage syntax currently receives `help::diagnostic_width()`.

Existing strings mix authored prose and escaped data. `Row::Field` values often
contain opaque library causes, and `Supporting::push` is not proof that all its
words are authored. Wrapping all strings, detecting quotes, or wrapping finished
ANSI output would lose literal boundaries. This change must improve reading
without changing interpretation, file access, validation or mutation.

The effective baseline includes unarchived `unify-diagnostic-context-presentation`,
`focus-operation-diagnostics` and `improve-help-presentation`, plus removal's
bounded prerequisites. Their unsynchronised deltas remain authoritative alongside
the maintained specifications. This change supersedes only single-headline,
recovery wording and compact prose wrapping details; it does not archive or
rewrite predecessors or their evidence.

## Goals / Non-Goals

**Goals**

- Explain a single failed action and its concise known reason together.
- Make useful recovery actionable for a first-time developer.
- Wrap authored compact diagnostic prose with readable hanging indentation,
  independently of colour, without changing literal or opaque text.
- Adopt the shared renderer throughout current compact diagnostic families using
  a finite inventory and explicit boundary decisions.

**Non-Goals**

No library error rewrite, generic rich-text framework, new dependencies by
default, native prompt/provenance/help redesign, result-status reflow, new checks
or commands, default-path changes, source reads for display, selection changes,
warning-policy changes, streams/exits changes, or write/delivery-safety changes.
Native rejection/cancellation frames and controls stay native.

## Decisions

### 1. Keep the known single reason in the severity headline

The shared model represents one logical headline, even when it occupies several
terminal lines. For one failure, supply the failed action and concise known reason
together when both are known; supporting paths, fields and opaque details remain
neutral. A concrete problem such as a missing layer manifest remains a useful
headline by itself. Do not force every family into “Could not…” boilerplate.
Independent causes in a batch retain counted, ordered source groups, not one
enormous action/reason sentence.

Keep a typed separate summary/body handoff (or equivalent explicit metadata) all
the way into final presentation. Today `Diagnostic::compose` flattens them and
`Presentation::diagnostic` colours only the first physical line. Merely inserting
newlines into summary before calling that old method is incorrect: it turns
headline continuations into neutral supporting content. The renderer lane must
change that shared boundary, not recover roles by splitting completed text.
Direct/native/opaque presentation callers keep explicit narrow handling.

For `RemovalError::Unknown` reached after established selection:

```text
Error: Could not remove 'layer-z': it is not a dependency of this layer.

  Tip: Check the layer name, or copy its entry from dependencies in 'layer.yaml'.

  No files were changed.
```

`layer.yaml` here means the actual selected filename, not a constant. YML/TOML/
JSON/JSONC use their selected names. Use shared layer-root display/base context
where needed, including nested invocation; do not substitute the invocation's
filename or require a valid destination name.

Match the typed Unknown variant and use the argument leaf directly. Replace the
generic `task_first` demotion using explicit authored action/reason composition,
not stripping punctuation, lowercasing a child's first character, or reading
English/ANSI. Other removal wrappers can carry a structured action and authored
cause clause from the adapter that knows the typed failure; retain opaque child
details as details. An uncertain cause stays uncertain. Completion failures
remain reporting failures with already-updated state, not failed removal claims.

### 2. Audit recovery, not just this example

Review current authored tips in the inventory below once the model API is stable.
Name an action and the actual file/field when useful and already known. For
source-independent removal recovery, say to copy an entry from `dependencies` in
the selected layer manifest; do not require readers to understand “exact stored
dependency reference”. An ambiguity tip can identify the listed entry to copy.
An unavailable identity still needs its actual cause and an alternative to
restoring sources. Do not add batch rules to a single unknown-selection tip.

Keep independently useful recovery: optional omission, saved-answer nonreplacement,
answer keys, inline/file no-fallback, schema setup/resource refusal, collisions,
native paths/permissions, decoder locations, staging inspection/cleanup and
already-completed state. Do not fabricate a more specific cause to simplify a tip.
No arbitrary word limit; concise means removing repetition, not necessary facts.
Changing prose is not a substitute for shared wrapping.

### 3. Add a small explicit text boundary, defaulting strings to opaque

Use a bounded text/run value in the CLI diagnostic model, with explicit authored
prose and literal atoms, or equivalent explicit methods producing that value.
Suggested handoff names are `DiagnosticText`, `prose`, `literal`, `line_break`
and `paragraph_break`; exact Rust names may follow local conventions.

- `prose` is explicitly authored text with word-boundary wrap opportunities.
- `literal` is one already-escaped indivisible atom: paths, commands, identifiers,
  flags, external values and opaque causes, including internal spaces.
- Semantic line/paragraph breaks are explicit or preserved within authored prose.
  They are not fixed-column breaks inserted to imitate wrapping.
- Existing `String` conversions and field-value methods preserve text as opaque
  by default. They do not certify escaping or make legacy strings safe to reflow.
  Explicit migration is required at each authored mixed prose/data site.
- Raw leaves still cross `diagnostic_text::display` exactly once. Existing escaped
  adapters, including `AnswerKey` Display, are not escaped again. Literal
  classification does not add an escaping pass or validate data.

Use the same text facility for headlines, authored supporting prose/field values,
group summaries, tips, help hints and authored state prose. Existing labels,
counts and source identities remain explicit roles. A field with an opaque
library-cause String keeps that value verbatim; an explicitly authored explanation
can opt into runs. Source identities remain literal even when they contain spaces.
Quotation is authored punctuation, not evidence used to discover atom boundaries.
Attach punctuation deliberately so wrapping does not orphan it.

Do not split by regex quotes, infer roles from English/colons/ANSI, or blanket-wrap
an assembled `.body()`/styled string. This is a compact composition extension,
not a Markdown parser or new text/layout dependency.

### 4. Resolve width at rendering, not canonical body composition

`.body()` and plain `Display` remain canonical unwrapped composition: no terminal
I/O, no width-dependent snapshots, no status prefix, and preserved authored
semantic breaks. Deliberate wording changes can change their text; wrapping alone
cannot. Actual compact rendering takes a resolved width, with an explicit-width
test seam. Production resolves it once using the existing help/diagnostic policy:
stderr terminal width, cap 100 cells, zero/unavailable fallback 100. Reuse that
policy rather than a new environment variable or separate cap.

NO_COLOR and dumb terminals do not disable available-width wrapping. CI/redirection
retain plain output and the same cap/fallback resolution rather than bypass prose
layout or depend on colour; when terminal size is unavailable use 100. Style gates,
opening separation and prompt gates remain separate.

Measure display cells using the existing console/Unicode-aware facilities (verify
wide and combining characters), never UTF-8 bytes or character count. Layout uses
unstyled runs; ANSI is applied after line placement and contributes zero cells.
No new dependency is required unless a concrete unsupported width case is found
and reviewed.

The compositor accounts for the whole visible row:

- Headline first line includes severity symbol/label; continuations hang beneath
  its message text and retain headline severity styling.
- Supporting prose starts two spaces in; nested group content starts four.
- Field/number/source labels consume their real visible width; value continuations
  hang beneath the value text, not the label or column zero.
- `Tip:` starts at the owning base/group indent; all its continuation lines start
  beneath its recovery text. Manual next-action lines keep that ownership.
- Blank paragraph/block separators are literally empty; no indent-only lines.

Styled and plain modes use the same word-break algorithm and content; the
decorative symbol's actual width is included, so line placement may differ only
where that additional prefix needs space. Colour-disabled output is not exempt.
Long literal/opaque atoms may exceed the budget truthfully. Move an atom to the
next eligible line when useful, but never truncate, rewrite, split internal spaces
or escape sequences, or loop while trying to fit it. Tiny widths must terminate.

Native `UsageSyntax` continues its clap-owned wrapping with the effective indent
accounted for exactly once. Trusted example commands retain their own atomic/native
layout; do not wrap them a second time as prose. The primary-source
[clap `Command::term_width` documentation](https://docs.rs/clap/latest/clap/struct.Command.html#method.term_width)
describes native help wrapping; it is not evidence that arbitrary diagnostics
automatically wrap. No new fetch is needed for this already-established boundary.

### 5. Finite production-family adoption

The wording/adapters lane must record a disposition and representative coverage
for each of these current sites, extending the maintained diagnostic family matrix
during implementation. This is the adoption checklist, not a claim of completion:

- `src/usage_errors.rs`: migrate authored summaries, suggestions, choices and help
  prose, including `src/usage_errors/facts.rs` and `catalog.rs`; preserve literal
  arguments and opaque clap fallback. Usage/examples stay native.
- `src/diagnostics/operations.rs`: migrate authored init/input/load/encode/edit/
  replacement/completion prose and tips; preserve parser/I/O payloads and state.
- `src/diagnostics/content.rs`: migrate authored metadata/schema/association prose
  and recovery; keep validator details, schema paths and escaped guidance opaque
  unless an existing typed authored source supplies runs.
- `src/diagnostics/add_verification.rs`: migrate authored direct/grouped dependency
  problems and tips; retain conflict identities, positions and existing causes.
- `src/diagnostics/questions.rs`: migrate authored answer-file/inline/question/
  collection diagnostics and recovery; preserve schemas, values and opaque details.
- `src/diagnostics/removal.rs`: migrate task-first single headlines, Unknown and
  other selection tips, grouped summaries and authored cleanup-warning prose;
  preserve selection facts, source-access bounds and completed state.
- `src/diagnostics.rs`, `src/diagnostics/io_context.rs` and
  `src/diagnostic_paths.rs`: migrate authored discovery/output/base prose reaching
  compact delivery; retain known path roles and literal paths.
- `src/diagnostic_body.rs` and compact `src/presentation.rs` boundaries: shared
  headline, state, recovery, grouping and error/warning delivery use one layout.
  Native help/prompt/provenance and result statuses are explicitly unchanged.

Every authored compact prose site in these families must either use the new
facility or have a concrete, narrow native/opaque disposition. A legacy String
default is necessary for safe migration but is not an excuse to leave known
authored prose unwrapped. Do not reauthor every error or library message: wording
changes target unclear headlines/tips; explicit runs supply layout elsewhere.
No blanket exemption for an entire file containing both prose and opaque values.

The parent's read-only audit reports 64 production correction assignments:
operations 27, questions 12, add verification 11, removal 7, content 5 and
diagnostics 2, plus the `missing_current` struct correction and parser Tip rows.
Reconcile these sites during adoption rather than treating that count as runtime
verification. Static text is not automatically prose-only: static tips contain
literal commands such as `hydragen init` and `--answers VALUE`. Preserve the
distinction between the four authored parser “Did you mean” fact kinds and opaque
fallback Suggested payloads. Explicit mixed runs apply to static as well as
formatted strings.

Priorities outside Unknown include removal's other typed known causes, vague
operation construct-repair guidance, dependency foreign-path/conflict tips and
question answer-key/path/alias/profile/resource explanations. Candidate single
headline clarifications include typed non-regular-file, blank-metadata and
directory-suggestion reasons; do not promote arbitrary opaque I/O details into
claimed known causes. Group causes remain readable neutral group content, not
crammed into the root severity headline.

Shared test helpers such as `diagnostic_body_support` currently assume first-line
punctuation/headline layout. Update them for a logical headline block rather than
weakening assertions or forcing every terminal comparison against `.body()`.
Styled/plain comparisons use deterministic actual rendering at the same width,
with visible prefix costs; canonical body assertions remain separate.

## Risks / Trade-offs

- Lost literal boundaries → opaque defaults, explicit mixed-site migration and
  hostile/literal-space tests; no quote heuristic.
- Headline continuations lose colour or become supporting details → model a
  logical headline before physical lines; test actual delivery.
- Wider labels leave little room → cell-based hanging indent and truthful atom
  overflow; never mutate data to force fit.
- A simplified tip omits independent recovery → retain family review and state/
  security tests, rather than replacing them with snapshots.
- Unsynchronised specs regress earlier decisions → full modified requirements
  inherit effective predecessor deltas; leave historical artifacts untouched.

## Migration Plan

1. Parent reviews artifacts against the authorized scope before implementation;
   this is an artifact review, not another user-approval gate.
2. Exclusive renderer lane: small text boundary, canonical/terminal separation,
   resolved-width handoff, shared layout and focused unit tests first.
3. Freeze that API/handoff, then migrate the finite caller inventory and clarify
   tips/headlines. Do not concurrently edit shared renderer files or build while
   workers edit. No subagents are spawned by this planning work.
4. Parent runs admitted stable/MSRV/lint checks and bounded terminal review after
   edits settle, preserves behavioural assertions, and records actual evidence.
   No implementation or tests may read OpenSpec artifacts as runtime assets.
5. No persisted-format migration or rollback mechanism is needed; this only changes
   display. Do not revert unrelated work or automatically commit/push/install.

## Open Questions

Product scope is resolved for this increment. Implementation must verify the
existing width primitive against wide/combining Unicode before claiming coverage;
any unmet case is a review item, not permission to add a dependency silently.
Broader terminal-font prediction and library/native-control reflow are deferred.
Runtime implementation and verification remain pending.
