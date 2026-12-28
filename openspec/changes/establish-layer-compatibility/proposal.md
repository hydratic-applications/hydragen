## Why

Layers cannot currently declare which Hydragen versions support their meaning, so
an older or newer CLI can accept data without understanding the behaviour a layer
expects. Establish the declaration and development safeguards now, while explicitly
avoiding backward-compatibility obligations before 1.0.0, so stable compatibility
does not depend on remembering to add enforcement later.

## What Changes

- **BREAKING:** Require a `hydragen` string in every layer manifest. Reject
  missing, invalid, or unmet requirements without prompts, writes, fallback, or a
  force/ignore route.
- Use the short key `hydragen` to distinguish supported CLI versions from
  compatibility between layers. The initially implemented `compatibility` key
  is not an alias and is not migrated automatically.
- Define a small, explicit version-requirement language: exact `=0.4.2` and bounded
  `>=1.4.2 <2.0.0` requirements, with documented prerelease and build semantics.
  This does not change exact versions in published dependency references.
- Generate compatibility automatically during init: exact for development or
  prerelease builds; the running release through the rest of its major line for
  stable releases. Add no compatibility prompt or override flag.
- Apply shared, offline checks before version-sensitive layer interpretation and
  preserve add's direct-only verification, existing diagnostics, and safe writes.
- Establish the release policy: no preservation or migration commitment for
  development versions; compatible patch/minor releases from 1.0.0; deliberate,
  reviewed breaking changes require a major release.
- Require concrete compatibility assessments from developers and agents. Build
  and test the stable-contract harness and versioning checks now, activating
  historical preservation automatically at the stable boundary.
- Define the first-stable baseline, trusted-baseline checks, and an invocable
  release-readiness check. Record future publishing integration as an explicit
  follow-up, without designing or implementing a release workflow.
- Document ordinary maintenance: leave declarations alone for compatible CLI
  updates, raise the minimum when adopting newer capabilities, and deliberately
  review broader support.
- Complete a bounded test-reliability prerequisite found during final validation:
  separate author-selection/UI assertions with controlled, ready discovery data
  from collector and deadline-policy checks. Preserve the original guarantees,
  real collector/CLI wiring and persistence coverage without changing production
  deadlines, weakening expectations or treating diagnostic passes as a fix.

## Capabilities

### New Capabilities

- `layer-compatibility`: Required declaration syntax, automatic init defaults,
  offline enforcement, and clear unsupported-version diagnostics without bypass.
- `hydragen-versioning`: Development/stable policy, agent assessments,
  stable-contract evidence, release-readiness checks, and the future publishing
  integration obligation.

### Modified Capabilities

- `layer-manifest`: Require compatibility through the maintained schema and gate
  version-sensitive loading; include the field in canonical presentation.
- `layer-initialization`: Include generated compatibility in otherwise minimal
  output while preserving input routes, prompts, and file-creation safeguards.
- `layer-dependency-addition`: Require supported current and direct local layers
  before questions or mutation, including semantic repeats.
- `test-ci`: Exercise the enforcement machinery during development and apply the
  stable evidence checks automatically when relevant.

## Impact

- Implementation will affect `schemas/layer-manifest.schema.json`, shared loading,
  init metadata/encoding, direct verification, diagnostics, tests/fixtures,
  repository check scripts, and the existing test workflow.
- Existing development layer manifests and maintained fixtures/examples need
  explicit declarations. No automatic migration or legacy loading is introduced;
  archived OpenSpec artifacts remain unchanged.
- Agent guidance, OpenSpec artifact guidance, the glossary, foundations, README,
  and focused compatibility/versioning references need coordinated updates during
  implementation. This proposal does not claim those behaviours are implemented.
- Historical contract assets and executable assessment data must live outside
  `openspec/`. No source, test, or script may load planning artifacts.
- No registry access, dependency resolution, tool download, new Hydragen command,
  version switcher, release/publishing workflow, or release itself is included.
