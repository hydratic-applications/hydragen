## Context

The reported invocation was `hydragen init` in
`/Users/Leyton/Developer/Personal/hydragen-tests/HT001`. Init already extracts the
final component with `Path::file_name()`, but validates it before opening Name.
`HT001` fails because of its uppercase letters, not its digits. The diagnostic
prints the whole directory path and the complete schema naming description,
making both the candidate and the reason unclear.

This behaviour followed the specifications and AGENTS.md before this change; it is not a
panic or a path-extraction bug. This change deliberately replaces that policy.
It addresses the init-default and diagnostic aspects of design question 9 and
the CLI experience concerns in question 10, without reopening naming syntax,
registry design, repository boundaries, or other unresolved product questions.

## Goals / Non-Goals

**Goals:**

- Keep guided init available when the directory cannot supply a good suggestion.
- Offer predictable names such as `HT001` → `ht001` and `My_Project` → `my-project`.
- Suggest `cafe` for `café` through limited Latin accent removal, treating equivalent
  composed and decomposed spellings consistently.
- Explain an actual failure and its correction without unrelated rules.
- Keep automation deterministic, explicit user input unchanged, and schema
  validation authoritative.

**Non-Goals:**

- Allow uppercase layer names, change digit support, rename directories, or
  migrate existing layer manifests.
- Transliterate arbitrary scripts, use compatibility character substitutions,
  infer meaning from punctuation, invent names, truncate long names, or cover
  every possible directory spelling.
- Add background name discovery, network access, or an exhaustive
  rewrite of every diagnostic family.

## Decisions

### Treat directory names as suggestion input, not explicit metadata

Extract only the native final path component. Never use the parent path, account
identity, project author, or entire absolute path as a candidate.

Use a small deterministic transformation:

1. Require a losslessly decoded UTF-8 component.
2. Remove Latin accents only where canonical Unicode decomposition yields an ASCII
   Latin letter with accent marks. Canonical decomposition separates equivalent
   spellings into the same letter-and-accent sequence; it is not a general
   pronunciation-based transliteration. Accept both precomposed letters such as
   `é` and equivalent decomposed sequences such as `e` followed by a combining
   acute accent. Remove only accents attached to supported Latin letters, not
   standalone marks or arbitrary symbols. Do not use compatibility decomposition
   to substitute ligatures or other characters.
   Preserve evidence about each original character and where accents attach,
   rather than applying whole-string canonical decomposition and dropping all
   combining marks. A supported accent is a combining mark that Unicode's
   maintained composition data can combine with an ASCII Latin letter. A
   precomposed letter must decompose to an ASCII letter and one or more such
   accents, then canonically recompose to that original character. An original
   combining mark must follow an ASCII or supported precomposed Latin letter
   (possibly through other supported accents) and decompose entirely into supported
   accents. Digits, dots, spaces, underscores and hyphens break attachment.
   Standalone marks, variation selectors, enclosing/keycap marks and unrelated
   script marks are not discarded. Original canonical symbols such as Kelvin
   (`K`) and Angstrom (`Å`) signs are not Latin-letter evidence even though
   canonical decomposition can yield a Latin letter; the round-trip rule rejects
   them. This deliberately limited policy is not a promise to fold every
   canonically equivalent symbol.
3. Require the remaining component to contain only ASCII letters, digits, dots,
   underscores, hyphens, and ordinary ASCII spaces. Remaining unsupported
   characters, including tabs, controls, non-Latin scripts, and scope punctuation,
   mean no suggestion for the entire component; never discard those characters
   to salvage a partial name.
4. Remove surrounding ordinary ASCII spaces and lowercase ASCII letters.
5. Replace each consecutive run of underscores and ordinary spaces with one
   hyphen. Preserve existing dots and hyphens; do not split CamelCase or acronyms.
6. Require at least one ASCII letter or digit in the candidate as a usefulness
   heuristic, then validate the complete candidate through the maintained schema.
   A content failure means no suggestion, never a partially valid default.

