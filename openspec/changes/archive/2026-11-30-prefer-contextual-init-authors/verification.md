# Contextual author verification

## Scope and result

Review and test evidence collected in the macOS main workspace on 2026-10-22,
on `groovy-hedgehog` after the author-contact, stable-presentation and optional-email-scope
fixes. The complete final-tree run finished on 2026-10-23: **790 passed, 0 failed,
3 existing ignores** (122 library, 278 binary and 390 integration tests).

The core passed independent review after two safety corrections. Independent
fixture, documentation and four-requirement/65-scenario conformance reviews found
no remaining defect; their validation conditions were met by the final-tree run,
strict lint/build/format/OpenSpec checks and the 42 coverage-policy tests. Historical
failures, the fixture correction and the limits of its causal evidence are retained
below rather than presented as unconditional reliability or cross-platform proof.

## Behaviour and evidence boundaries

- Project declarations retain precedence and their existing relative order.
  An already accepted organisation corroborated by the effective `origin` fetch
  repository comes next, ahead of general identity and unrelated memberships.
- Ranking happens after exact-name grouping. Original source/contact records,
  email/URL values, ordering and provenance remain unchanged. Corroboration adds
  only Author eligibility, ordering and the stable `GitHub remote` source family.
- Context requires a local non-symlink `.git` file or directory and Git-confirmed
  canonical working-tree-root identity. Optional commands isolate inherited Git
  routing without changing baseline identity discovery/configuration/includes.
- Raw origin and rewrite data are inspected with NUL framing before effective
  newline-delimited URL output. Unsafe or ambiguous evidence rejects the whole
  context rather than being trimmed or selectively discarded.
- Context uses the original identity-started 500 ms Git allowance. Preparation
  retains its 15-second lifetime, at most 1,500 ms Author wait, two lanes, bounded
  capture, cancellation and owned-child cleanup. Names/contacts/context freeze together.
- No new GitHub requests, permissions, credentials, transports, candidates or
  contacts are introduced. Unsupported or unavailable context is silent and neutral.
  The viewer-email permission regression remains covered, including contextual
  promotion without the optional email scopes.

## Requirement coverage

The delta contains four requirements and 65 scenarios. Its three modified
requirements retain all 48 predecessor scenario headings; the additional coverage
addresses repository ranking and its Author-only presentation. The predecessor
contact and stable-presentation requirements remain part of the composed contract.

| Requirement | Evidence |
| --- | --- |
| Guided metadata session | Existing interaction/unit and production-PTY tests retain Name/format defaults, shared optional input, explicit shorthand, custom/Skip routes, schema feedback, cancellation and no early writes. New contextual terminal cases verify initial and non-default selections. |
| Concise source presentation | Contextual PTYs at 40/60/80 columns exercise styled, colour-disabled and basic terminals; stable logical rows and same-viewport wrapping, Enterprise context, native scrolling, plain actions, quiet completion and theme reset. |
| Guided name discovery | Source/model tests preserve existing identity ordering/grouping/validation; instrumented captured and actual-terminal routes prove excluded invocations do not launch discovery. Shared-clock/process tests cover identity priority, expiration, fallback and cleanup. |
| Contextual ranking | `repository.rs` parser and isolated real-Git cases cover root/linked/foreign routing, origin-only forks, effective rewrites, equivalent/ambiguous URLs and unsafe inputs; model/preparation tests cover accepted host/login matching, stable strongest-tier ranking, unchanged contact records and atomic freeze. Production PTYs verify defaults, alternatives, contact boundaries and scope-safe promotion. |

## Review findings and corrections

Independent core review found and then accepted corrections for:

1. Foreign `GIT_DIR` alone could manufacture a root report for a non-repository
   init directory. Optional discovery now requires its own qualifying `.git`
   entry and isolates routing before Git root confirmation. Regressions cover the
   exact false positive, global `core.worktree`, malformed markers, retained local
   configuration under foreign routing and linked-worktree files.
2. An `insteadOf` rewrite could hide raw `.`/`..` path components. All raw origins,
   rewrite bases and rewrite prefixes now reject such structure before rewriting.
   The real-Git regression proves the unsafe source would otherwise yield a
   safe-looking effective URL. Safe shorthand rewrites remain supported.

The integration lane corrected test-fixture issues, not production requirements:
resolve the installed macOS Git executable while preserving its basename; account
for the native seven-row viewport; and wait for fresh contact frames before typing.
The setup runner uses bounded file-backed output and termination/reaping on errors.
No timing rule, original assertion, or upstream ignore was weakened.

## Checks completed before the final-tree gate

- Core worker: 109 author-discovery tests and 278 binary tests passed, with the
  three existing ignores retained; bin lint, source formatting and whitespace passed.
- Integration worker: 69 interactive-init and 16 discovery-route tests passed
  serially, plus strict test-target lint and owned-file formatting/whitespace checks.
  The worker did not pin the source revision, so the final-tree run must establish
  integrated evidence for the safety corrections as well as those tests.
