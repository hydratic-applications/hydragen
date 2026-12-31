## Why

Layer repositories need a recognisable badge showing the Hydragen versions they
declare support for. Public and private repositories both need easy installation,
without giving a public badge service access to private source or making authors
maintain inconsistent support statements.

Public sources can supply the declaration directly to Shields. Private sources
and JSONC need the declaration encoded in the README image URL instead. For that
copied text, local refresh and read-only CI checking let the layer manifest and
matching badge land together in one pull request. Optional GitHub enforcement
can make that check required without relying on a later corrective bot commit.

## What Changes

- Use the supplied molecule icon unchanged, standard Shields typography, the
  label `Hydragen`, and the full layer manifest `hydragen` declaration. This is
  declared support, not a layer release version, test result, or certification.
- Support `flat` (default), `flat-square`, `plastic`, `for-the-badge`, and `social`.
  Approve the cyan icon, white text, and `#20262e` backgrounds where supported;
  retain native social presentation and document contrast/casing limitations.
- Use dynamic public Shields routes for YAML/YML, TOML, and JSON. Use a
  **stored-text badge** for private repositories and public JSONC: the requirement
  is a query parameter in a Shields URL, not a committed/generated SVG.
- Explicitly permit sending badge requirement, icon, and presentation parameters
  to Shields. Do not send private source bytes, private source URLs, or credentials.
- Offer default-No badge installation during eligible guided init, after
  Description and before format. Preserve flag-only/unattended init and ordinary
  non-opted-in operations.
- Add the action-first command surface:
  - `hydragen repo install badge [--require-check]`: install or safely reconcile;
    optionally ensure the GitHub check is required.
  - `hydragen repo refresh badge`: refresh only an existing stored-text badge URL.
  - `hydragen repo check badge`: check consistency without edits or network access.
  `repo`, `repo install`, `repo refresh`, and `repo check` require a child.
  There is no `--refresh-only` mode, generation command, or compatibility alias.
- Share installation between init and the explicit command. Automatic installation
  remains GitHub.com-only at a confirmed working-tree root with a safe `origin`.
  Use authenticated `gh` first, then bounded anonymous metadata fallback; preserve
  unknown visibility and short cancellable waits with native cliclack indicators.
- Find READMEs in GitHub's `.github/`, root, then `docs/` order. Join an existing
  introductory Markdown/HTML badge group, otherwise place after the title, and
  create a missing README with a sensible heading.
- For uncertain placement, offer explicit best-effort retry or a manual
  copy/edit/check handoff, not noisy filename/title/placement menus. After managed
  writes, manual verification can warn, retry, or continue without blocking;
  an unverified README is not reported as a complete installation.
- Stored-text installations add a thin caller of a pinned public reusable
  **read-only check** workflow. Developers refresh locally and include the README
  change in their PR. There is no automatic writer, bot commit, or SVG renderer.
- With separate explicit consent, configure a narrow additive GitHub ruleset
  requiring the badge check on the default branch. Use existing authorised
  access; do not require a prior successful run or a second PR. Permit branch
  creation, add no bypass or unrelated protections, and distinguish configured
  enforcement from verified execution.
- Make repeated operations idempotent. Omission of `--require-check` never removes
  enforcement, inspects its health, or re-prompts on a complete repeat. Preserve
  existing workflow pins; document manual upgrades and defer upgrade machinery.
- Capture Leyton Blackler's approved narrow badge-artwork permission and provide
  concise README adoption guidance plus focused badge and brand references.

## Capabilities

### New Capabilities

- `layer-support-badges`: Badge identity, native styles, public dynamic and
  stored-text delivery, privacy boundary, and approved artwork use.
- `repository-badge-installation`: Shared GitHub eligibility, mode planning,
  README discovery/insertion, manual handoff, and safe local installation.
- `repo-commands`: Required-child namespaces; install, refresh, and check tasks;
  scoped flag authority; unattended execution; repeat and partial outcomes.
- `badge-consistency-checks`: Shared local declaration/URL checking and refresh,
  reporting-only validation, and read-only reusable CI.
- `badge-check-enforcement`: Separately authorised, immediate, additive GitHub
  required-check configuration and truthful remote-state handling.

### Modified Capabilities

- `readme-badges`: Downstream adoption, refresh/check/enforcement instructions
  separate from Hydragen's existing project-status header.
- `layer-initialization`: Narrow consented README/CI and separately consented
  enforcement exceptions while preserving exclusive layer manifest creation.
- `cli-interaction`: Eligible offers, quiet repetition, bounded loading, manual
  handoff, nested help/errors, and accurate local/remote outcomes.

## Impact

- Implementation adds maintained branding, URL/README helpers, shared validation
  paths, reusable check-workflow assets, tests, and documentation outside
  `openspec/`. Executable code/tests must never load these planning artifacts.
- Stored-text viewing depends on Shields; local refresh/check are offline.
  Public dynamic extraction is not Hydragen validation and may be cached.
- Initial installation retains operational eligibility checks. Reporting-only
  refresh/check can inspect valid declarations excluding their executing version;
  this does not weaken init/add or other operational layer processing.
- Init gains scoped local edits only after badge consent. Remote ruleset changes
  require an additional explicit opt-in. No command stages, commits, pushes,
  enables Actions, initiates login, changes visibility, or expands permissions.
- Required checks may constrain direct pushes. Admin access, GitHub plan support,
  Actions policies, and first-run acceptance are prerequisites, not guarantees
  established by writing workflow YAML.
- Published Cargo tooling and tagged public reusable-workflow availability are
  shipping prerequisites. This planning update authorises no publication, release,
  implementation, settings mutation, or executable compatibility assessment.
- Application must validate the final runtime contracts and retain the separate
  release-workflow obligations. The coordinated pre-1.0 policy no longer requires
  per-increment assessment records or version bumps; do not restore the retired
  top-level assessment ledger or evaluator.
