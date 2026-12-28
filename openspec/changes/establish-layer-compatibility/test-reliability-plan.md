# Author-discovery test-reliability repair

## Purpose and limits

This prerequisite repairs a test-structure problem found during compatibility
validation: several presentation tests require complete optional discovery data
without establishing that precondition. It does not claim to identify the exact
cause of the earlier intermittent failures.

Keep production behaviour unchanged: the 500 ms shared Git budget, 1,500 ms Author
wait, 15-second preparation lifetime, capture/cleanup limits, source order and
permission rules all remain. Do not add warm-ups, automatic retries, ignored
assertions, broader accepted outcomes or production test switches.

All implementation assets stay outside OpenSpec. This file is a review map, not
input to tests or build scripts.

## Coverage map

| Existing test and assertions | Retained coverage |
| --- | --- |
| `unicode_and_basic_summaries_stay_visible_without_guessing_project_entity_types`: project/Git/GitHub grouping, exact summaries, six candidate/action identities, focus styling, row stability, visible project author, prefix width, NO_COLOR in xterm and dumb modes | Move the complete presentation expectations to known-ready typed source publications in the existing controlled PTY driver. Publish records through the real validator/grouping boundary, not finished choices or a selected index. |
| Same Unicode/basic test: Skip and exact created document, including generated compatibility and omitted author | Exercise the shared `run_in` init path in the controlled driver and independently decode the created file. Returning `InitInput` alone is not persistence proof. |
| `unsupported_ambiguous_unmatched_and_personal_fork_context_stays_neutral`: all 12 origin configurations, upstream/push distractions, safe interpretation and non-execution canary | Retain these as real-collector, ready-before-UI pipeline cases. Use the real fixture repositories, fake `gh`, production collectors and request construction. Do not substitute a typed “neutral” result for the origin configurations. Existing real-Git interpreter tests also remain unchanged. |
| Same neutral-context test: exact initial Git author, organisation navigation and summary without remote corroboration, forbidden transcript strings, Skip, no premature file, exact final document | Preserve every assertion after explicitly requiring the expected identity/profile/membership evidence to be ready. Missing required data is a setup failure, never permission to accept a fallback. |
| Same neutral-context test: exactly two GitHub requests, host/REST-header/GraphQL boundaries, no authentication/private-email/repository/organisation probes, read-only Git and environment-observer checks | Keep the complete request-boundary helper against the actual fixture calls in all 12 real-collector cases. |
| `promoted_context_keeps_long_membership_lists_and_plain_actions_navigable`: widths 40/60/80 with 12 rows, exact contextual default/summary, all 32 other organisations, both action identities and summaries | Move these exact UI assertions to known-ready typed source publications and corroboration in the controlled PTY driver. Preserve all width and navigation loops. |
| Same promoted-list test: selected `Z organisation 31`, omitted contacts and exact written document | Complete the real shared init/write path and independently assert the decoded layer manifest at every width. |
| Same promoted-list test: 33-member API payload and request-boundary checks | Add a positive real-collector pipeline case with the original valid repository/profile/33-member fixture. Require the actual discovered default, choose `Z organisation 31`, verify persisted data and the complete request boundary. |
| Actual release executable dispatch, mode/stream behaviour and single guided completion | Retain existing production-binary tests, including `guided_input_and_single_completion_use_stderr_without_a_stdout_result`, excluded-route tests, other discovery/contact persistence cases and the real-Git equivalence tests. |
| Deadline, partial evidence, fallback, late publication, frozen choices, cancellation and process cleanup | Retain existing advancing-clock and real-process tests. Strengthen the shared-budget test by advancing controlled time during identity collection and asserting repository collection receives the original deadline, not a fresh 500 ms. |
| Typed initial actions for project, corroborated organisation, Git, profile, account, membership-only and empty evidence | Extend the existing small default-selection table using accepted grouped evidence. Keep the existing ranking/provenance matrices. |

The exact 12-case real-collector pipeline preserves the neutral-origin coverage;
adding a second copy of that matrix in repository unit tests is unnecessary.
Request or persistence assertions must not disappear merely because rendering
assertions move to the controlled driver.

Implemented replacement entrypoints in `src/interaction/author_terminal.rs`:

- `ready_unicode_and_basic_summaries_keep_exact_rows_and_persist_skip`
- `ready_promoted_memberships_keep_all_widths_actions_and_persist_last_author`
- `ready_real_neutral_origins_preserve_all_twelve_boundaries_and_written_skip`
- `ready_real_collectors_promote_from_thirty_three_memberships_and_write_selected_author`

Additional failure-path coverage lives in
`ready_pipeline_setup_failures_preserve_primary_error_and_acknowledge_owned_cleanup`
and `pipeline_source_pid_requires_a_complete_bounded_positive_record`. Both
existing identity-fixture self-tests remain in their original wrapper.

For each neutral-origin case, readiness must also establish that repository
inspection actually ran. Assert the exact ordered identity, working-tree and
raw-origin command milestones from the fixture call log. Require effective-origin
lookup in the five applicable variants, and forbid it after the no-origin or
unsafe-input early refusals. An available environment author and GitHub data
alone do not prove negative repository evidence was checked.

## Minimal implementation seams

### Source preparation and policy lane

