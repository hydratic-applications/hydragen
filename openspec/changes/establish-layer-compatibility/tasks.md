## 1. Policy and assessment foundations

- [x] 1.1 Add `docs/versioning.md` defining development freedom, the 1.0 boundary, stable patch/minor/major contracts, prereleases, and limits of automated evidence.
- [x] 1.2 Add concise mandatory compatibility-review obligations to `AGENTS.md` and a compatibility-impact requirement to OpenSpec design guidance; prohibit unilateral major bumps or weakened expectations to hide failures.
- [x] 1.3 Define maintained structured assessment records and their schema outside OpenSpec, including impact, rationale, affected contracts, and non-executable evidence references; add this increment's development assessment.

## 2. Shared declaration and version semantics

- [x] 2.1 Extend the maintained layer manifest schema with required `hydragen` and shared exact/bounded expression definitions, reusing the exact-version grammar; leave published reference policy unchanged.
- [x] 2.2 Implement schema-backed expression extraction and semantic bound ordering, with a shared precedence comparator and typed content/setup/mismatch failures, without a second acceptance grammar.
- [x] 2.3 Centralise the build-supplied running version and checked init-default generation; provide pure synthetic-version tests without a production runtime override.
- [x] 2.4 Test complete/partial versions, leading zeroes, whitespace, unsupported operators, equal/reversed bounds, numeric ordering, prereleases, build metadata, and next-major handling.

## 3. Operational loading and initialisation

- [x] 3.1 Separate early root/compatibility validation from complete content validation and question compilation; keep content-only validation distinct from operational eligibility.
- [x] 3.2 Enforce running-version support through shared operational load and direct-verification paths before question interpretation, preserving setup errors, selected-file priority, warning information, and source attribution.
- [x] 3.3 Generate compatibility for guided, flag-only, and direct-library init without another prompt/flag; validate the complete generated candidate before existing exclusive creation.
- [x] 3.4 Extend canonical root order and encoder coverage with compatibility after identifying metadata and immediately before dependencies, preserving TOML syntax groups and exact decoded values.
- [x] 3.5 Update maintained valid fixtures and expected init output across all formats; retain purposeful missing/invalid negative cases and do not modify archived artifacts.
- [x] 3.6 Test older/newer/development/prerelease mismatch paths, early rejection before unfamiliar question compilation, library boundaries, help/version/usage early exits, no fallback, and no unintended writes.

## 4. Add safety and diagnostic experience

- [x] 4.1 Enforce checks for current layers, existing direct local dependencies, and requested targets, including repeats, answer-only and formatting-only updates, without transitive traversal or registry access.
- [x] 4.2 Preserve destination compatibility text in exact decoded-change proofs and canonical replacement; test batch atomicity, no staging on failure, and unchanged sources.
- [x] 4.3 Integrate missing/malformed/empty/mismatch/setup diagnostics into shared typed composition with accurate source/file/version/recovery and operation state; do not add warning-only or bypass routes.
- [x] 4.4 Add captured-output family tests for direct and grouped failures, duplicate warnings, escaping, plain/NO_COLOR/CI output, no prompts and empty success output on refusal.
- [x] 4.5 Review bounded actual-terminal init/add sessions together at representative widths for clarity, beauty, enjoyment and ease of use; verify no new prompt, banner, success line or workaround suggestion.

## 5. Stable-contract harness and release-readiness evaluator

- [x] 5.1 Add a bounded maintained candidate corpus/index and executable semantic contract harness under `tests/compatibility/`, with schema-validated metadata and no OpenSpec or historical-binary dependency.
- [x] 5.2 Implement development, first-1.0, same-major and major-transition evaluation, with automatic version activation and a nonempty first-stable baseline requirement.
- [x] 5.3 Support independently supplied immutable baseline context and accumulated stable cases; reject missing/malformed/empty evidence and candidate-side replacement of historical expectations.
- [x] 5.4 Implement the offline repository check entry point for PR assessment validation and release readiness, including package/executable identity and aggregation of impacts since the previous stable release.
- [x] 5.5 Distinguish prerelease target assessment from full final-artifact readiness; reject fake runtime versions, widened frozen declarations, and mismatched final package/binary identities.
- [x] 5.6 Add synthetic-history tests for development freedom, exact 1.0 activation, empty first-stable corpus, lost later-minor features, insufficient version bumps, major transitions, prereleases, tampered evidence, and identity failures.
- [x] 5.7 Test assessment discovery/validation against a trusted base, justified none classifications, development classifications, support-policy changes, and no per-PR version-bump requirement.

