# Cliclack selector fix verification

## Status

Implementation and local verification completed on 2026-12-09. The published
cliclack 0.5.7 fix resolves both retained display regressions in this checkout.
The maintainer subsequently authorised committing this verified change as
`15743e7`. At completion of local verification, no issue closure, publication,
push, PR creation/merge, or OpenSpec sync/archive had occurred. The later
authorised sync/archive is recorded below. Hosted Linux testing and coverage
remain delivery-stage checks, not results established by the local evidence.

## Baseline and release provenance

- The initial worktree was at `973423dab65c10bc95eca79d2313e68be9a3ed06`,
  with only this session's untracked proposal directory present.
- Fetched current main and fast-forwarded the existing branch to
  `4ec5de3814452466e82efaf8b91c864e40744103`, the merged PR #20 revision.
  No merge commit or reset was used; PR #20's name handling remains intact.
- Rechecked the cliclack 0.5.7 registry record and downloaded crate on 2026-12-09.
  It is not yanked. The downloaded archive's SHA-256 matches both the registry
  checksum and the design:
  `f5a017eb2baf257bfbdfa7966bd390eacb44f379bfe7131bb0478c64f8f2f390`.
  Its `.cargo_vcs_info.json` identifies upstream PR #116's merge commit
  `90cc75eab66d02398bf733def9c06cf54f8bac66`.
- Host: Apple Silicon macOS (`aarch64-apple-darwin`). Current installed stable is
  Rust 1.99.1 (`58cf8f9c3`, 2026-10-13). Installed Rust 1.89.0 with the minimal
  profile for the declared minimum-version checks. Rustup temporarily selected
  that new compiler as default; immediately restored the previous no-default
  state. All validation commands select an explicit toolchain.

