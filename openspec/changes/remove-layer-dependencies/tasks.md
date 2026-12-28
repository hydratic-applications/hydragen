## 1. Verified removal planning

- [x] 1.1 Verify `associate-answers-with-dependency-references` is implemented and its acceptance checks pass before removal work; keep both changes in this branch/PR.
- [x] 1.2 Reuse current-layer discovery/loading and offline answer associations; add a typed removal plan with exact-reference priority, source-dependent name resolution, unknown/ambiguous rejection, batch atomicity, deduplication, keys, optional names, and first-request order.
- [x] 1.3 Test scoped names, exact local/published references, mixed name/reference repeats, wrong versions, alternative path spelling, unknown batches, and already-removed requests without mutation.
- [x] 1.4 Test nested discovery, priority/no fallback, current/dependency symlinks, all-exact removal with missing/invalid selected and unselected sources and no source-access calls, source-dependent name failures/conflicts with exact-reference recovery, offline published identity, and no transitive traversal/question compilation. Extract a focused shared identity-loading path if full loading couples question compilation.

## 2. Answer cleanup and canonical persistence

- [x] 2.1 Extend `src/layer_manifest/edit.rs` to remove selected entries and complete declaration-derived answer groups through the prerequisite's shared API, preserving survivor order/unrelated values and specified empty-container omission.
- [x] 2.2 Reuse canonical encoding, reparsing, maintained-schema validation, and exact expected-data comparison; expose focused library APIs without loading implementation assets from `openspec/`.
- [x] 2.3 Add all-five-format regressions for complete/absent/empty answer groups, removed legacy question IDs, final dependency/group cleanup, preserved empty unrelated answers, author representations, own questions, literal schema data, extra fields, and unrelated answers.
- [x] 2.4 Integrate the shared replacement lifecycle; test permissions, pre-staging refusal, lossy-candidate refusal, atomic replacement, handled-failure cleanup, retained staging paths, and unchanged source files through deterministic seams.

## 3. CLI, help, and diagnostics

- [x] 3.1 Add required batch `Remove` arguments and prompt-free dispatch in `src/main.rs`, accepting global `--non-interactive` on either side and preserving syntax/help-before-project-access ordering.
- [x] 3.2 Extend trusted parser command metadata, root choices, missing-argument wording, usage/example/help targeting, and safe fallback handling to remove without parsing English error messages.
- [x] 3.3 Add concise width-aware remove help matching inherited clap conventions, with name/path/published and batch examples, exact spelling, atomic unknown failure, answer deletion, source-independent exact selection versus local-name lookup, and no-content-deletion scope.
- [x] 3.4 Add single/deduplicated and counted-batch results through shared styling, known names or stored-reference fallback without display-only lookups, destination names, request order, stdout completion once, and no introduction.
- [x] 3.5 Adapt typed removal failures to shared diagnostics, including actual source availability and repair guidance, unknown/ambiguous selections, ordered multiple failures, escaped display data, and accurate pre-write/staging/completed-write states.
- [x] 3.6 Add parser/help call-order and completion-reporting seam tests, asserting no prompts, no project access for help/usage, no mutation on failure, and fatal already-updated reporting after a returned completion write/flush error.

## 4. Integration and experience review

- [x] 4.1 Exercise end-to-end single/batch removal, full answer cleanup, re-add without old answers, unknown mixed-batch atomicity, and source/project/workspace/Git non-mutation with fixtures outside `openspec/`.
- [x] 4.2 Cover captured and styled/plain output, hostile arguments/paths/causes, CI, redirected streams, dumb terminals, `NO_COLOR`, `CLICOLOR=0`, forced-colour precedence, and `--non-interactive`.
- [x] 4.3 Review root/init/add/remove help and representative results/errors together at established normal/narrow widths in bounded actual-terminal sessions with child cleanup. Explicitly assess beauty, enjoyment, functionality, and ease of use; fix wording/layout gaps rather than relying only on snapshots.
- [x] 4.4 Run formatting, lint, focused removal tests, and the existing regression suite using the project's documented commands and resource-admission guidance; record results and limitations.

## 5. Documentation and final verification

- [x] 5.1 Revise existing README usage concisely for remove, automatic answer deletion, exact-reference source independence, local-name lookup limits, and shared replacement limitations; extend `docs/cli-diagnostics.md` with command context and representative failures.
- [x] 5.2 Update agent-facing guidance and mark bounded decisions implemented once verified; document prerequisite completion and same-PR delivery, leaving rendered-content deletion and contribution reconciliation deferred.
- [x] 5.3 Review revised documentation as a first-time reader, check glossary terminology/links, and review whether FOUNDATIONS.md needs specificity without duplicating implementation detail or changing its core philosophy.
- [x] 5.4 Validate the OpenSpec change and review implementation against every removal requirement, including inherited help consistency and unchanged add/init behaviour.
