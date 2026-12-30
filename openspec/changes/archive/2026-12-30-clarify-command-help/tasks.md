## 1. Establish the content baseline

- [x] 1.1 Capture current root/init/add/remove short and long help, identify noisy or duplicated copy, and map essential facts to the design's retained-fact inventory.
- [x] 1.2 Check maintained references for detail leaving help; identify only genuine coverage gaps rather than copying every removed sentence into another document.
- [x] 1.3 Inventory application-authored prompts, validation feedback, progress, results, warnings, errors, and tips across implemented commands; identify unnatural wording or forced structure and distinguish protected wording, external text, and literal data.

## 2. Implement shared layout and concise command help

- [x] 2.1 Extend the typed help block model in `src/help.rs` with shared paragraph/list/example spacing and hanging bullet indentation; preserve native usage, option layout, width handling, styling, and diagnostic boundaries.
- [x] 2.2 Rewrite init help and relevant argument descriptions around creation, input routes, defaults, and optional metadata; remove the flagged contact-publication caveat, discovery mechanics, and historical commentary.
- [x] 2.3 Rewrite add help around local sources, current-layer and answer-file path bases, actual write effects, and usable prompt-free answer input; preserve single/batch and quoted JSON examples without a migration tutorial.
- [x] 2.4 Rewrite remove help around selection, exact-entry recovery, prompt-free batch behaviour, cleanup effects, and content preservation; remove proof-level explanations and redundant exclusions.
- [x] 2.5 Review all three pages together and verify that the root overview remains unchanged and no new operational behaviour or help interface was introduced.
- [x] 2.6 Make targeted editorial fixes to non-help messages identified in task 1.3, preserving output structures, required wording contracts, diagnostic facts, literal data, safety, and interaction behaviour; record reviewed families and intentionally unchanged text.

## 3. Maintain contributor guidance and reference coverage

- [x] 3.1 Create `docs/cli-help.md` with content-selection rules, paragraph/list/example conventions, concrete before/after examples, and a concise review checklist; fill only the maintained usage-reference gaps identified in task 1.2.
- [x] 3.2 Revise the existing `AGENTS.md` help guidance to link the reference, require shared composition and first-time-reader review, and avoid overlapping or contradictory rules.
- [x] 3.3 Integrate concise help, visible grouping, and direct natural CLI-wide wording into the foundations' existing DX section and extend its help scenario with the user's command-help and tone examples; review all changed documentation for first-time-reader clarity and check whether any glossary change is actually needed.
- [x] 3.4 Update the proposed entry in `openspec/design-questions.md` with implementation status and evidence, keeping unrelated design questions open and earlier verification records historically accurate.
- [x] 3.5 Create `docs/cli-writing.md` with the CLI-wide voice standard and examples from several output types; link it from `AGENTS.md`, `docs/cli-help.md`, and `docs/cli-diagnostics.md`, keeping diagnostic structure authoritative and avoiding banned-word or AI-detector rules.

## 4. Verify behaviour and the rendered experience

- [x] 4.1 Replace superseded help-copy assertions with tests for essential facts and the intentional removal of noisy copy, while preserving operational and safety assertions; keep tests and fixtures outside OpenSpec.
- [x] 4.2 Test shared paragraph spacing, list continuation alignment, separate examples, quoting, next-line option descriptions, width limits, and styled/plain equivalence at 40, 80, and 100 columns for short and long help.
- [x] 4.3 Exercise all current command help forms and colour/terminal gates, preserving stdout, status zero, syntax-first dispatch, no project access/writes, unchanged root output, version behaviour, and parser-error routes.
- [x] 4.4 Run formatting checks and the relevant Rust unit/integration regression suites under the repository's execution policy; record exact evidence and any unrelated failures or unavailable environments.
- [x] 4.5 Perform bounded actual-terminal review of root/init/add/remove `-h` and `--help` at narrow and normal widths, including colour-disabled output; assess beauty, enjoyment, functionality, and ease of use in this change's `verification.md`, distinguishing observation from test results.
- [x] 4.6 Add and validate `changes/versioning/clarify-command-help.json` with concrete executed evidence, confirm the design's compatibility assessment, and run strict OpenSpec validation before reporting implementation complete.
- [x] 4.7 Review complete outputs for natural wording and unnecessary structure, not just isolated strings; run affected non-help family regressions and record coverage, preserved meaning, and review gaps in `verification.md`.