- Orchestrator: all 42 coverage-policy tests passed with pinned diff-cover 10.6.0,
  Python bytecode disabled and canonical TMPDIR. This is policy regression
  evidence, not an instrumented coverage percentage.

The first orchestrator full-tree run stopped at one contextual scope-promotion
PTY failure: organisations were collected through the correct scope-safe query,
but local context stopped after its NUL-framed config command and the normal
identity fallback remained selected. The binary suite passed 278 tests and three
existing ignores; 68 of 69 interactive-init tests passed. This result blocked final
completion until the shared-deadline/fixture interaction was investigated. The
correction and complete final-tree pass below close that gate without changing
the positive assertion or production budgets.

### Fixture timing diagnosis and correction

The investigation reproduced failures beyond the optional-email-scope case,
including declared-author/context presentation and delayed-context startup.
Completed traces stopped at different stages before remote interpretation, while
Git's recorded internal work was fast. Replacing only the environment observer
was insufficient: a fixed three-run shell-gate experiment passed 69, 67 and 66 of
69 PTY tests respectively, with all 16 routes passing each time.

The terminal fixture now uses a small native read-only gate instead of a shell
and observer subprocess chain. It records actual invocations and the first child
environment in-process, then executes the installed Git with the same arguments.
Every Git answer is still real: no query response is cached or substituted.
Deliberate delays sleep in the owned gate process rather than launching another
sleep child. Gate setup/readiness remains outside the production deadline; all
runtime gate work remains inside it.

All three fixed traced native-gate runs passed 69 PTY tests and 16 route tests,
followed by another full untraced 69-plus-16 pass. Both missing/insufficient email
scope cases completed the four Git commands, with exit sequence `[1, 0, 0, 0]`
(the first code means the isolated identity query had no matches). The scope-safe
GitHub query retained organisations and the matching organisation was promoted.
The production shared 500 ms allowance, positive assertions and exclusions were
not changed. Independent static fixture review accepted isolation, actual Git
execution, resource handling, invocation canaries and the unchanged assertions.

This strongly supports fixture launch/process-chain timing sensitivity. It does
not identify the precise macOS scheduler/exec or capture outcome behind every
historical failure, establish that the environment observer was its sole cause,
or guarantee success under arbitrary system stalls. Production retains bounded
best-effort fallback when optional discovery cannot complete.

Retained local evidence (ignored, not runtime/test inputs):

- `target/contextual-author-diagnosis/builtin-full/results.json`: the complete
  fixed counterexperiment, including failures rather than just green reruns.
- `target/contextual-author-diagnosis/native-full/results.json`: all three fixed
  full native runs, with logs/traces in sibling `00`, `01`, and `02` directories.
- `target/contextual-author-diagnosis/native-full/trace-summary.json`: completed
  missing/insufficient-scope command traces and measured Git timings.
- `target/contextual-author-review/`: the final untraced worker terminal evidence.

The orchestrator's complete final-tree run after this correction passed the
separate whole-project gate, with evidence under
`target/contextual-author-final-2026-10-23/`.

The final-tree command is:

```sh
TMPDIR=/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode \
HYDRAGEN_OPERATION_EVIDENCE="$PWD/target/contextual-author-final-2026-10-23" \
cargo test --locked -- --test-threads=1
```

## Final validation — 2026-10-23

- All 25 Rust suite summaries passed: **790 passed, 0 failed, 3 existing ignores**.
  This includes all 69 interactive-init and 16 discovery-route tests against the
  final core safety corrections and native fixture gate. Both missing- and
  insufficient-viewer-email-scope cases promoted the organisation.
- `cargo clippy --locked --all-targets -- -D warnings`, `cargo build --locked`,
  `cargo fmt --all -- --check`, and whitespace checks passed. The rebuilt main
  workspace binary also passed its version smoke check.
- Strict OpenSpec validation passed for this change and both composed predecessors:
  `simplify-author-choice-labels` and `extend-init-author-details`.
- An offline, dirty-tree package-inventory check included the new maintained
  `src/author_discovery/repository.rs` and layer manifest schema, excluding ignored
  `.slim` state. Source inspection found no `openspec/` implementation inputs.
- Read-only in-memory requirement-body composition in order
  `simplify-author-choice-labels`, `extend-init-author-details`, then this change
  retained the latest ranking/presentation bodies, contact requirements and
  permission-safe GitHub lookup. The maintained spec already contains the earlier
  presentation rename; a later synchronization must reconcile that existing rename
  rather than duplicate or blindly reapply it. No specification files were
  synchronized or archived during this check.

## Human interaction and documentation review

The orchestrator inspected representative worker captures under the ignored local
`target/contextual-author-review/`: narrow active Author rows, wide contact rows,
basic-terminal completion, long-list completion and cancellation. They show
stable source context, naturally wrapped long Enterprise hosts, no added icon or
detail-row clutter, plain actions and quiet accepted values. The terminal tests
compare physical wrapping only while the same choices are visible; they do not
mistake native scrolling for changed row wording. Final-tree evidence is recorded
separately under `target/contextual-author-final-2026-10-23/`.

