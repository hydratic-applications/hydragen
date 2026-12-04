# Verification: safe init layer-name suggestions

## Status and environment

Verification performed on 2026-12-03 on Apple Silicon macOS, on branch
`fix/init-name-suggestions`. The changes were uncommitted during verification.
Runtime and schema correctness review is accepted. A complete current-Rust run passed **810 tests,
zero failures, three existing ignores** on both Rust 1.96.0 and minimum-supported
Rust 1.89.0. Product/contributor documentation and four maintained capabilities
are aligned, and final independent review accepted the change without blocking
findings. All 20 implementation tasks are complete.
Earlier intermittent contextual-author fixture failures
are not claimed fixed by the passing run.

The current local compiler is Homebrew Rust 1.96.0, selected for each command
through `PATH=/opt/homebrew/opt/rust/bin:$PATH`. Rust 1.89.0 was installed in an
isolated temporary `RUSTUP_HOME`, without changing the user's normal Rust setup:

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-init-name-msrv`

No merge, archive, release, remote push, CI-setting change, or normal identity
configuration change was performed as part of verification; subsequent PR
publication is a separate action. No Windows or Linux runtime verification is
claimed. Local Python policy checks are not instrumented coverage measurements.

## Implemented behaviour and focused evidence

- Basename-only suggestions: `HT001` → `ht001`, `My_Project` → `my-project`,
  `123` → `123`; parent path components do not become metadata.
- Limited Latin accent removal: `Café` → `cafe`, `Crème_Brûlée` →
  `creme-brulee`, and equivalent composed/decomposed spellings agree.
- Unsupported characters, scripts and symbols do not disappear to salvage a
  partial name. Tests cover standalone/misplaced accents, variation selectors,
  enclosing/keycap marks, ligatures and canonical symbol substitutions.
- Guided init with no suggestion opens required Name input. Empty and invalid
  answers stay editable, explicit accepted spelling remains exact, cancellation
  cleans up owned work, and no file is created before complete valid input.
- Flag-only, non-interactive, CI and redirected-stream routes use the same
  deterministic candidate or require `--name`, with no questions or author lookup.
- Known name failures explain their applicable causes after schema rejection.
  Uppercase-only feedback omits unrelated syntax; combined uppercase/length and
  character failures retain each cause. Stale or unreviewed schema policies retain
  structured fallback. The maintained schema itself is unchanged.

Workers established failing-first regressions for uppercase directory suggestions
and cause-specific feedback. Focused checks passed:

- 50 captured init tests, covering all five output formats.
- Seven suggestion unit tests on current Rust and Rust 1.89.0, locked and offline.
- 125 library tests, including post-rejection diagnostic and policy-approval tests.
- Diagnostic safety, loaded-layer/add and schema integration checks.
- Targeted terminal tests for normal, narrow, basic and colour-disabled terminals,
  empty Name retry, overrides, cancellation, one preparation attempt, residual
  waiting, and the original preparation lifetime.
- The required-Name and preparation pair passed under the normal parallel test
  schedule after correcting the test-clock boundary.

Focused counts overlap; they are not added into a claimed full-suite total.

## Independent captured CLI checks

The coordinator ran the built binary in disposable directories with
`init --non-interactive --format json`. Results were retained at:

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/init-name-final-captured-evidence.json`

`HT001`, `My_Project`, precomposed/decomposed `Café`, and `123` produced the expected
exact JSON names. Each successful directory contained only `layer.json`, with one
stdout completion and empty stderr. An explicit `explicit_name` override was
preserved.

Unsupported `東京-project` and invalid-prefix `.hidden` automated invocations
exited 1, wrote nothing, identified the basename and actual suggestion problem,
and advised `--name` without implying the full absolute path was a layer name.
Explicit `--name HT001` exited 1 without a write and reported:

```text
Error: Invalid value for '--name'.

  Name contains uppercase letters. Use lowercase letters.
  Tip: Correct '--name' using the guidance above; names are not rewritten automatically.

  No files were changed.
```

## Terminal and wording review

Reviewed retained real-terminal screens and plain/redraw output under:

