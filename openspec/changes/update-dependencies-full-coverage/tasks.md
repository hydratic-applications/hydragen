## 1. Establish the dependency and coverage baseline

- [x] 1.1 Record all direct normal, platform-specific, and development requirements, lockfile versions, enabled features, latest stable non-yanked releases, and upstream compiler requirements in a dated verification record. Review release notes for incompatible updates and explain existing exact pins.
- [x] 1.2 Run baseline locked stable and Rust 1.89.0 builds/tests and the separate Python coverage/MSRV helper suites; record tool versions and source state without changing measurement scope.
- [x] 1.3 Generate fresh Linux coverage with the existing workspace/all-targets producer, record covered/measured counts, and inventory zero-hit lines by module and behaviour. Distinguish this baseline from the reported main badge.

## 2. Refresh Cargo dependencies and migrate affected APIs

- [x] 2.1 Upgrade `jsonschema` to its implementation-time latest stable release and adapt validation APIs while preserving schema-owned constraints, offline reference handling, error attribution, and setup/content failure distinctions; run focused regressions.
- [x] 2.2 Upgrade `serde-saphyr` to its implementation-time latest stable release and migrate parsing/serialization APIs. Apply the approved standard-tag-only YAML compatibility change with source-located legacy-tag corrections, updated positive/negative regressions and migration guidance; preserve all other decoded-value, resource-limit, and canonical output contracts.
- [x] 2.3 Upgrade `process-wrap` and `windows-sys` to their implementation-time latest stable releases; adapt process/terminal APIs while preserving cancellation, bounded cleanup, and platform-specific safety.
- [x] 2.4 Refresh remaining direct resolved dependencies and compatible transitives, preserving intended pins/features; review the complete Cargo diff, upstream-constrained older transitives, duplicate dependency paths, and license/notices changes.
- [ ] 2.5 Verify upgraded locked builds/tests on stable and Rust 1.89.0 and relevant compile/runtime checks on Windows. Obtain a maintainer decision before changing compiler support if latest releases are incompatible; record unavailable platform evidence as incomplete.
  - Local stable/MSRV builds, full suites and Windows-target all-targets checks pass. Native Windows execution remains pending the separately authorised hosted run; this task is deliberately not marked complete.
- [x] 2.6 Add the approved independent GitHub-hosted Windows Testing job with locked stable/validated-MSRV builds/tests, read-only immutable checkout, native failure propagation and bounded execution; update workflow regressions and developer guidance while preserving Linux checks and separating manual console checks.

## 3. Improve reachable-path coverage and review residuals

- [x] 3.1 Regenerate fresh Linux coverage after dependency migration and refine the remaining zero-hit-line inventory into small behaviour-focused groups.
- [x] 3.2 Add assertion-driven unit/integration regressions for uncovered validation, decoding, formatting, and relationship logic identified by that inventory.
- [x] 3.3 Add deterministic tests for remaining uncovered filesystem, reporting, discovery, and process failure paths; use only narrow behaviour-preserving injection points where real failures are unreliable.
- [x] 3.4 Extend bounded pseudo-terminal tests for any remaining uncovered interaction, cancellation, or timing paths; retain real-terminal coverage, child cleanup, and colour-disabled output checks where relevant.
- [x] 3.5 Remeasure from fresh profiles, record positive actual covered/measured counts, and independently review the remaining line inventory with concrete reasons and testing limitations. Follow the user's 2026-12-28 acceptance revision: meaningful reachable-path tests and reviewed residuals replace exact 100%, without changing scope or claiming full coverage. Confirm no exclusions, skips, fabricated hits, or coverage-only production shortcuts were added.

## 4. Raise ongoing coverage enforcement to 90%

- [x] 4.1 Change the shared applicable gate predicate to exact integer `10 * C >= 9 * N` and update result wording to 90%. Preserve total-positive-count validation, changed-line N/A, producer independence, artifact validation, and main-only upload boundaries; do not enforce permanent 100%.
- [x] 4.2 Update policy regressions for exactly 90%, just below 90% despite rounding, full coverage, later 90–99% passing reports, independent gate failures, invalid evidence, and zero-line N/A. Retain real diff-cover and workflow safety regressions.
- [x] 4.3 Revise existing README/coverage reference/checklist guidance in place for the ongoing 90% policy. Keep the increment's revised acceptance separate and preserve accurate scope, optional tooling, live badge sources, and service limitations.

## 5. Verify and review the completed increment

- [ ] 5.1 Run final locked stable/MSRV builds and full tests, coverage/MSRV Python helper suites, relevant Windows checks, and fresh Linux report validation plus total/changed-line assessment using the CI path. Exercise a real PR comparison when available, otherwise record that limitation.
  - Final local compiler, helper, cross-target and coverage checks pass. Native Windows/real-console evidence and an actual hosted PR comparison remain unavailable; local PR simulation is recorded separately.
- [x] 5.2 Recheck direct dependency currency against current registry metadata and record final requirements/resolved versions, constrained transitives, source identity, commands, platform results, actual positive coverage counts and reviewed residual inventory. Do not treat a 90% gate pass alone as completion of the revised test-quality acceptance.
- [x] 5.3 Review changed CLI behaviour and documentation from a first-time reader's perspective; confirm foundations/glossary consistency, no implementation assets read OpenSpec, no unrelated product decisions changed, and no main badge, merge, publication, or unavailable verification is claimed.