These are suggestion rules, not a second layer-name grammar. Explicit names such
as `my_project`, `@team/name`, and even a schema-valid punctuation-only name retain
their existing acceptance rules. The heuristic does not reject them.

Examples: `HT001` → `ht001`, `My_Project` → `my-project`, `My Project` →
`my-project`, `Café` → `cafe`, `Crème_Brûlée` → `creme-brulee`, `São Paulo` →
`sao-paulo`, `123` → `123`, and `my--project` → `my--project`.
`東京-project`, `straße`, `.hidden`, an overlong name, a component containing
control characters, and a path without a final component provide no suggestion.
Do not remove unfamiliar characters, strip forbidden leading punctuation,
truncate, or substitute a fallback word.

Use maintained Unicode-normalisation data rather than an ad hoc accent-replacement
table. The implementation selects `unicode-normalization` 0.1.26 (declared minimum
Rust 1.36), with `tinyvec` 1.13.3 (README minimum Rust 1.47); both are below
Hydragen's Rust 1.89 baseline. Locked offline minimum-version checks and local
binary/startup observations belong in the verification record, not a general
performance guarantee. Dependencies are downloaded by Cargo, not vendored.
The former's `(MIT OR Apache-2.0) AND Unicode-3.0` license requires the Unicode
notice as well as a code-license alternative; tinyvec offers
`Zlib OR Apache-2.0 OR MIT`. See [targeted dependency notices](../../../THIRD_PARTY_NOTICES.md#unicode-data-for-directory-name-suggestions).
The library choice is an implementation detail, not a broader transliteration policy.

Alternative: showing raw `HT001` as an Enter-accepted default would knowingly
offer invalid metadata. Lowercasing the suggestion instead avoids an unnecessary
error/correction round trip while retaining uppercase directory names.

Alternative: omit every non-ASCII suggestion. User review found this too
conservative for straightforward accent removal such as `café` → `cafe`.
Conversely, arbitrary transliteration or dropping every non-ASCII character can
discard meaningful name content; keep that out of scope.

### Make absence of a suggestion a normal guided state

Represent suggestion availability explicitly, separately from failures preparing
the schema or accessing the current directory. Guided collection accepts an
optional default. With one, Enter accepts the displayed candidate. Without one,
Name is an empty required prompt with no fake placeholder/default; empty submission
receives concise required-field feedback and stays at Name.

No warning, failure headline, or extra confirmation is needed merely because no
suggestion exists. Keep repository-location and occupied-path checks before the
session. Schema setup failures remain fatal before prompts or discovery.

Start author preparation once after those checks and suggestion derivation,
whether the suggestion is present or absent. Name retries and an empty required
Name do not restart it. Preserve all existing preparation/wait deadlines, cleanup,
source ordering, privacy rules and prompt ownership.

Alternative: defer opening guided setup until a valid directory default exists.
That is the current problem and prevents the user supplying the missing answer.

### Reuse the candidate in automation without opening questions

For flag-only init with omitted `--name`, use the same validated transformed
candidate. This includes `--format` alone, explicit non-interactive use, CI, and
redirected streams. If absent, require `--name` and explain why that directory
cannot supply a suggestion, using the basename where useful. Do not initiate
guided fallback or author discovery.

An explicit `--name` bypasses suggestion derivation. Validate it unchanged; reject
`--name HT001` with uppercase-specific feedback rather than rewriting it.
Document the automation default change because existing scripts may previously
have relied on uppercase/underscore directory behaviour.

Alternative: make transformations guided-only. That would give omitted names
different meanings across routes and make `--format` alone unexpectedly fail in
an otherwise easy-to-name directory.

### Explain known causes after schema rejection, without duplicating validity

Keep content acceptance exclusively in `schemas/layer-manifest.schema.json`.
The existing approved-name-policy fingerprint already gates friendly name
guidance. Extend the schema-backed diagnostic facts so an approved, recognised
failure can identify applicable causes, such as uppercase letters, spaces,
unsupported characters, forbidden leading punctuation, excess length, or malformed
scope structure. Do not introduce another acceptance regex or decide validity
from those explanations.

Derive reasons from structured schema failures and their rejected values under
the approved policy. Do not parse English errors. Preserve a useful structured
fallback if the schema policy is unfamiliar, its approval is stale, or the
specific cause cannot be established. Never misreport a setup failure as invalid
input. Test that diagnostic classification cannot change acceptance and that a
changed schema does not retain stale policy-specific explanations.

For a name whose only problem is uppercase letters, use wording equivalent to:
`Name contains uppercase letters. Use lowercase letters.` Guided feedback stays
editable and uses prompt terms; flag-only feedback identifies `--name`. If more
than one known constraint fails, report the applicable causes concisely, not
every rule in the schema. Do not claim one correction is sufficient if other
known failures remain.

Generalise the product requirement, not just this string: all CLI errors explain
the concrete known problem and useful next action, include only relevant rules
and context, and remain truthful when the cause is uncertain. Preserve shared
layout, meaningful path context for actual filesystem failures, safe escaping,
streams, exit statuses and write-state reporting. No per-command renderer or
full-repository diagnostic redesign is required for this increment.

### Integrate the product lesson without expanding the foundations into a manual

At implementation, refine the existing DX value with relevant, cause-specific
feedback and best-effort suggestions that do not block entering an answer.
Extend the everyday-development scenario with `HT001`, `café`, and the distinction
between the directory's spelling and a suggested layer name. Explain why a
straightforward accent conversion is useful without promising guesses for
unfamiliar text. Keep exact transformations and validation mechanics here and in
specifications, not in the foundations.

Update AGENTS.md to replace the specific unchanged-default/early-failure rules
and add diagnostic relevance to the new-error review. Update docs/cli-diagnostics.md
and the existing README explanation rather than appending a history of the fix.
No glossary term is needed: directory, layer name, default and suggestion already
have ordinary meanings. Historical archived designs remain unchanged.

Keep the maintained `layer-manifest` requirement `Init content validation uses the
maintained schema` consistent with these decisions. Its directory-default scenario
previously required unchanged input and early failure, so this change carries a
fourth capability delta replacing that prerequisite with validated suggestions
and route-specific fallback. Field and whole-candidate schema validation, direct
library validation before filesystem access, and unchanged explicit values remain
required. This is a consistency repair, not a new content grammar. The interaction
mode requirement's documented omitted-name default must refer to the same
suggestion policy without changing mode selection.

## Risks / Trade-offs

- A transformed directory name is not necessarily the intended layer name →
  show it as an editable guided default, preserve explicit overrides, and
  document deterministic automated use.
- Normalisation can map different directories to the same suggestion →
  do not promise unique names or add registry lookups; existing relationship-name
  checks still apply. Accent removal is useful for suggestions, not a claim
  that accented and unaccented names have the same identity.
- Underscores are valid explicit names but become hyphens in inferred defaults →
  document that this is a suggestion convention, not a new validity restriction.
- Overly clever conversion can hide meaning or encoding problems → abstain rather
  than perform broader transliteration, drop unsupported characters, truncate,
  or guess; discard only supported Latin accents.
- Broad rule dumps can return through generic adapters → test uppercase-only,
  mixed-cause and unknown-policy feedback together in guided/plain/styled routes.

## Migration Plan

Implement this as one focused increment with the delta specifications and
behavioural tests. Sync maintained specifications and contributor guidance when
the behaviour is implemented, not by pretending the existing binary already
supports it. No layer manifest migration is needed. A rollback restores the
prior default-selection behaviour without touching previously created files.

## Open Questions

User review approved the transformation, use of the same candidate in flag-only
execution, and the limited Latin accent-removal refinement. No product decision
blocks implementation of this increment. Broader transliteration, naming-style
preferences and configurable suggestions remain deferred.