Final-tree scope-missing and narrow Author captures were also inspected. The
matching organisation is visibly selected, the Author marker is present, and the
existing seven-row viewport retains native scroll affordances rather than forcing
every alternative onto the screen. Documentation was read from a first-time
developer's perspective and independently accepted.

README explains the everyday ranking, selected-host/known-organisation limit,
neutral fallback and authorship distinction without exposing parser internals.
AGENTS records current behaviour and the future consistency rule. Foundations
retain the agreed evidence hierarchy and user scenario; research explicitly
distinguishes primary-source conventions, illustrative observations and product
judgment. No new glossary meaning or additional guiding value is required.

## Limitations and lifecycle

- Runtime/PTY evidence is macOS-only, not Windows/Linux or every terminal emulator.
  Maintained tests use isolated local Git and fake GitHub responses, not real
  authentication/network. Process canaries establish command exclusion, not a count
  of arbitrary filesystem reads or platform account calls.
- No instrumented or hosted coverage percentage is claimed. Existing cliclack #115
  visibility regressions and the child-only driver remain the same three ignores;
  contextual promotion does not fix that upstream display defect.
- Remote corroboration is not verification of repository existence, current
  ownership or authorship. Non-member/invisible owner discovery, other remote
  conventions, providers and configurable policies remain deferred.
- Synchronize the composed predecessor specifications before this delta; do not
  apply an older requirement snapshot over newer changes without reconciliation.
  No specification synchronization, archive, commit, PR publication or branch
  switch is performed automatically by this implementation step.

**Final assessment:** All 11 implementation tasks are complete. Independent final
review accepted the implementation, scenario coverage, documentation and completed
validation conditions with no remaining blocker. The change is ready for a
separately approved publication/synchronization/archive workflow; none was performed
as part of this implementation.

## Resume verification — 2026-11-30

Revalidated the existing implementation before creating a local feature checkpoint.
No production code, tests, requirements, or foundations needed further changes.
The foundations already explain the evidence hierarchy and repository-organisation
scenario; their additions remain appropriate without another guiding value or
glossary term. Revised documentation was reviewed for first-time-reader clarity.

| Dimension | Result |
| --- | --- |
| Completeness | All 11 tasks remain complete; all four delta requirements have implementation and test evidence. |
| Correctness | Reviewed the 65 delta scenarios against repository parsing, ranking, preparation, source/model, excluded-route and terminal tests; no missing implementation or coverage issue identified. |
| Coherence | Typed context stays separate from contact records; identity-first shared budgets, atomic freeze, neutral fallback and explicit metadata selection follow the design. No new blocker identified. |

Checks completed on macOS with the installed Homebrew Rust 1.96.0 toolchain:

- `cargo test --locked -- --test-threads=1`: **790 passed, 0 failed, 3 existing
  ignores**, across 25 suite summaries. This includes all 69 interactive-init and
  16 discovery-route tests. The ignores remain two upstream cliclack #115
  regressions and the child-only terminal driver, not newly skipped tests.
- `cargo clippy --locked --all-targets -- -D warnings`, `cargo build --locked`,
  `cargo fmt --all -- --check`, and whitespace checks passed.
- All **42 coverage-policy tests** passed with isolated, pinned diff-cover 10.6.0.
  This checks the policy tooling, not an instrumented coverage percentage.
- Strict OpenSpec validation passed for `prefer-contextual-init-authors`,
  `simplify-author-choice-labels`, and `extend-init-author-details`.
- Read-only specification composition in that predecessor order retained every
  predecessor scenario heading. The maintained concise-presentation heading is
  already present; synchronization still needs to reconcile its rename.
- Offline dirty-tree package inventory includes `repository.rs` and the maintained
  layer manifest schema. Cargo reported the existing missing package metadata
  warning (documentation/homepage/repository); packaging/publication was not attempted.
  Source inspection found no `openspec/` references under `src/`.
- Inspected fresh terminal screen captures for a narrow active Author selector,
  declared-individual precedence, wide URL choices, basic-terminal completion and
  cancellation. Source summaries remain readable with native wrapping, contacts
  have no remote marker, and completed values/cancellation stay concise.

The initial Cargo invocation stopped before compilation because rustup has no
default toolchain configured. Selecting installed stable explicitly exposed its
missing rustfmt component. All final Rust checks instead used
`PATH="/opt/homebrew/opt/rust/bin:$PATH"`; no global toolchain settings or rustup
components were changed. The full test run also used the approved temporary
directory and `HYDRAGEN_OPERATION_EVIDENCE` as in the earlier gate.

Fresh local logs and terminal evidence are retained under the ignored
`target/contextual-author-revalidation-2026-11-30/`. Platform, simulated-GitHub,
best-effort timing and coverage limitations above still apply. No independent
review agent was run during this revalidation. Specification synchronization,
archiving, push and merge remain separate from this local checkpoint.