- `.../opencode/init-name-followup/`
- `.../opencode/init-name-lock-followup/`

These refer to the approved temporary directory above, not files required by
runtime or tests. The captures show empty required Name, native `Input required`
feedback, uppercase/non-ASCII correction, preserved scoped/underscore explicit
answers, optional skips, format completion and single cancellation reporting.
No author-wait spinner competes with active Name input.

Review against the four DX goals:

- **Beauty:** Existing hierarchy, frames, severity styling and plain equivalents
  are preserved; missing suggestions add no warning ceremony or fabricated value.
  Narrow terminals retain native wrapping, including word splits at small widths;
  this is not a claim of redesigned narrow-terminal typography.
- **Enjoyment:** Straightforward suggestions avoid an unnecessary failure/retry
  before starting. The absence of a suggestion is an ordinary input state.
- **Functionality:** Candidates remain schema-validated; explicit names are not
  transformed; route separation, no-early-write and cancellation checks remain.
- **Ease of use:** Feedback names the actual applicable cause rather than listing
  every rule. Name remains visibly required when no default is available.

This is grounded terminal/copy review, not user-research evidence or a claim
that passing snapshots alone establishes experience quality.

## Integration results and investigated failures

Commands:

```sh
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline -- --test-threads=1
python3 -m unittest discover -s tests/coverage -v
python3 -m unittest discover -s tests/rust_version -v
python3 scripts/check_rust_version.py
git diff --check
```

Formatting and strict all-target Clippy passed after one mechanical line-wrap
correction. All 50 coverage-policy checks passed with pinned diff-cover 10.6.0 and
a canonical `/private/var/...` `TMPDIR`; all 24 Rust-version helper tests and the
MSRV declaration check passed.

Initial full serial runs exposed stale expectations after the final concise
wording change, and byte-counting help assertions involving `café`. These were
corrected to assert actual causes and terminal display width while preserving
the column bounds, intact-token exception, stream and safety checks.

Independent review found that a new timing test started its clock before waiting
for the terminal-session mutex. The test now acquires the mutex first, then starts
the clock and spawns through `spawn_with_lock`. The one-second first-prompt and
15-second preparation bounds were not increased. A tab-containing filesystem
fixture is now Unix-only; portable Unicode coverage remains on every platform.

Existing real-Git contextual-author tests intermittently failed to promote the
repository organisation even though GitHub membership discovery succeeded.
One failing test passed nine isolated reruns; a traced successful case used all
four expected read-only Git commands in about 26 ms. A later full run failed a
different contextual UI test with the same absent-corroboration symptom.
Their lower-level cause is not yet established; passing reruns are not a fix.

During focused work, first-prompt timing also sometimes measured 1.00–1.14 seconds
against the unchanged one-second bound. The mutex correction is not an established
explanation for these serial observations. Both uncertainties remain visible;
no ignores, larger runtime budgets or weakened promotion expectations were added.

After the bounded investigation and diagnostic instrumentation, a complete
current-Rust serial run passed all 810 tests, with zero failures and the same
three existing ignores. This includes all 72 interactive-init tests and 19
discovery-route tests. The result and aggregate counts were inspected at
completion. Its raw log was originally retained at:

`/Users/Leyton/.local/share/opencode/shell/4d2e9f14c6fccc13bd53c867864c57039282fea4/sh_23b7754a00013nYWs3AJpt6O0C.out`

That raw current-Rust log was no longer available in managed tool storage at final
review. The recorded completion and observed counts remain, but independent
reinspection of that raw log is not available. No extra run was performed solely
to replace it.

Operation evidence was retained under `.../opencode/init-name-complete-traced/`.
Despite that directory name, the extra `HYDRAGEN_TRACE_NATIVE_GIT=1` environment
variable in this run is not the fixture's low-level trace gate. Do not infer
low-level Git tracing from this run; the targeted investigative traces above
used the actual `HYDRAGEN_CONTEXT_TRACE` gate. The minimum-Rust run uses that
correct gate.

