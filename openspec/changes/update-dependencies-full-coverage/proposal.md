## Why

Hydragen's dependency report shows four outdated dependencies out of eighteen, and the user reports coverage of about 97%. Updating the dependencies and testing the remaining executable lines will reduce maintenance debt; a separate ongoing 90% minimum will strengthen the current 80% guardrail without requiring every future change to maintain 100%.

## What Changes

- Update all direct production, platform-specific, and development Cargo dependencies to accept their latest stable, non-yanked releases, including incompatible version-line upgrades, and refresh the lockfile. Review transitive updates and preserve intentional feature and safety choices.
- Migrate affected APIs without weakening schema validation, process cleanup, terminal interaction, serialization, or Windows behaviour.
- **BREAKING:** Require standard YAML type tags (`!!int`, `!!str`, or their standard expanded identities) rather than formerly accepted local/legacy aliases such as `!int` and `!str`. Reject those aliases with migration guidance; retain binary-data rejection.
- Adopt the latest JSONC parser's consistent limit of 512 nested containers, explicitly approved on 2026-12-28. Object-property frames no longer consume nesting depth, expanding accepted deep-object input and changing depth-error locations; strict token checks and schema validation remain.
- Add meaningful tests for reachable uncovered behaviour in the existing Linux coverage scope, using narrow deterministic failure injection where real environmental failures cannot be reproduced reliably. Review the residual inventory and explain invariant guards, platform-specific paths and test-failure-only lines without excluding them.
- Raise the ongoing total and applicable PR changed-line gates from 80% to 90% using validated integer counts. Following the user's explicit acceptance revision on 2026-12-28, replace the original exact-100% milestone with meaningful reachable-path testing and a reviewed residual inventory. Retain the existing report producer, measurement scope, independent gates, N/A rules, and main-only upload boundary; report actual coverage without claiming 100%.
- Update coverage documentation and record reproducible dependency, test, compatibility, and coverage evidence. Preserve the existing minimum supported Rust version unless an upstream requirement needs an explicit maintainer decision.
- Add a read-only GitHub-hosted Windows testing job for locked stable/MSRV builds and automated native tests, alongside the existing Linux checks. Interactive Windows console validation remains separate.

## Capabilities

### New Capabilities

- `cargo-dependency-currency`: Define the dependency-refresh acceptance criteria, compatibility safeguards, and evidence required for this maintenance increment.

### Modified Capabilities

- `code-coverage-ci`: Raise both ongoing applicable gates from 80% to 90%, require meaningful coverage improvements and reviewed residual evidence for this increment, preserve measurement scope and evidence validation, and align developer guidance.
- `layer-manifest`: Make standard YAML tag identities explicit, reject former local/legacy aliases with actionable correction, and adopt the approved JSONC container-depth rule.
- `test-ci`: Add native Windows compiler/runtime checks without replacing Linux tests or changing coverage scope.

## Impact

- `Cargo.toml`, `Cargo.lock`, affected Rust modules and tests, and potentially third-party notices.
- `scripts/coverage_gate.py`, `tests/coverage/`, coverage references and the README's existing development guidance.
- Existing coverage workflows and shared actions remain structurally unchanged unless a verified tooling compatibility adjustment is necessary. The Testing workflow gains a bounded Windows job, following the user's explicit approval.
- No new Hydragen command or layer dependency-upgrade feature; Cargo dependencies are distinct from dependencies declared in a layer manifest.
- No automatic dependency-update service, nightly/branch coverage, universal platform coverage claim, visibility change, publishing, or repository protection change.
- Reported percentages and live main-branch badges are observations, not proof of this branch's state. Completion requires fresh implementation-time evidence; main badges can update only after a separate main merge and service refresh.
