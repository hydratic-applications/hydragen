## Why

Guided init can hide the selected Author option and its completion feedback when
only a long list of GitHub organisation memberships is available. The upstream
fix is now published in cliclack 0.5.7, so Hydragen can resolve
[issue #14](https://github.com/hydratic-applications/hydragen/issues/14) through a
normal dependency update rather than retain the accepted display limitation.

## What Changes

- Raise the cliclack dependency requirement from `0.5.6` to `0.5.7` and update the
  lockfile to that published version, without a fork, vendored code, Git dependency,
  or local Cargo patch.
- Make native Author selector visibility explicit: the initially selected
  `Enter another author` action must be visible in long membership-only lists,
  moving Up must visibly select the preceding name, and accepting it must show
  that name in completion feedback.
- Enable both existing issue-specific deferred regressions without weakening
  their visibility or returned-value assertions.
- Preserve candidate order, membership-only default selection, compact source
  summaries, contact handling, cancellation, and ordinary Cargo installation.
- After verification, remove the current README limitation and record resolution
  evidence in this new change. Leave the archived author-suggestion checklist and
  its historical accepted deferrals unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli-interaction`: Add explicit initial-selection, navigation, and completion
  visibility requirements for a long membership-only Author selector, without
  changing which author is selected or stored.

## Impact

Implementation will affect `Cargo.toml`, `Cargo.lock`,
`src/interaction/author_terminal.rs`, and the current README limitation, with a
focused changelog entry and verification evidence. Existing controlled-terminal
and production CLI tests will verify the shared prompt dependency on current
stable Rust and the declared Rust 1.89.0 minimum.

This is a planning change only. Dependency adoption, runtime validation, commit,
push, merge, issue closure, and OpenSpec sync/archive are not performed by creating
this proposal.

## Non-goals

- Changing author discovery, ranking, contacts, source summaries, or wait budgets.
- Fixing terminal-disconnection issue #19 or the separately tracked discovery
  timing failures.
- Broad dependency upgrades, custom scrolling/rendering, or new terminal support
  restrictions.
- Changing the layer manifest schema, command syntax, coverage policy, or MSRV.
- Reopening or rewriting archived OpenSpec work.
