## 1. Confirm the implementation baseline

- [x] 1.1 Check current main and the implementation worktree, including merged PR #20; preserve its name-handling changes and unrelated work. Reconfirm the published 0.5.7 source/checksum against the design without upgrading packages yet.
- [x] 1.2 Create this change's verification.md and record pre-upgrade results for both exact deferred test names under `interaction::author_tests`, running each with `--ignored --exact --test-threads=1`. Retain failure transcripts, confirm actual test execution rather than a zero-test pass, and distinguish visibility failures from fixture failures.

## 2. Adopt and verify the published selector fix

- [x] 2.1 Set `cliclack = "0.5.7"` in Cargo.toml and target only cliclack 0.5.7 in Cargo.lock. Review the dependency diff and any unavoidable transitive changes; retain ordinary registry resolution, Rust 1.89.0 support, and no fork, vendoring, Git source, or local patch.
- [x] 2.2 Remove only the two #115-specific ignore markers and stale deferral comments in src/interaction/author_terminal.rs. Preserve the original visibility, completion, and returned-value assertions, keeping the child-only terminal_driver ignored.
- [x] 2.3 Verify the initial custom-action frame before any acceptance input, strengthen observation only if needed, and pass both original regressions through ordinary non-ignored execution. Retain the queued Up/Enter case, exact accepted `Membership 19` feedback, and empty-custom-input omission without reordering candidates or changing defaults.
- [x] 2.4 Add or extend deterministic controlled-terminal coverage for these long-list cases with colour disabled, retaining candidate/action order, readable selection/completion, existing contact behaviour, bounded waits, and cleanup. Use injected fixtures, not real accounts or network discovery.

## 3. Validate compatibility and the shared CLI experience

- [x] 3.1 Run locked builds and full Rust tests on current stable and Rust 1.89.0, scheduling PTY-heavy work sequentially; run formatting and locked all-target/all-feature Clippy with warnings denied. Preserve timing assertions and report unrelated discovery flakes separately with their failure evidence.
- [x] 3.2 Run the Rust-version helper/checker and Python coverage-policy suites using the documented isolated pinned diff-cover setup; preserve coverage thresholds, workflow behaviour, and schema rules. Record executed commands and results, not assumed hosted coverage.
- [x] 3.3 Review bounded actual-terminal initial selection, Up/navigation, completion, custom entry, Skip, cancellation, and shared contact/format prompts at representative normal/narrow widths with colour enabled and disabled. Assess beauty, enjoyment, functionality, and ease of use explicitly alongside captured-output tests; retain useful evidence and truthful platform limits.
- [x] 3.4 Verify normal Cargo source packaging and a fresh packaged build without local overrides or OpenSpec inputs. Inspect the packaged dependency requirement and confirm that 0.5.6 cannot satisfy it; make no crates.io publication or global installation.

## 4. Document the verified result and prepare issue resolution

- [x] 4.1 After passing validation, remove only the README's current #115 limitation and add a concise Unreleased changelog fix. Complete a first-time-reader review and confirm no foundations, glossary, or unrelated documentation changes are needed.
- [x] 4.2 Complete verification.md with tested revision, toolchain/platform identity, both restored regression results, normal-suite results, terminal evidence, packaging checks, and remaining limits. Record hosted Linux testing/coverage results only if an authorised PR exists; otherwise identify that delivery-stage check as pending rather than claiming it passed.
- [x] 4.3 Strictly validate this change and maintained specs, review the implementation against all delta scenarios, and prepare an evidence-backed resolution summary for #14. Keep archived suggest-init-author tasks/evidence unchanged; leave commit/push, PR creation/merge, issue closure, and OpenSpec sync/archive for separate authorisation.
