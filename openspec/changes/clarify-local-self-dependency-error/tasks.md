## 0. Resolve the requested circular-dependency extension

- [x] 0.1 Resolve blocking versus best-effort handling for incomplete transitive checks and finite work budgets; reconcile the existing direct-only requirement/project guidance with the agreed proposed-edge scope before implementation.
- [x] 0.2 Implement identity-based, stack-safe local reachability checking only for genuinely new proposed edges, with predecessor chains, visited-node termination, and no transitive answer collection or published retrieval.
- [x] 0.3 Add focused typed cycle diagnostics attributed to the proposed edge and deterministic batch path selection; test two-layer/longer cycles, existing downstream cycles that must not trigger refusal, downstream cycles with another branch returning to the destination, shared acyclic dependencies, aliases, equal-name distinct directories, and published boundaries.
- [x] 0.4 Verify re-adds/answer-only/formatting-only updates skip new-edge reachability while retaining existing direct checks; test incomplete-check policy, bounded work, no prompts or writes on proven cycles, and accurate source attribution.

## 1. Classify local self-dependencies

- [x] 1.1 Add the dedicated typed self-dependency failure and useful library display in `src/dependencies.rs`; classify equal current/local directory identities for both existing declarations and supplied arguments before generic name claims, without duplicate failures or answer-source eligibility.
- [x] 1.2 Add unit tests for `.`, absolute and redundant paths, directory-symlink aliases where supported, nested invocation, existing self-declarations, and ordered independent failures.
- [x] 1.3 Retain regression coverage for different-directory same-name conflicts, existing published name collisions, unsupported published additions, harmless dependency repeats, and prerequisite/path failures.

## 2. Present focused diagnostics

- [x] 2.1 Adapt the typed failure through shared diagnostic composition: focused summary and tip, quiet single-dot output, alias/existing-source attribution, relevant nested base, grouped-error reuse, escaping, and one accurate no-change state.
- [x] 2.2 Add captured CLI and diagnostic-family cases asserting exact focused output and useful omissions, existing-declaration recovery, aliases, repeated ambiguous labels, mixed failures, warning ordering/deduplication, stderr/nonzero status, empty success stdout, no prompts, unchanged bytes, and no staging files.
- [x] 2.3 Exercise styled/plain equivalence, colour/CI/redirection gates, hostile path text, and existing opening separation using established test helpers.

## 3. Document and verify

- [x] 3.1 Add the concise self-dependency example and recovery distinction to `docs/cli-diagnostics.md`; review revised documentation as a first-time reader and keep README free of internal diagnostic mechanics.
- [x] 3.2 Add `changes/versioning/clarify-local-self-dependency-error.json` with the development impact, affected structured/public behaviour, preserved automation/data contracts, and concrete evidence references.
- [x] 3.3 Run focused tests, formatting/lint checks and relevant regression/compatibility checks under the repository's execution policy; record results and any evidence gaps without weakening protected expectations.
- [x] 3.4 Review bounded real-terminal captures at normal and narrow widths with child-process cleanup, including plain/NO_COLOR output and adjacent name-conflict errors; explicitly assess clarity, visual appeal, enjoyment, and ease of recovery.
- [x] 3.5 Recheck foundations, glossary, and linked design-question notes against the implemented scope, then record verification evidence and validate the OpenSpec change.