Own `src/author_discovery/preparation.rs`, `src/author_discovery/mod.rs`,
`src/author_discovery/identity.rs`, and the relevant unit-test table in
`src/interaction.rs`.

- Extract the existing production source assembly into a private
  `Preparation::start_with_clock`; production `start` still supplies
  `Instant::now`.
- Expose the real source assembly only through the existing Unix test-only module.
  No release environment variable, argument, public API or alternate routing is
  added.
- Provide non-consuming test-only inspection of ready grouped evidence and
  worker/process completion. Do not freeze or empty preparation before its
  actual consumer.
- Strengthen the original-deadline regression and typed default table.

The proposed test-only interface is `start_real(directory, clock)`,
`ready_choices(&preparation)` and `completion_probe(&preparation)`.
`ready_choices` requires an open, non-fatal Ready preparation with no reserved
processes. It clones evidence under the state lock and groups it after releasing
the lock; scenario-specific source and corroboration assertions remain the
driver's responsibility.

The completion probe holds a private context handle, not ownership of preparation,
and observes coherent completed-lane/process/closed/fatal facts after preparation
is dropped. Saving it before readiness assertions allows cleanup checks on setup
failure and unwind. It adds no worker, wait or cancellation route.

### Terminal and integration lane

Own `src/interaction/author_terminal.rs`, the three implicated bodies in
`tests/interactive_init.rs`, and reusable terminal identity fixture support.

- Reuse the existing test-only terminal driver for ready Unicode/basic,
  promoted-list, neutral-real and positive-real scenarios.
- Extract the reusable identity fixture implementation into
  `tests/support/terminal_identity_fixture.rs`, retaining the existing fixture
  self-tests in their wrapper. Avoid importing integration-test-only globals into
  the binary unit driver.
- For complete-init scenarios, call `run_in` with parsed init arguments.
  Preparation starts inside its injected start closure, after the existing
  inspection/schema/name checks. Pass the unchanged production
  `interaction::collect_init_input` collector; `run_in` owns its guided session,
  creation, observation and completion.
- Migrate the three old test bodies only once replacement assertions exist.
  Leave other production-executable and timing tests unchanged.

## Ready-data precondition and cleanup

The ready-data fixture clock controls discovery policy time, not elapsed machine
time. Real-process capture and cleanup still use their existing bounds.

Use the existing six-second driver watchdog, reserving cleanup time within that
bound. On missing readiness, fatal setup, panic or unwind, cancel/drop preparation
and check the owned process/lane cleanup before reporting failure. A fixed policy
clock must not create an indefinitely running fixture.

Use preparation's existing drop/cancel ownership. Catch setup panics outside the
scope owning preparation, then inspect the saved probe. Require closed publication,
two completed lanes and zero reserved processes; retain the original failure even
if cleanup succeeds. These counters are logical acknowledgements, not proof that
every detached capture thread has exited, so existing real-process/PID tests remain
necessary. A partial-start error retains existing cancellation behaviour and may
not provide a probe. Report missing acknowledgement rather than treating outer
child termination as success.

Parent exit handling must begin cancellation at the work cutoff, not wait until
the cleanup reserve is exhausted. Forced outer termination remains a failure.
For newly introduced held-source failure fixtures, use a parent-owned,
close-on-exec FIFO guard: the source opens its read descriptor before publishing
its PID, and closing the guard can release it without signalling a recorded PID
or process group. Error, panic and watchdog regressions must prove source-PID
disappearance while that guard is still open, so the fallback guard cannot mask
missing preparation cleanup. A separate EOF case checks writer inheritance.
Initial acquisition must also be safe if owner closure precedes the handshake;
a later FIFO open must not wait indefinitely for a writer. Both parent and
driver must validate a complete positive PID marker, not file existence or a
partial numeric write. Include owner-closure-before-acquisition evidence as well
as the ordinary acknowledged-reader EOF case.

Require both `Ready` and the scenario's expected source/corroboration facts.
Completion of empty or partial discovery is not a passing success precondition.
The test driver may wait for this explicit condition; it must not sleep for a
guessed duration, warm external programs or change the production foreground wait.
Existing early-Name and real deadline tests continue to test responsiveness.

## Execution and review gates

1. Independently review this map, the seam design and cleanup ownership before
   changing implementation.
2. Implement the two non-overlapping lanes. Freeze the small test-only helper
   interface before terminal integration depends on it.
3. Validate new/repaired unit and terminal targets on stable and Rust 1.89.0.
   Compare each relocated assertion against this map and review the compiled
   non-test path for unchanged behaviour.
4. Run fresh, uninstrumented full stable/MSRV validation and no-OpenSpec
   build/test/package checks, then helper/evaluator checks. Diagnostic hooks stay
   in their disposable copy.
5. Obtain final review and close tasks only with actual evidence. Preserve the
   earlier failed runs and distinguish the repaired test preconditions from an
   unproven historical runtime cause.

## Compatibility impact

The intended impact of this bounded prerequisite is `none`: test coverage is
reorganised and strengthened, while the private clock delegation must preserve
production source assembly and real-time behaviour. Add a maintained assessment
under `changes/versioning/` with concrete test and non-test-build evidence.
If implementation changes a public contract or discovery behaviour, stop and
review that departure rather than classifying it as test-only.
