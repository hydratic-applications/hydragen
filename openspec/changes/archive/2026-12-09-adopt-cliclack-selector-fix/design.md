## Context

Hydragen currently requires and locks cliclack 0.5.6. In guided init, an Author
selector containing only GitHub organisation memberships, without project
attribution or corroborating repository context, initially selects
`Enter another author`, after the names. This avoids implying that
membership establishes authorship. In a long list, cliclack 0.5.6 can place that
selection outside its visible rows. Moving Up can also hide the selected name and
omit it from completion feedback even though the stored author is correct.

Two controlled pseudoterminal (PTY) tests in
`src/interaction/author_terminal.rs` retain the failing visibility assertions under
issue-specific ignore markers. The broader author feature was archived with these
accepted deferrals; [Hydragen #14][hydragen-issue] owns the follow-up.

### Upstream evidence checked on 2026-12-04

- [cliclack PR #116][upstream-pr] merged on 2026-10-30 at
  `90cc75eab66d02398bf733def9c06cf54f8bac66`.
- The [crates.io version record][crate-version] reports cliclack 0.5.7 published
  on 2026-10-30 and not yanked at review.
- The [published crate][crate-download]'s `.cargo_vcs_info.json` identifies that
  exact merge commit. Its registry checksum is
  `f5a017eb2baf257bfbdfa7966bd390eacb44f379bfe7131bb0478c64f8f2f390`.

This establishes that the fix is available through normal Cargo resolution. It
does not establish that Hydragen's regressions pass; implementation must supply
that evidence.

## Goals / Non-Goals

**Goals:**

- Adopt the published fix while keeping normal Cargo/crates.io installation and
  Rust 1.89.0 support.
- Make the selected action/name visible during native scrolling and show the
  accepted name on completion, without changing candidate order or metadata.
- Restore both deferred tests to ordinary execution and document measured results.

**Non-Goals:**

- New discovery sources, ranking, contact inference, prompts, or timing policies.
- A custom selector, dependency fork, vendoring, Git source, or local Cargo patch.
- Fixing [terminal-disconnection issue #19][terminal-issue], discovery timing
  flakes, or other upstream behaviour.
- Rewriting archives, broad dependency refreshes, or changing supported terminals.

## Decisions

### Require the fixed published version for downstream consumers too

Change the Cargo requirement to `cliclack = "0.5.7"` and update only that package
to 0.5.7 with Cargo's targeted update. Keep Cargo's normal compatible-version
range rather than introducing an exact-version pin. Review any unavoidable
transitive changes before accepting them; do not run a broad update.

A lockfile-only update is insufficient: downstream users resolving Hydragen as a
Rust dependency could still select the affected 0.5.6 version under the old
requirement. A Git dependency or local patch would unnecessarily complicate
distribution when the registry already contains the fix. Do not raise the MSRV
or change other dependency requirements to force the upgrade through.

### Keep native interaction and existing selection semantics

Use the existing cliclack selectors, renderer hooks, ordering, and typed actions.
Membership-only lists must still initially select `Enter another author`; do not
move it to the front, reduce the candidate list, or select an organisation as a
workaround. The intended implementation needs no production interaction change
beyond the dependency update. If tests expose another defect, report it before
adding a workaround or expanding scope.

The new `cli-interaction` delta adds a focused visibility requirement rather than
replacing the large guided-collection requirement or changing its defaults.
Review initial frames, navigation, and completed feedback together, including
plain/no-colour rendering and the existing contact selectors that share cliclack.

### Use the original regressions as acceptance gates

Before updating, run each deferred regression explicitly with its full test-name
filter and `--ignored --exact --test-threads=1`, recording the actual result.
The archived `long_membership` filter alone does not select the
`moving_up_from_long_membership_custom_visibly_selects_and_summarises_the_name`
test, so name both cases explicitly in the verification record.

After updating, remove only the two #115-specific ignores and stale deferral
comments. Preserve tests for the visible initial custom action, Up-selected
`Membership 19`, submitted-name feedback, returned author data, and custom empty
input. If strengthening initial-frame observation is necessary, assert it before
sending acceptance input rather than accepting text from a later frame.
Keep the child-only `terminal_driver` ignored: it is launched by the parent test,
not a separately runnable regression. Do not run all ignored tests indiscriminately.

Schedule PTY-heavy validation sequentially with existing bounded waits and child
cleanup. Run the normal suites, not only formerly ignored tests. Preserve
assertions and timing limits if a separate discovery flake appears; distinguish
that result from the display fix instead of masking it.

### Record completion here, not by rewriting accepted history

Write new results in this change's `verification.md` during implementation,
including tested revision, toolchains, platforms, commands, failures, and limits.
Remove the README's current display-limitation paragraph only after both
regressions and full validation pass. Add a concise Unreleased fix entry without
adding a new README implementation summary.

Leave the archived `suggest-init-author` tasks 3.3/4.5, evidence, and snapshots
unchanged. Their 25/27 completion state records the accepted scope at that time;
this change supersedes the outstanding work through #14. The issue's older
instruction to complete those archived checkboxes is satisfied by linking to the
new verified follow-up, not rewriting historical status.

### Apply existing foundations and design decisions without expanding them

This follows the foundations' DX value by restoring visible, understandable
selection and feedback without sacrificing alternatives, and its performance
value by retaining native bounded interaction.

Design questions 9 (agent/CLI interaction) and 10 (experience assessment) provide
relevant context. Their established selection and review rules already cover
this increment; no new ranking, agent interface, global performance target, or
terminal-support policy is selected. FOUNDATIONS.md, GLOSSARY.md, and the shared
question list need no new product belief, term, or resolved question for a
dependency-level repair.

## Risks / Trade-offs

- **Shared prompt dependency changes more than Author.** → Run all guided,
  contact, format, validation, cancellation, and flag-only regressions, plus
  captured-output and bounded actual-terminal reviews.
- **Compatibility may differ from the upstream test environment.** → Verify
  locked builds/tests on current stable and Rust 1.89.0, inspect packaging, and
  record hosted Linux evidence when an authorised PR exists. Report unexecuted
  platforms honestly; a macOS PTY result is not Windows runtime evidence.
- **Timing flakes can obscure results.** → Keep PTY work sequential, retain
  failure transcripts and existing bounds, and report unrelated failures rather
  than loosening checks or claiming an unqualified pass.
- **Initial-frame assertions may accidentally observe later output.** → Review
  the actual selected frame before input as well as submitted feedback; stored
  metadata alone cannot prove the display fix.

## Migration Plan

No layer manifest migration or user action is required. Before implementation,
check the worktree against current main, including merged PR #20, and preserve
its name-handling changes; do not mix a stale-main integration into this planning
diff. Adopt 0.5.7, enable the regressions, validate, then update current docs and
record evidence.

Commit/push, PR creation or merge, issue closure, and OpenSpec sync/archive remain
separate authorised actions. A later resolution of #14 must link to the
implemented fix and passing regression/terminal evidence, not merely the upstream
merge. If adoption fails, keep #14 open and the README limitation accurate;
do not publish a local workaround or weaken tests to manufacture completion.

## Open Questions

No product decision blocks this focused change. Hydragen-level test results,
MSRV compatibility, and actual-terminal behaviour remain verification work, not
claims made by this proposal.

[hydragen-issue]: https://github.com/hydratic-applications/hydragen/issues/14
[upstream-pr]: https://github.com/fadeevab/cliclack/pull/116
[crate-version]: https://crates.io/api/v1/crates/cliclack/0.5.7
[crate-download]: https://crates.io/api/v1/crates/cliclack/0.5.7/download
[terminal-issue]: https://github.com/hydratic-applications/hydragen/issues/19
