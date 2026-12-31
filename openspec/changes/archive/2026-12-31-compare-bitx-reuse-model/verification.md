# bitx comparison verification

## Evidence checked — 2026-12-31

Primary sources were read during implementation; no bitx installation or combined
Hydragen/bitx execution was performed.

- [Introduction](https://bit.dev/docs/intro) and
  [units](https://bit.dev/docs/units): apps, services, and libraries have identities,
  APIs, independent versions, and dependents. Rust, Python, Java, and Kotlin support
  is labelled alpha; the units page says export to Bit Cloud for alpha languages
  is coming. The comparison does not enumerate languages or imply universal export.
- [Contracts](https://bit.dev/docs/contracts): source-based public API inspection
  and compatibility verdicts inform versioning; a review verdict retains uncertainty.
- [Development](https://bit.dev/docs/develop) and
  [fork](https://bit.dev/cli/fork): source development, optional package installation,
  and creation of a new unit from an existing one. Fork records the original
  unless `--no-link` is supplied; this is not evidence of Hydragen's
  contribution-only storage model.
- [Classic Bit](https://bit.dev/docs/classic/intro): reusable components, isolated
  development, and consumption through ordinary package imports.
- [CI and Bit Cloud](https://bit.dev/docs/ci): cloud library sharing and
  cross-repository checks are distinguished from local tooling and no-export CI.
- [Migration guide](https://github.com/Cocycles/bitx/blob/main/docs/migration-guide.md):
  native reimplementation of the Bit CLI with existing Bit workspace state.
  The guide still says Alpha while published release tags say beta; the comparison
  reports the exact release tag rather than asserting a uniform maturity status.

## Maintenance snapshot

All three GitHub API requests returned HTTP 200:

- [Repository metadata](https://api.github.com/repos/Cocycles/bitx):
  `default_branch: main`, `archived: false`.
- [Latest main commit](https://api.github.com/repos/Cocycles/bitx/commits?sha=main&per_page=1):
  [`bd9008f1f0b3d2a71b474dd0c53afb479a557b93`](https://github.com/Cocycles/bitx/commit/bd9008f1f0b3d2a71b474dd0c53afb479a557b93),
  committer timestamp `2026-12-30T21:56:53Z`.
- [Recent GitHub releases](https://api.github.com/repos/Cocycles/bitx/releases?per_page=5):
  newest returned publication
  [`v0.1.0-beta.7`](https://github.com/Cocycles/bitx/releases/tag/v0.1.0-beta.7),
  published `2026-12-29T09:58:06Z`. GitHub marks it neither draft nor prerelease,
  despite the beta tag. This snapshot is not an inventory of npm or other releases.

## Future maintenance-refresh handoff

The pending `automate-maintenance-snapshots` proposal names fourteen repositories.
Its eventual inventory needs to include `Cocycles/bitx` as an additional compared
repository, while retaining existing deduplication of tools sharing a repository.
No updater, schedule, workflow, or pending automation artifact was changed here.
The new maintenance entry is a manual dated observation.

## Acceptance review

- **Developer evaluates reuse options:** One bitx entry follows shared packages,
  using the four established comparison fields. Apps, services, and libraries
  explain the software-unit term locally.
- **Developer considers sharing project configuration:** The entry distinguishes
  packaging files from placing and composing them, acknowledges source/fork
  workflows, and gives coding-agent rules as a concrete layer use case.
- **Available functionality versus goals:** Primary-source links support the
  factual claims; Bit Cloud features are attributed separately. Rendering and
  contribution capture are explicitly unimplemented, not proven advantages.
- **Developer considers both tools:** A library/project-content split is an example,
  not a ban on layers sharing code. The text names ownership and edit-preservation
  concerns, different graphs/versions, and unverified workspace integration.
- **Maintenance available/unavailable:** All required maintenance sources were
  available. The dated entry records facts without inferring broader maintenance
  status. The unavailable-evidence fallback was not needed; no evidence was
  fabricated or inferred from commit age.
- **First-time reader:** Reviewed the full entry alongside adjacent comparisons.
  Replaced “preservation policy” with concrete tracking-file and edit-preservation
  consequences. Existing foundations explain APIs and contributions; the entry
  supplies its own use case and availability caveat without relying on this chat.

## Scope and limitations

Only the new foundations entry and its source-reference definitions alter maintained
product documentation. The guiding values, other comparisons, README, glossary,
and open design questions are unchanged. This editorial conclusion adds no new
product mechanics, so no question-list resolution or glossary definition is needed.
The existing shared-project-files scenario already covers the agent-rule example.

No Rust build or test suite was run: this change adds no runtime code, schemas,
dependencies, or implemented integration. Source review is not a functional test of
bitx or proof that both tools work together.

## Executed checks

- `openspec validate compare-bitx-reuse-model --strict`: passed.
- `git diff --check`: passed.
- A read-only Python check confirmed that all ten new reference links resolve to
  definitions, every new definition is used, and removing only the new entry and
  definitions reproduces `HEAD:FOUNDATIONS.md` exactly.
- All ten linked primary-source destinations were fetched successfully: seven
  documentation pages during evidence review and the repository, exact commit,
  and exact release pages during final link checks (HTTP 200).
- `git status --short` showed only `FOUNDATIONS.md` modified and this new OpenSpec
  change directory untracked. No unrelated working-tree changes were altered.