Sources: [Hydragen PR #20](https://github.com/hydratic-applications/hydragen/pull/20),
[upstream PR #116](https://github.com/fadeevab/cliclack/pull/116),
[registry record](https://crates.io/api/v1/crates/cliclack/0.5.7),
[published archive](https://crates.io/api/v1/crates/cliclack/0.5.7/download).

## Pre-upgrade regressions

Both tests executed exactly one test against main `4ec5de3` with cliclack 0.5.6,
on stable Rust 1.99.1, before any dependency or test changes:

```sh
cargo +stable test --locked --bin hydragen interaction::author_tests::long_membership_only_selector_visibly_selects_custom_and_enter_opens_empty_input -- --ignored --exact --test-threads=1
cargo +stable test --locked --bin hydragen interaction::author_tests::moving_up_from_long_membership_custom_visibly_selects_and_summarises_the_name -- --ignored --exact --test-threads=1
```

Each returned exit 101 at its intended visibility assertion, not a fixture,
compilation, or zero-test failure:

- The initial selector rendered Membership 00–06 with no selected custom action.
  Enter still opened custom text, and empty submission correctly omitted author.
- Queued Up/Enter returned `{"author":{"name":"Membership 19"}}`, but both the
  selected-name and submitted-name visibility assertions were false. The
  transcript after input started at Author email, with no Author completion row.

Full local logs/transcripts are retained in Git-ignored
`target/cliclack-verification/pre-upgrade-1.log` and `pre-upgrade-2.log`.
These temporary logs are supplementary; this record and the unchanged assertions
preserve the measured outcome. The child-only driver was not run independently.

## Post-upgrade validation

### Dependency and targeted regressions

- Set the normal compatible Cargo requirement to `cliclack = "0.5.7"` and ran
  `cargo +stable update -p cliclack --precise 0.5.7`. The lockfile diff changes
  only cliclack's version and checksum; no transitive package changed.
- Removed both #115-specific ignores, retaining the child-only driver ignore.
  Before strengthening observations, each original regression passed as one
  ordinary, non-ignored test on stable 1.99.1.
- Strengthened both tests to observe the complete initial Author frame before
  input; the initial custom-action visibility check can no longer find a later
  frame. Preserved the original metadata, queued Up/Enter, selected-name, and
  completion-feedback assertions.
- Added a no-colour long-list test for `TERM=xterm-256color` and `TERM=dumb`.
  Each visits all twenty names in both native directions, verifies the actual
  `(GitHub organisation)` summaries and custom/Skip action order, accepts Skip
  without contact prompts, and separately checks Escape/Ctrl-C cancellation.
  The existing driver enforces `NO_COLOR=1` and `CLICOLOR=0`, isolates sources and
  credentials, bounds waits, restores terminal modes, and checks no layer
  manifest was created.
- All three targeted tests passed individually under ordinary execution:
  `cargo +stable test --locked --bin hydragen <full-name> -- --exact --test-threads=1`.
  Final names are the two baseline names plus
  `interaction::author_tests::long_membership_lists_without_colour_preserve_all_names_actions_and_cancellation`.
  Logs: `target/cliclack-verification/post-upgrade-{1,2,3}.log`;
  unchanged-assertion runs: `post-upgrade-original-{1,2}.log`.

### Full validation

Executed sequentially so PTY suites did not compete with one another:

```sh
cargo +stable build --locked
cargo +stable test --locked -- --test-threads=1
cargo +1.89.0 build --locked
cargo +1.89.0 test --locked -- --test-threads=1
cargo +stable fmt --check
cargo +stable clippy --locked --all-targets --all-features -- -D warnings
```

- Both builds passed.
- Both full test suites passed: **813 passed, zero failed, one ignored** each.
  The remaining ignore is the intentional child-only `terminal_driver`;
  both formerly deferred regressions run normally. Production CLI captured-output
  and real-PTY integration suites are included, not only injected collector tests.
- Formatting passed.
- The first Clippy invocation could not run because the stable-toolchain
  component was absent. Installed it with
  `rustup component add --toolchain stable clippy`; the same lint command then
  passed with warnings denied.
- No discovery timing failure occurred in these full runs. This does not claim
  that the separately tracked intermittent failures or #19 are fixed.

Logs: `target/cliclack-verification/{stable,msrv}-{build,test}.log`,
`fmt.log`, the initial `clippy.log`, and passing `clippy-installed.log`.

### Supporting Python checks

Python 3.14.6:

- `python3 scripts/check_rust_version.py`: passed, MSRV 1.89.0.
- `python3 -m unittest discover -s tests/rust_version -v`: 24 passed.
- Created `target/coverage-venv` and installed the documented isolated
  `diff-cover[toml]==10.6.0`. Set `DIFF_COVER` to that environment's executable.
- First coverage-policy run: 49 passed, one failed at
  `test_preparation_normalizes_and_preserves_full_inventory` because the
  temporary LCOV source path used macOS's `/var/...` alias instead of canonical
  `/private/var/...`. No assertions, verifier rules, or thresholds changed.
- Reran `python3 -m unittest discover -s tests/coverage -v` with
  `TMPDIR=/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode`:
  all 50 passed, including the original failing case.

Logs are in `target/cliclack-verification/`, notably
`coverage-policy-tests.log` and `coverage-policy-tests-canonical-tmp.log`.
These are helper/policy results, not measured coverage or hosted Linux evidence.

### Actual PTY interaction and visual review

After the full suites finished, ran 24 additional sessions of the production
collector through its existing injected-source child driver. All three standard
streams were real terminals; no production fixture flag or environment hook was
added. Each session used a fresh isolated directory and environment, without
real account data, credentials, tools, or network discovery.

The matrix was 80/40 columns, colour enabled/disabled, with six sessions per
combination: Up then accept, empty custom entry, Skip, Escape, Ctrl-C, and
email/URL selection. All 24 passed, including exact returned author/contact data,
terminal-setting restoration, nonzero cancellation, and no layer manifest writes.
The normal production CLI's file-writing behaviour is covered by the full
integration suites above.

Reviewed the initial, navigated, completed, custom-entry, contact, and format
screens using the actual PTY output interpreted by the pyte terminal emulator.
PNG replays and text screens are under
`target/cliclack-verification/terminal-review/`, with `results.json` and raw
`.ansi` transcripts. The local runner is
`target/cliclack-verification/review_terminal.py`; pyte and Pillow are isolated
developer tooling in `target/terminal-review-venv`, not project dependencies.

Observed:

- **Beauty:** selected rows, stable compact source summaries, native frame
  alignment, and completed-name feedback remain coherent with contact and format
  prompts. No new renderer, icons, branding, or layout workaround was introduced.
- **Enjoyment:** the default action is immediately visible without exploratory
  keypresses, and accepting a name leaves recognisable feedback. This is a
  reviewer judgement, not a usability study.
- **Functionality:** initial view shows Membership 14–19 and the selected custom
  action; Up visibly selects Membership 19; acceptance displays that exact name.
  Empty custom entry and Skip omit author, while contacts preserve selected data.
- **Ease of use:** native navigation and action order remain familiar, with
  meaningful focus and completion even without colour. At 40 columns the existing
  explanatory text and some source labels wrap; the selected action/name remains
  visible without imposing a new minimum width.

Replay limitations: these are real PTY interactions with emulator-generated
screens, not screenshots of a desktop terminal application. The chosen replay
font lacks the braille branding glyphs, so its square substitutes are not evidence
of a Hydragen rendering defect and were excluded from branding judgements.
Unexecuted platforms, screen readers, and every terminal/font combination remain
unverified.

The first local Python review runner blocked while reaping a PTY child. Stopped
that owned runner and corrected its drain/close/reap ordering and final EOF-state
observation; the final 24-session run completed. No production interaction or
Rust test cleanup was changed to address this local review-tool problem.

### Packaging and downstream dependency resolution

- `cargo +stable package --allow-dirty --locked --no-verify --offline` succeeded,
  producing the ordinary registry source archive. It warned about existing
  missing package metadata and already-locked yanked versions
  (`pin-project-lite` 0.2.17 and `serde`/`serde_core`/`serde_derive` 1.0.229).
  These were not introduced or updated by this focused cliclack change; no broad
  dependency refresh was attempted.
- Extracted that archive into
  `target/cliclack-verification/package-source/hydragen-0.1.0`, omitting
  `openspec/` before extraction. The extracted normalized Cargo metadata requires
  cliclack `0.5.7` with no patch or replacement. A targeted offline downgrade to
  0.5.6 was rejected specifically because it cannot satisfy `^0.5.7`.
- From that source, both `cargo +stable build --locked --offline` and
  `cargo +1.89.0 build --locked --offline` passed using a new isolated
  `CARGO_TARGET_DIR=target/cliclack-verification/package-build` (absolute path in
  the runner). Neither build could read OpenSpec files or reuse the worktree's
  compiled outputs. Normal cached registry source dependencies were available.
- Verified every extracted Rust source byte and Cargo.lock against the tested
  checkout. The packaging run preceded only README/changelog/evidence edits;
  the runtime and test sources remain identical.

Logs: `package-reject-0.5.6.log`, `package-stable-build.log`, and
`package-msrv-build.log` under `target/cliclack-verification/`.
No release, crates.io publication, or global Hydragen installation was performed.

## Tested source identity

Validation ran against the implementation's working-tree diff from main
`4ec5de3814452466e82efaf8b91c864e40744103`. The only implementation/dependency
changes are the Cargo requirement/lock entry and the focused terminal tests;
other production Rust files, schemas, and CLI policies remain unchanged.

SHA-256 of the tested files:

- `Cargo.toml`:
  `1ca6faace4dc1f9f3b878100dfa89f0ce8607bcb0d9bf4b275e7149e0dd3f009`
- `Cargo.lock`:
  `fe9fb136583365d2251b557bd352f8d5b9e271fbc5c7d49e5521af9556691a34`
- `src/interaction/author_terminal.rs`:
  `86114e52f031653b3e1e59cfdd3f99bd5c10535039731bacf1a33dae44d711c3`

## Documentation, specification, and scope review

- Removed only the current README limitation; retained author selection rules,
  contact-publication guidance, offline behaviour, and merged PR #20's Name
  guidance. Added one concise Unreleased fix entry. Read the revised text as a
  first-time user: it explains the current flow without requiring this issue's
  history or adding implementation detail to the README.
- Reviewed all three delta scenarios against the enabled initial/custom-entry
  test, queued Up/Enter and completion test, new no-colour navigation test, and
  the 24-session review. Candidate order, membership-only defaults, source
  summaries, contacts, no-early-write behaviour, and cancellation remain intact.
- Strict validation passed for this change and all ten maintained specs.
  `git diff --check` passed. No archived files or maintained specifications were
  changed; delta sync/archive remain separate actions.
- Reassessed FOUNDATIONS.md, GLOSSARY.md, and the open questions after the change:
  no new product belief, term, or unresolved design choice was introduced. The
  native dependency repair fulfils the existing DX/performance values without
  changing ranking, input policy, or wait limits.

## Prepared resolution summary for Hydragen #14

Hydragen now requires the published cliclack 0.5.7 release containing upstream
PR #116. Both original #115-specific regressions are enabled and pass; strengthened
initial-frame and no-colour long-list coverage also pass. Selected actions/names
are visible and the accepted name appears in completion feedback without changing
ordering or metadata. Stable and Rust 1.89.0 suites, lint, supporting checks,
normal packaging, and bounded terminal review passed locally. The README
limitation is removed.

This new change supplies the follow-up evidence for archived
`suggest-init-author` tasks 3.3/4.5; their historical accepted-deferral record
remains unchanged. After separately authorised delivery and successful matching
hosted checks, link this evidence and the delivered fix when closing #14.
Issue closure itself has not been performed.

## Authorised specification sync and archive

On 2026-12-09, the maintainer selected this change for archival and explicitly
approved syncing its delta first. The maintained CLI interaction specification
now includes the one added requirement and its three scenarios verbatim, without
modifying or removing existing requirements. Strict change/specification
validation and whitespace checks passed; all four artifacts and 13 tasks were
complete before archival.

Archive destination:
`openspec/changes/archive/2026-12-09-adopt-cliclack-selector-fix/`.
This records the completed local change, not a GitHub merge or issue closure.
Push and PR creation were separately authorised after sync/archive; hosted
workflow results must be assessed at the delivered revision.
