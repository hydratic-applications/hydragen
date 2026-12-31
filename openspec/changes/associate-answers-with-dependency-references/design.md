## Context

Local declarations store paths, but saved answers currently use names loaded from
those paths. This hides answer ownership from readers of the consumer alone and
prevents safe cleanup when a source is unavailable. The agreed model derives an
answer key from each declaration: exact local path, or versionless published name.

This is the prerequisite for `remove-layer-dependencies`. Both changes will be
implemented and reviewed in this branch and one PR, in that order. No new remote
support or rendering capability is implied.

## Goals / Non-Goals

**Goals:** Self-contained associations, stable published keys, consistent input
routes, explicit invalid-association errors, and value-preserving persistence.

**Non-Goals:** Automatic legacy migration, dual-key compatibility, path
normalization, published addition, upgrades, transitive answers, rendering, or a
new migration command.

## Decisions

### Derive one answer key from each stored declaration

Use the maintained schema-backed reference classification API. A local key is
the entire unchanged stored reference. A published key is the classified name,
including scope but excluding version, prerelease, and build metadata. Never
split unvalidated strings on `@` or add another reference/name grammar.

```yaml
dependencies:
  - ../shared-ui
  - design-system@1.2.0
  - "@team/tooling@2.0.0"
answers:
  "../shared-ui":
    variant: primary
  design-system:
    theme: dark
  "@team/tooling":
    lint: true
```

Call the derived string an **answer key** and keep it typed/separate from declared
layer name, stored reference, and resolved directory identity. Name remains useful
for prompts and results, but cannot identify saved local groups.

**Alternatives:** Names alone require source lookup. Full published references
make every upgrade rename the answer group. Per-dependency objects with embedded
answers would be a larger declaration-format change than needed.

### Separate structural validity from document-local association

The maintained schema defines an answer-key union by referencing its existing
`localReference` and `layerName` definitions. Question-ID and arbitrary-value rules
remain unchanged. Standalone inline/file maps use those same definitions.

A shared offline document-local check derives keys from all declarations,
rejects collisions even across different published versions with no answers, and
requires each saved group to match exactly one declaration. Dependencies need not
have an answer group. Empty outer/group objects remain structurally valid, but a
named empty group still needs a declaration.

Keep this check separate from JSON Schema shape validation and from filesystem,
cross-layer name/identity checks, and question-value/completeness checks. Run it
for complete layer manifest loading, reusable complete-document validation, and
final candidates, without reading dependency sources or rewriting data. Field-only
and standalone answer-map validation do not have dependency context; their callers
perform the applicable requested-source association checks.

An orphan group is a structured association failure, not an invalid question
answer. Keep locations/references escaped and retain bundled-schema setup errors
as a distinct failure class. Do not generate per-document schemas or normalize
accepted key spelling to simulate association.

**Alternative:** Allowing orphan groups preserves the ambiguity this change aims
to remove. Enforcing relationships through ad hoc field regexes duplicates schema
policy and still does not establish declaration ownership.

### Use effective stored references on every answer route

Question plans and answer insertions carry both display layer name and answer key.
Saved lookup, supplied inline/file lookup, completeness/conflict checks, JSON
Pointers, final-plan validation, and persistence all use the key. Prompts keep
declared names and question IDs; diagnostics include answer keys when identifying
configuration locations. Never reinterpret arbitrary nested answer data.

When add receives an alias for an existing local directory, it already retains the
original declaration spelling. Derive the key from that retained reference, not
from the newest argument. Repeated new aliases use the first retained reference.
Standalone supplied groups are restricted to effective requested keys, not every
declaration in the consumer. Preserve required/optional, skip, source-schema,
conflict, prompt-free `--answers`, and atomic-write behaviour.

**Alternative:** Keeping name-keyed supplied input but path-keyed saved data adds
two identity systems and makes scripts disagree with the layer manifest.

### Make compatibility explicit rather than guessing migration

This is a deliberate breaking prototype format change. Reject old local
name-keyed groups that no longer associate; do not read sources to migrate on load,
fall back to names, merge old/new groups, or discard values. Published versionless
groups remain valid when associated. A legacy name that now matches a published
declaration means that published dependency under the new format; documentation
must tell users to inspect mixed local/published cases rather than promise legacy
intent can be detected.

Document manual conversion of the outer local key only, preserving all nested
question IDs/values, and update saved layer manifests and supplied answer maps
together. For example, replace `answers.ui` with `answers["../shared-ui"]` only
after confirming that source association. Quote path keys in TOML (`[answers."../shared-ui"]`)
and published `@` strings in YAML as required by native syntax.

**Alternative:** Transparent source-based migration fails offline, can conflate
renamed sources, and makes read-only loading mutate or reinterpret user data.
An explicit migration tool can be designed separately if needed.

### Preserve version-independent association without promising compatibility

Changing a published version does not change the answer key. This does not make
old values valid against new questions; future upgrade work must define that
validation/reconciliation. Changing local reference spelling requires moving the
associated group explicitly. No automatic path rekey or version-update command is
introduced.

## Risks / Trade-offs

- **Existing local groups become invalid** → Mark breaking behaviour clearly,
  provide manual examples, never write on failed association.
- **Alias re-add loses access to answers** → Freeze the retained declaration key
  in the plan and test saved/supplied cases separately.
- **Published duplicate versions share a key** → Reject derived-key collisions
  offline before any source access or answer insertion.
- **Unarchived baseline specs still describe old keys** → This delta explicitly
  supersedes the implemented answer-container rule in `collect-direct-layer-answers`;
  archive that baseline before this delta if/when archiving is requested. Do not
  rewrite completed artifacts or introduce contradictory permanent specs.
- **Reference spelling is meaningful** → Preserve it exactly; require explicit
  answer-group moves when declarations are manually changed.

## Migration Plan

Implement schema/key derivation and offline associations, then collection/edit
integration, tests, help, and maintained docs. No automatic filesystem migration.
Document the breaking manual conversion before users run new binaries. Rollback
requires restoring old keys and using the prior binary; published keys need no
conversion. Implement removal only after this change's acceptance checks pass.

## Open Questions

No decision blocks this increment. Automatic migration tooling, future upgrades,
and transitive-answer identity remain deferred.
