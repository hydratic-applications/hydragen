# Verification record

This record is updated as checks complete. It is not release approval or evidence
that a protected publishing workflow exists.

## Windows diagnostic-test follow-up

On PR #27 head `502b9b5`, hosted Linux stable/MSRV tests and the coverage
generation, total-coverage and changed-line gates passed. Native Windows stable
failed three tests in `compatibility_diagnostics` (seven passed). The Windows
MSRV step did not run after that failure.

The [failed Windows job](https://github.com/hydratic-applications/hydragen/actions/runs/52225403825/job/161500855568)
shows correct diagnostic paths such as `../rules\layer.json`. Five assertions
instead hard-code `/` before the filename. Independent review approved changing
only those assertions to native path joining, preserving the original relative
reference and exact filename. Production diagnostics, every other assertion,
ordering, counts, streams and no-write checks remain unchanged. The follow-up
assessment is `none`: no public contract or historical corpus changes.

The complete affected target passed **13 tests on stable and 13 on Rust 1.89.0**
on macOS (the target has three additional Unix-only cases). Formatting, assessment
schema validation, PR-mode evaluation against exact pre-fix head
`502b9b59bc4df1dd71479995baaf08ae04eb1db6`, and diff checks also passed.

Evidence:
- `/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-windows-diagnostic-fix-w8lnrk44`
- `/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-windows-diagnostic-remaining-q7nvr_ho`

The first wrapper stopped after the successful stable target because it expected
Windows' ten-test inventory on Unix. That successful test result was retained,
not rerun; the remaining checks ran separately. No test or production failure
occurred in this local validation. Native Windows success remains pending the
subsequent hosted run.

## Latest-main integration: validated and published for review

The user requested merging latest remote main into this branch before opening
the PR. The independently validated local checkpoint is
`cedf39f1b67befa7306c1e7f2aef8f224e5b11ee`; the immediately refreshed main is
`0247b19841edc7199ec94b7b2f0aace0f41c8f08`.

An ordinary no-commit/no-fast-forward merge is in progress. Git reported eight
conflicted files; bounded runtime, CLI and fixture lanes resolved their content
and reviewed clean semantic auto-merges against both parents. Main's updated help,
parser/dependency and Windows behavior must remain alongside the declaration
rules and approved test repair. A new development-impact assessment records the
integration. Independent resolution review required one precise JSONC root-error
attribution correction; its affected re-review is approved. All resolutions are
staged and the index has no unresolved entries. Admitted serial integrated
validation stopped at the first stable full-suite stage: **995 passed, one failed
and one existing ignored driver**, across 36 targets. The failed record is:

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-integrated-validation-195x6abq`

The failure is the main-origin path-context assertion in
`tests/add.rs::independent_failures_are_grouped_in_source_order_with_base_and_no_partial_update`.
It compares the fixture's lexical temporary path rather than the CLI's actual
native working-directory spelling. On this macOS run the canonical base and
native invocation agree, correctly omitting the context row, while the fixture's
lexical spelling differs. All other tests passed; no timing or collector failure
was observed. Later stages did not execute.

Independent review approved a narrow correction to that test's precondition:
launch from the canonical directory on POSIX, retain the supplied Windows path
and extended-prefix coverage, and compare the chosen invocation with the selected
base. Actual-patch review confirmed every other assertion and shared fixture/
runtime byte remains unchanged. This is a reviewed current-development test
correction, not a historical corpus or support-policy change.

The admitted correction sequence passed the complete `add` target on both
stable and MSRV (35 tests each), then started one fresh full sequence:

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-native-invocation-correction-_otmmwch`

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-integrated-validation-5i8nwebc`

The integrated stable, MSRV and no-OpenSpec full Rust suites each passed
**996 tests**, with zero failures and one existing ignored driver, across
36 targets. Both Windows-GNU all-target checks passed. Offline copy build and
package verification passed (132 entries), as did 39 compatibility helpers,
24 version helpers and the MSRV declaration check.

Execution then stopped at coverage-policy helpers: **57 passed and one failed**.
The absolute-path fixture supplies the macOS temporary-directory alias rather
than the Git checkout root accepted by strict source mapping. The producer and
90% threshold are unchanged and are not candidates for relaxation. Candidate
rebuild, evaluator modes, terminal review and formatting had not yet executed.
All 128 recorded source hashes still match; the successful prefix's actual
package was retained alongside its source copy and logs.

Independent review approved the Python-fixture correction and final validation
driver. The correction uses Git's actual checkout root only for absolute-path
test input and adds complete raw and normalised source-path inventory assertions.
All 243 existing assertions remain unchanged. A complete 177-file comparison
confirms no additions, removals or mode changes, and only that fixture's content
differs from the successful Rust-validation inputs.

The final batch carries the unchanged Rust, Windows-GNU and helper results with
explicit links to their original evidence; it does not claim they were rerun.
Fresh checks cover the complete policy suite, corrected no-OpenSpec build and
package, candidate build, both evaluator modes against the exact main commit,
20 terminal sessions, formatting and strict OpenSpec validation. Earlier failed
records and their packages remain intact.

The final batch passed every fresh check:

- All **58 coverage-policy tests**, retaining the strict mapper and 90% threshold.
- Fresh no-OpenSpec build and offline package verification, with all required
  assets, the corrected fixture and no OpenSpec or diagnostic hooks (132 entries).
- Fresh candidate build and actual PR/release evaluator modes against
  `0247b19841edc7199ec94b7b2f0aace0f41c8f08`. Both report development checks
  passed; neither establishes a protected publishing path.
- All **20 bounded terminal sessions**, at 40/80 columns with styled/plain output.
- Formatting, strict OpenSpec validation and staged/working diff checks.
- Source/copy hashes and complete input inventory remained unchanged at exit.

Final evidence:
`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-integrated-final-5lc9xabs`

The retained final package SHA-256 is
`1b615410ead3807aebf65e624537302cf496eed993bd97d52756f6ad29b9515c`.
The Rust suites (996 passing each), Windows-GNU checks and 39/24 helper results
are explicitly carried from the unchanged-input successful prefix above, not
claimed as rerun in this final batch.

Independent final evidence review approved the integrated result with no blocking
findings and cleared the integration commit, push and PR creation. The ordinary
integration merge commit is `ea583b2`; unrelated `.DS_Store` and disposable files
were excluded. The branch was pushed without force and
[PR #27](https://github.com/hydratic-applications/hydragen/pull/27) was opened
against main. The initial hosted snapshot on `ea583b2` shows stable, MSRV,
native Windows and coverage jobs all in progress, with no conclusions yet.
Results for later pushed heads must be checked separately; local completion
does not assert hosted success. Earlier validation below
establishes the pre-merge checkpoint only. Native Windows/Linux
execution and actual coverage percentages require hosted evidence; local
cross-compilation and policy tests do not establish those results.

## Validated pre-merge follow-up: `hydragen` declaration key

After the original implementation and validation below, the user selected
`hydragen` instead of `compatibility` as the required root key. This keeps the
key short and distinguishes supported CLI versions from compatibility between
layers. The version rules, defaults, order position and safety policy are unchanged.

The naming follow-up plan and development-impact assessment are independently
approved. Runtime, schema, prose and fixture/harness changes passed incremental
static review. Fresh naming validation and independent evidence review also
passed; tasks 9.1–9.4 are complete. These results establish a pre-merge checkpoint,
not readiness of the combined code.
The user has authorised a local checkpoint commit, integration of latest remote
main into this branch, conflict resolution and fresh review/validation before
push and PR creation. Merging the PR, archival, version bumps and releases remain
unauthorised.

The first follow-up stable run stopped with **858 passed, six failed and one
existing ignored driver**, across 35 target summaries. All six failures are
unchanged no-banner assertions rejecting the new init help sentence's uppercase
“Hydragen”; the panic sites are in `interactive_init` (two),
`interactive_usage_errors` (one) and `usage_errors` (three). No timing or collector
failure was observed. Later validation stages did not run. The failed record is:

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-key-validation-trq_q2x2`

Independent review approved a narrow correction: use “supported CLI versions” in
the help sentence, which already names the `hydragen` field, and add a positive
assertion retaining the complete explanation. Exact diff inspection confirmed
only that phrase and additive assertion changed; all prior test bytes remain.
The original no-banner checks, version rules and safety expectations are unchanged.

The admitted correction job passed all three affected targets on both stable and
Rust 1.89.0: 69 interactive-init tests, eight interactive usage-error tests and
15 usage-error tests per compiler. It then ran the approved fresh full sequence
once, with new source provenance and evidence:

- Stable, Rust 1.89.0 and the fresh no-OpenSpec/Git copy each passed **864 tests**,
  with zero failures and one existing ignored child-only driver, across 35 targets.
- All **39 compatibility helpers** and **24 Rust-version helpers** passed; the
  declaration check reported 1.89.0.
- Offline build, package creation and Cargo verification/rebuild passed. The
  archive contains 126 entries, including the new assessment and required
  maintained assets, without OpenSpec or disposable diagnostic-copy hooks.
- A freshly built actual 0.1.0 executable passed both PR and release development
  evaluations against the supplied `90cdc7aeda31aa68035ac7bb2eb683d8f8fcdae5`
  comparison base, without a runtime/target override.
- All 20 bounded terminal sessions passed at 40 and 80 columns, styled and
  `NO_COLOR`: init, help and missing/invalid/unmet source declarations. No refusal
  changed files. Wording review confirmed the new key, actionable recovery and
  accurate no-change state without a new banner or prompt.
- Formatting passed. All 121 recorded runtime/test/schema/script/assessment
  hashes remain unchanged since the fresh snapshot.

Evidence directories:

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-key-help-correction-umw_4kbo`

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-key-validation-wkf7ksi9`

This validates the reviewed correction, not an unchanged retry-until-green.
Independent naming-increment evidence sign-off is approved. The user has also
requested integration of newly fetched main
`0247b19841edc7199ec94b7b2f0aace0f41c8f08` before PR publication. These results
establish the pre-merge checkpoint only; combined-source review and fresh
validation remain separate gates. Native Windows/Linux execution is not
established by these local checks.

## Pre-rename final uninstrumented validation

After the approved coverage-preserving repair and removal of the three migrated
test bodies, all 12 final validation stages passed under heavy ticket
`452bc334-ce97-4881-accf-e385100ad5a3`.

- **Stable full suite:** 857 passed, zero failed, one existing ignored child-only
  driver, across 35 target summaries.
- **Rust 1.89.0 full suite:** the same 857 passed, zero failed and one existing
  ignored driver.
- **Fresh copy without Git metadata or OpenSpec:** offline build and the full
  uninstrumented suite passed with the same 857/0/1 result. No disposable
  diagnostic hooks were present.
- **Offline package creation and Cargo verification/rebuild:** passed. All 125
  archive entries were inspected for the required maintained assets, including
  the extracted identity fixture; OpenSpec and diagnostic hooks were absent.
- **Compatibility helper suite:** 38 passed, including synthetic stable histories
  and empty-discovery/error-preservation regressions.
- **Rust-version helpers:** 24 passed; the declaration check reported 1.89.0.
- **Fresh executable and PR/release evaluators:** passed with the supplied
  comparison commit `90cdc7aeda31aa68035ac7bb2eb683d8f8fcdae5`, current candidate
  corpus and both assessment records. Package/binary identity was actually
  `0.1.0`, with no target override. These are development evaluations, not
  stable-release readiness or protected publication.
- **Formatting:** passed. Hash verification confirmed all 120 recorded runtime,
  test, schema, script and assessment files remained unchanged after the copy
  snapshot and validation.

The timing-sensitive Rust suites ran serially without retries. The final record
and logs are retained at:

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-final-validation-49cy7g0s`

Earlier failures and diagnostic non-reproductions below remain part of the
evidence. The completion basis is the reviewed assertion-preserving repair and
fresh uninstrumented validation—not a claim to have established the historical
runtime cause. Independent final evidence review approved the manifest, logs,
package contents and unchanged hashes. Closing strict OpenSpec validation passed.
All 38 implementation tasks are complete; actual Linux CI execution and protected
publishing remain outside this local proof.

## Earlier validation and investigation

The sections below preserve the sequence of earlier checks, failures and scoped
approvals. Statements about blocked work describe that point in the investigation,
not the current completion status recorded above.

### Runtime source checks

- Admitted stable combined serial source run: 86 library tests passed, 311 binary
  tests passed, one existing child-only test driver ignored.
- After the direct answer-edit guard regression was added: 87 library tests passed.
- After independent review, early plain append checking and document-derived name
  attribution were added; all 88 library tests passed (0.49s) and the executable
  rebuilt successfully (0.06s). Bounded independent re-review approved both fixes.
- The author-discovery startup timing case failed once during the earlier
  parallel run. Its exact isolated rerun passed, and it passed in the combined
  serial run. No assertions or timeouts were changed.
- Stable executable build succeeded; the final candidate is available for corpus
  and integration checks.

### Repository safeguard checks

- Initial helper/synthetic suite: 23 tests passed.
- Independent review requested stronger committed impact-history retention, Git
  offline/context isolation, cleanup-before-reaping, stable evidence consistency,
  and a compatibility-specific corpus diagnostic assertion. The initial helper
  pass does not constitute approval of those later fixes.
- Post-review six-case executable corpus passed against the built CLI with the
  supplied comparison base, through heavy ticket
  `34058fe1-c931-4895-bec8-898880b3f0cc`.
- The first actual invocation identified a harness assumption that version output
  included the product name. The identity check now requires the CLI's established
  exact `VERSION\n` bytes; runtime output was not changed or bypassed.
- The final fresh helper run passed all 34 tests (17.021s), including the final
  identity/readiness adjustments. Independent safeguards re-review approved the
  fixes; actual Linux CI execution remains outside this local evidence.
- Final complete-diff review identified that direct unittest discovery can
  succeed with no tests. The maintained checked runner now refuses empty
  discovery without fixing a test count, and CI/local instructions use it.
  After correcting a stale workflow assertion, all 38 helper tests passed
  (19.012s), including subprocess empty/pass/fail/import-error regressions.
- Final PR and release evaluator runs each passed all six real semantic cases,
  using the supplied comparison commit
  `90cdc7aeda31aa68035ac7bb2eb683d8f8fcdae5`. The actual package/binary version
  was `0.1.0` with no target override: these were development evaluations, not
  stable-artifact or publishing approval.
- An intermediate 33-test rerun exposed a macOS zombie-only process-group cleanup
  error. The implementation now keeps a live owned supervisor through final
  cleanup, with controller-loss coverage. That intermediate failed run is not
  reported as validation success.

### Integration and minimum compiler

- Completed CLI fixture subset: 269 tests passed across 15 targets. Independent
  review approved the migration without assertion weakening. The optional extra
  questionless/fully answered repeat and formatting-only matrix was added, and the
  compatibility diagnostic target then passed all 11 tests.
- Rust 1.89.0 source-unit run passed: 88 library tests and 311 binary tests, with
  the one existing child-only driver ignored. No compiler-support workaround was
  required.
- Rust-version helper suite passed all 24 tests (1.895s); the declaration checker
  reported MSRV 1.89.0.
- The full stable and Rust 1.89.0 suites each passed 851 tests with zero failures
  and one existing ignored child-only driver (35 target summaries including
  doc-tests).
- Library fixture review found parser-negative cases whose generic assertions
  could be masked by missing compatibility. Corrections passed bounded static
  re-review and the five affected targets passed all 87 tests on both stable
  and Rust 1.89.0, satisfying that correction's execution gate.

### Independence from planning assets

A disposable source copy excludes both `.git` and `openspec/`, with a separate
build target. Its offline stable build passed. Offline package creation and
Cargo's package verification/rebuild also passed. The resulting archive contains
123 entries, including the runtime compatibility module, all maintained schemas,
supervisor, checked helper runner and corpus, with no OpenSpec assets or validation
logs.

The copy's full test run stopped at two existing interactive-init failures: an
author-choice assertion and a complete-author-frame timeout. Those tests passed
in the original stable and MSRV full suites. Their cause and isolated reruns are
under investigation; no assertions or timeouts have been changed, and this copy's
test run is not claimed as fully passing.

Both tests then passed exact sequential reruns in the unchanged copy (1.67s and
4.62s). Investigation confirmed byte-identical Rust/schema/test sources and
local, environment-isolated GitHub stubs. The failed frames lacked GitHub
suggestions; the underlying reason for that omission remains unresolved.
Absence of OpenSpec or Git metadata is not established as the cause.

The subsequent complete serial `--no-fail-fast` rerun failed with **850 passed,
1 failed and 1 existing ignored test** across 35 target summaries. The earlier
two failures passed, but
`promoted_context_keeps_long_membership_lists_and_plain_actions_navigable`
failed at `tests/interactive_init.rs:2137`: the selected author was
`Terminal fixture author`, not the expected `Context organisation`.
Its log is `full-test-rerun.log` in the evidence directory below.
That assertion retained only the selected name, not the initial frame or width.
It does not establish whether GitHub suggestions were absent, repository
corroboration was missing, or available evidence was ranked incorrectly.

Final validation and implementation sign-off are blocked. On 2026-12-28, the
user authorised a bounded author-discovery reliability investigation. Further
test execution will be diagnostic rather than retrying until a green result.
No assertions, timeouts or expected choices have been weakened or skipped.

#### Bounded diagnostic pass

A separately reviewed disposable diagnostic copy retained fixed-label process,
capture, publication, freeze and selection events plus parser-observed initial
Author frames and private stub markers. The repository and original validation
copy remained unchanged; source hashes were retained before instrumentation.

Under one heavy admission, the diagnostic copy compiled and ran each of the three
implicated tests exactly once, sequentially. All three passed (2.504s, 4.440s and
2.243s runner elapsed time, not test-body duration), reaching all 17 existing
subcases: two Unicode/basic, 12 neutral-context
and three promoted-membership sessions. No retries, warm-ups, altered payloads,
assertions, deadlines or waits were introduced.

Every session retained a first parsed frame and valid runtime records. Fixture
reports showed no drop or I/O errors, but runtime traces reported one to six
dropped events per session. Buffering, marker writes and retained frames can
affect scheduling; timestamps have separate origins and worker-tail events may
remain unflushed. This non-reproduction does not explain the full-suite failures
or complete final sign-off.

Read-only analysis found all 34 GitHub requests completed successfully, all 197
publication starts had successful completions, and grouped/default choices
matched the retained frames. No abandoned capture, Author-expiry publication
loss or incorrect frozen default was observed.

One passing Unicode session did exhaust the shared 500 ms Git budget: its Git
identity process was stopped, returned `Unavailable`, and repository context was
skipped. GitHub still succeeded independently, and the expected project author
remained selected. This is concrete evidence that optional Git evidence can be
lost under the current deadline, but it does not identify the cause of either
historical failure pattern. No maintained fix is justified by this pass alone.
The roughly 503 ms recorded interval includes cleanup, not only Git execution.
Independent outcome review accepted this non-reproduction and its limitations.
The approved single-pass investigation is complete; any further execution needs
a new explicit scope decision.

The user then authorised one complete serial diagnostic suite using the same
reviewed instrumentation and full-suite ordering, with no retries or altered
limits. That run passed **851 tests with zero failures and one existing ignored
test**, across 35 target summaries (208.378s runner elapsed time). Its evidence
is in the diagnostic directory's `full-suite-1/` subdirectory.
The failure did not reproduce under instrumentation, even with the full-suite
workload. This does not identify the earlier failures' cause, establish a fix,
or automatically replace the failed uninstrumented validation gate.

Read-only analysis of that full run found all 17 targeted first viewports,
runtime rankings and initial actions matched the earlier diagnostic pass.
Retained observations show 34 successful GitHub requests, 197 publication
completions and final outcomes/captures for all 89 processes. There were 44
dropped runtime hooks; no malformed files or missing final process outcomes
were found. Unlike the earlier diagnostic pass, no Git deadline exhaustion
was observed.

The investigation therefore has no failing trace establishing historical
profile/capture loss, corroboration loss, deadline/freeze rejection or incorrect
ranking. Both approved diagnostic scopes are exhausted. The existing related
reliability todo has been updated rather than duplicated; tasks 7.4 and 7.5
remain open, and further execution or a maintained fix requires a new decision.
Independent final outcome review approved this stopping report, not
implementation sign-off. Strict OpenSpec validation and whitespace checks pass;
source/test/schema/Cargo hashes confirm both maintained and validation trees
remained unchanged throughout diagnosis.

Diagnostic provenance, diff, execution manifest and per-session evidence are at:

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-author-diagnostic-8veopl9u-evidence`

Build/test/package logs are retained under
`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-asset-evidence`.

## Actual-terminal experience

Used real PTYs at 40, 80, and 100 columns, each with normal styling and
`NO_COLOR=1`: 18 sessions total, all with bounded execution.

- Guided init completed with the existing six prompts and one completion.
- Guided add displayed a titled optional question with quiet source/ID context,
  accepted omission, and completed with one result.
- Adding an unsupported source failed before its deliberately invalid question
  definition was compiled: no prompt, nonzero status, compatibility-specific
  diagnostic and truthful no-change result.
- Resulting layer manifest kept name/author before compatibility and dependencies.

The native frames, stable source labels and quiet operation introductions retain
a consistent visual hierarchy and a straightforward flow. No new prompt, banner,
routine compatibility status or workaround was introduced. Plain output remains
understandable without colour. The error's longer recovery text uses the existing
shared diagnostic layout rather than a separate compatibility renderer.

Raw ANSI and stripped transcripts, plus disposable generated layers, are retained
at:

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-terminal-review-zywu5vaj`

## Completion and boundaries

Complete-change static/prose review, final execution evidence review and closing
strict OpenSpec validation are approved. No implementation gates remain for this
change. The package log includes metadata and yanked locked-dependency warnings;
successful packaging is not a claim that those warnings are resolved.

The shared reliability investigation remains open: this repair does not establish
the historical runtime cause. No archive, commit, push, package-version bump or
publishing action was performed.

## Approved completion path

After the bounded diagnostic scopes ended without a failing causal trace, the
user authorised a focused test-reliability repair. Independent review approved
the complete assertion map and implementation plan in
[test-reliability-plan.md](test-reliability-plan.md).

Known-ready UI cases retain exact selection and presentation assertions;
all 12 neutral-origin variants retain actual collectors and fixture repositories.
Actual init writing, request boundaries and selected-author persistence remain
required. Deadline/fallback tests remain separate and retain production limits.
The test-only helpers and cleanup contract were also independently approved.

The repair is implemented and independently approved, including its assertion
ledger and compatibility assessment. This is not a claim that the historical
runtime cause was found. Final full validation passed separately, as recorded
above. Earlier failures
and diagnostic limitations remain in this record. No further foundations revision
is needed for this prerequisite: production policy is unchanged, and the test
separation supports the existing correctness, safety and responsiveness values.

The component helpers and policy/default regressions passed scoped static review.
Ordinary non-test offline builds passed on stable and Rust 1.89.0. A fresh
stable test run then passed all 112 author-discovery tests plus the exact
default-selection test, including the new readiness/probe checks and advancing
shared-deadline regression. The complete binary test target compiled.
The same 112 tests and exact default test subsequently passed on Rust 1.89.0.

The replacement terminal/pipeline mapping and watchdog/cleanup handling received
independent review. It required context-command milestones, protection of the
cleanup reserve, PID-disappearance assertions and complete PID/FIFO handshakes.
Those corrections passed static re-review before execution.

Fresh stable and Rust 1.89.0 runs each passed the five replacement cases, the PID
parser regression and both retained fixture self-tests. This includes all 17
mapped UI/real-source cases and the setup error, panic, watchdog and two EOF
variants. The original three bodies were retained through this proof; their
bounded removal then deleted exactly their 211 lines, with no helper/import
deletions or changes to any remaining integration-test bytes. Independent final
migration review accepted the coverage preservation. Fresh full validation then
passed serially without diagnostic instrumentation, as recorded above.

## Documentation and planning review

First-reader review of maintained guidance, glossary links, current change
artifacts, and the unarchived formatting/answer decisions completed. References
distinguish stored values from canonical layout and historical behaviour from
current operation. Local-link, glossary-anchor and whitespace checks passed.
Strict OpenSpec validation passed; its telemetry upload reported a network error
after the successful validation result.

The foundations now explicitly describe layer support declarations and the
development/stable boundary, including concrete return-to-project examples.
These clarify the reuse-beyond-setup value without changing the core philosophy.
Publishing, graph traversal, rendering and migration work remain separately
pending.
