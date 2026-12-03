## Why

Guided init currently ranks a developer's general identity ahead of every GitHub
organisation, even when the repository's configured remote points to one of those
organisations. Prefer the strongest relevant evidence: explicit project attribution
first, repository-specific context next, and developer-wide defaults after that,
without confusing repository ownership with authorship.

## What Changes

- Keep all directly declared project authors first, preserving their existing
  source and declaration order, whether they name individuals or teams.
- Promote an already discovered GitHub organisation when an unambiguous `origin`
  fetch remote in the init repository identifies it on the already selected host.
  Without a project author, initially select that organisation instead of a
  developer-wide identity; retain all other candidates and custom/Skip actions.
- Keep unsupported, ambiguous, unavailable, or mismatched remote context neutral:
  do not invent an organisation or suppress existing suggestions.
- Keep contacts tied to their actual source records. A ranking signal contributes
  no new name, email, URL, verified ownership, or claim of authorship.
- Reuse bounded local/GitHub preparation without new GitHub requests, permissions,
  per-field lookups, or wait budgets. Flag-only init remains discovery-free.
- Record the general relevance principle in the foundations and developer
  guidance, and preserve the primary sources and limits of the supporting research
  in this change's design. Update user-facing guidance when behaviour is implemented.

## Capabilities

### New Capabilities

None. This refines existing guided author discovery and selection.

### Modified Capabilities

- `cli-interaction`: Rank author choices by explicit project attribution,
  corroborated repository context, then general identity; distinguish those
  evidence types and preserve contact, safety, and automation boundaries.

## Impact

- Follows `extend-init-author-details` and `simplify-author-choice-labels` on the
  same branch. Its delta specifications use their composed author/contact behaviour
  as the baseline; this is a separate change, not an expansion of their completed tasks.
- Expected implementation areas: `src/author_discovery/`, Author initial selection,
  maintained fixtures, unit/route/actual-terminal tests, and README author guidance.
- No schema, layer manifest representation, CLI flag, dependency, or registry change.
- This is an observable guided-default change, not an attribution migration. Existing
  layer manifests and project files are never rewritten by discovery.