## 6. Current CI and future release handoff

- [x] 6.1 Wire current candidate, synthetic stable, and helper checks into normal CI with bounded execution and trusted-base context, preserving existing stable/MSRV, coverage independence, and checkout/permission safeguards.
- [x] 6.2 Add and test the stable-context CI path now; absence of required stable evidence must fail rather than skip, while real 0.x needs no historical development baseline.
- [x] 6.3 Document local/check invocation and the separately pending publishing acceptance criteria; preserve the shared release-planning item without creating a release workflow or claiming publication is already gated.

## 7. Developer documentation and verification

- [x] 7.1 Add focused layer-compatibility guidance covering syntax, generated defaults, declared versus tested support, ordinary updates, deliberate broadening, mismatch recovery, and the old-binary/bootstrap limitation.
- [x] 7.2 Update existing README examples/help, glossary definitions and foundations with the agreed product policy; keep workflow details in agent/versioning guidance and link glossary cross-references correctly.
- [x] 7.3 Review all revised documentation as a first-time reader, reconcile current unarchived specifications, and retain pending release mechanics and graph/migration questions without implied implementation.
- [x] 7.4 Run the full relevant Rust/helper suites on stable and declared MSRV, package/asset-independence checks without OpenSpec, and the new evaluator's development/synthetic-stable paths; record evidence and limitations.
- [x] 7.5 Validate this OpenSpec change and review the complete diff for unintended code, archive, release, or compatibility-policy changes before implementation sign-off.

## 8. Coverage-preserving author-discovery test repair

- [x] 8.1 Map every assertion in the three implicated terminal tests to retained controlled-UI, collector, production-wiring/persistence and deadline coverage; independently review the plan before implementation.
- [x] 8.2 Implement known-ready terminal selection/presentation cases using existing test-only source preparation, preserving exact defaults, labels, widths, navigation, actions and selected values.
- [x] 8.3 Preserve or add collector and real CLI/persistence coverage for the affected guarantees; keep test seams out of production and add a schema-valid assessment for the bounded increment.
- [x] 8.4 Retain or add deterministic deadline/fallback, late-publication, freeze, cancellation and cleanup regressions without larger production limits, warm-ups, retries or weaker assertions.
- [x] 8.5 Validate the repaired targets on stable/MSRV and independently review the complete coverage map and diff before resuming final uninstrumented validation.

## 9. Use the user-selected `hydragen` key

- [x] 9.1 Record the naming decision, compatibility impact and scoped implementation plan; obtain independent review before implementation.
- [x] 9.2 Rename the required root key to `hydragen` throughout schema, runtime, generated output, diagnostics, fixtures and checks without adding an alias or changing version/safety rules.
- [x] 9.3 Update maintained explanations and active specifications; test old-key-only refusal and preservation of unknown extras and literal data.
- [x] 9.4 Validate stable/MSRV suites, helper/evaluator and no-OpenSpec package paths, review actual terminal wording and independently approve the incremental diff and evidence.

## 10. Integrate latest main and publish the PR

- [x] 10.1 After the current validation/review passes, create a scoped local checkpoint commit, fetch the latest remote main and merge it into this branch, resolving conflicts while preserving both sets of intended changes.
- [x] 10.2 Independently review and freshly validate the integrated result, including current main's supported platforms and changed help/validation/test contracts; record evidence and explicit limits.
- [ ] 10.3 Commit the reviewed integration and final evidence, excluding unrelated and disposable files.
- [ ] 10.4 Push the branch and open a PR against main; record its link and actual check status without merging the PR, archiving or releasing.