The unproven initial-Git-result and serial prompt-timing observations are tracked
as a separate project follow-up. The passing complete run establishes the result
of this invocation, not a resolution of intermittent fixture reliability.

## Dependency and performance observations

Selected `unicode-normalization` 0.1.26 declares Rust 1.36 and
`(MIT OR Apache-2.0) AND Unicode-3.0`. Its only newly activated transitive package,
`tinyvec` 1.13.3, states Rust 1.47 in its README and offers
`Zlib OR Apache-2.0 OR MIT`. Locked offline Rust 1.89.0 binary checking and the
seven suggestion unit tests passed. A subsequent complete locked/offline serial
Rust 1.89.0 suite also passed all 810 tests, with zero failures and the same three
existing ignores; its locked/offline build passed separately.

Minimum-Rust commands used the isolated `RUSTUP_HOME` above and
`RUSTUP_TOOLCHAIN=1.89.0`:

```sh
env RUSTUP_HOME=/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-init-name-msrv \
  RUSTUP_TOOLCHAIN=1.89.0 HYDRAGEN_CONTEXT_TRACE=1 \
  HYDRAGEN_OPERATION_EVIDENCE=/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/init-name-msrv-final \
  cargo test --locked --offline -- --test-threads=1
env RUSTUP_HOME=/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-init-name-msrv \
  RUSTUP_TOOLCHAIN=1.89.0 cargo build --locked --offline
```

Full minimum-Rust log, copied from managed tool storage at final review:

`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/init-name-msrv-full-test.log`

Actual fixture tracing and operation screens/calls were retained under
`.../opencode/init-name-msrv-final/`. No source change was needed for the
minimum compiler. Neither passing invocation resolves the separately recorded
intermittent observations.

Primary package evidence:

- [unicode-normalization 0.1.26](https://docs.rs/crate/unicode-normalization/0.1.26)
- [Unicode notice](https://docs.rs/crate/unicode-normalization/0.1.26/source/LICENSE-UNICODE)
- [tinyvec 1.13.3](https://docs.rs/crate/tinyvec/1.13.3)

The packages are downloaded by Cargo, not vendored. Unicode's copyright and
permission notice accompanies the targeted repository notice update; choosing a
code-license alternative does not remove Unicode-3.0 obligations. A complete
target-specific compiled-release license/notice bundle is separate release work.

Rough local debug-build observations: binary size increased from 28,449,512 to
28,724,856 bytes, about 269 KiB / 0.97%. Twenty `--version` process samples had
medians of 3.801 ms before and 4.418 ms after; first/cold maxima were much larger.
These small uncontrolled samples are not evidence of a startup regression or a
general performance guarantee. Name conversion uses local maintained Unicode
data and schema validation, without network access.

## Final gate

All ten maintained specifications and this change pass strict validation.
An independent structural check retained all 62 original requirements across the
four affected capabilities, matched all ten delta requirements to maintained
content, and preserved unrelated requirement bodies (excluding boundary blank
lines where requirements were appended). Only the approved obsolete early-failure
scenario was replaced. Archived artifacts and schema content remain unchanged.

The documentation lane checked 147 local Markdown links/anchors, nine
exact-version dependency links, and exact Unicode-notice correspondence with the
downloaded license. Coordinator first-time-reader review confirmed that
suggestions, explicit answers, directory spelling and automated fallback are
distinguished without relying on the prior discussion. The existing eight
foundation values remain intact; no glossary meaning was added.

Final post-integration formatting, strict all-target locked/offline Clippy and
whitespace checks pass. The all-changes validation surface still contains the
unrelated existing `add-validate-command` proposal without delta specifications;
that is not a failure of the ten maintained specs or this implemented change.

Final independent review accepted the documentation and overall naming-change
gate without blocking findings. It independently checked the retained minimum-
Rust result and accepted the earlier runtime/test review fixes. The current-Rust
raw-log availability correction above was the only remaining evidence-reference
follow-up and is now recorded.

The contextual fixture investigation is retained as a separate unresolved
follow-up rather than misrepresented as a fix. No commit, push, merge or archive
is implied by completing implementation and review.
