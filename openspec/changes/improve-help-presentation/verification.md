# Help presentation verification

**Status:** Complete, including the global terminal-spacing/shared-diagnostic-
syntax refinement. The final current full suite passed 836 tests, 0 failed,
1 existing ignored. Initial-implementation evidence is labelled separately.

## Environment and scope

- Date: 2026-12-28.
- Checkout: feat/improve-help-presentation, containing the implementation and
  planning changes reviewed here.
- Platform: Apple Silicon macOS.
- Rust: installed stable 1.99.1; this shell has no default toolchain, so commands
  explicitly select `+stable`.
- All builds/tests use OpenChamber heavy-job admission and foreground claims.
- Answer parsing and layer-manifest operations are unchanged. Optional unwrapped
  single-layer answers are a separate proposal, not an implemented capability.

## Initial-implementation core evidence

The core lane ran:

```sh
cargo +stable test --locked --bin hydragen -- --test-threads=1
```

Result before review corrections: **318 passed, 0 failed, 1 ignored**.
Formatting and whitespace checks passed at that point.

Coverage includes native/authored style roles, command-scoped labels, exact
documentation URL, short/long help recovery, ambiguous/unmatched safe fallback,
continued example arguments, plain/styled equivalence, and parser isolation.

Review found additional acceptance work despite those passing assertions:

- Preserve combining characters and joined emoji when removing trailing spaces.
- Wrap the root overview at narrow widths rather than exempt all Usage lines.
- Replace independent native long-help labels as well as short-help labels.
- Use command terminology in application-owned typed diagnostic summaries.

Those corrections are implemented and passed a second read-only core review.
The same admitted serial binary command then passed **321 tests, 0 failed,
1 ignored**. Formatting and whitespace checks also passed. Root and add help
usage now wraps through native help content without changing canonical parser
usage; blanket usage-line exemptions were removed.

The existing command-conflict adapter shape without `InvalidArg` still takes
its established opaque fallback. The wording-only correction does not change
that classification or rewrite its faithful fallback details. Tests cover
command terminology in currently adapted typed summaries and preserve the
fallback, not newly enabled typed-conflict adaptation.

Two author-discovery startup tests failed during an ordinary concurrent binary
run, then passed in the complete serial rerun. Parallel stability is not claimed.

## Initial-implementation integration and terminal evidence

The integration lane completed the following admitted serial checks using
`cargo +stable test --locked`:

- Six affected suites with the `help` filter: 21 passed.
- Full `init`: 52 passed; full `interactive_add`: 14 passed.
- Full `author_discovery_routes`: 20 passed.
- Full `usage_errors`: 15 passed; full `interactive_usage_errors`: 11 passed.
- `interactive_questions` with `frames`: 2 passed.
- Guided init retry/completion/cancellation comparison: 1 passed.
- Expanded shared help colour-gate test: 1 passed.

The test payloads were:

```sh
cargo +stable test --locked \
  --test init --test usage_errors --test interactive_usage_errors \
  --test interactive_init --test interactive_add --test author_discovery_routes \
  help -- --test-threads=1

cargo +stable test --locked \
  --test usage_errors --test interactive_usage_errors \
  --test author_discovery_routes --test init --test interactive_add \
  -- --test-threads=1

cargo +stable test --locked --test usage_errors \
  --test interactive_usage_errors -- --test-threads=1

cargo +stable test --locked --test interactive_questions frames \
  -- --test-threads=1

cargo +stable test --locked --test interactive_init \
  guided_rejection_retry_completion_and_cancellation_keep_their_interaction_at_review_widths \
  -- --test-threads=1

cargo +stable test --locked --test interactive_usage_errors \
  help_obeys_every_shared_colour_gate_and_force_precedence \
  -- --test-threads=1
```

Author-route checks set `RUSTUP_TOOLCHAIN=stable` so their existing instrumented
`rustc` child could run in this shell without a default toolchain.

Captured/PTY checks cover:

- Root/init/add `-h` and `--help`, with global `--non-interactive` before and after
  command names; successful help uses stdout/status 0, stderr is empty.
- Equivalent styled/plain output at 40/80/100 columns; detected 160-column output
  caps at 100. Redirected stdout uses the 100-column unknown-width fallback;
  redirected stdin/stderr with terminal stdout preserves its detected width.
- `NO_COLOR`, `CLICOLOR=0`, enabled CI, `TERM=dumb`, both force controls and their
  precedence, non-disabling values, and all seven nonempty redirection masks.
- Invalid/duplicate/occupied/dangling-symlink layer state without operational
  warnings, prompt sessions, source-process invocation or file changes.
- Shared status-2 stderr errors for removed help commands and rejected command
  tokens. Actual `notreal`/`render` names, escaping and suggestions are protected.
- Scoped option labels, required sources/contact dependencies, one exact final
  documentation footer, no footer in compact diagnostics/version, and unchanged
  shell arguments in displayed continued examples.

Source-process canaries establish no executable discovery, network or browser
invocation. They are not instrumentation of every file read or platform identity
API. Internal early-boundary unit tests supplement those observations.

Final integrated review found no runtime blocker and requested two test-helper
corrections, both now completed and approved in closing review:

- Preserve genuine empty shell arguments by removing only the final NUL
  delimiter. A regression proves an inserted `''` fails the actual example
  assertion rather than disappearing from comparison.
- Give the displayed-example shell parser a 10-second deadline, file-backed
  streams, kill-before-reap timeout handling and unwind cleanup. A regression
  verifies termination/reaping and preservation of both diagnostic streams.

Admitted post-hardening checks passed: 2 focused helper tests, all 13
`interactive_usage_errors` tests, and formatting. Cleanup guarantees apply to
the owned shell; current scripts and timeout fixtures use shell builtins without
descendants, not arbitrary process-tree supervision.

### Initial-implementation full regression run

Heavy-job ticket `4e4afdf0-32eb-468f-b658-e3473fdd4681` ran:

```sh
env RUSTUP_TOOLCHAIN=stable cargo +stable test --locked -- --test-threads=1
```

Result: **828 passed, 0 failed, 1 ignored**, across 33 successful test-result
groups including documentation tests. This full run included all runtime
changes and integration coverage before the final test-helper hardening. A
post-hardening final run used the same command under heavy-job ticket
`7f7cc967-1953-48e1-a368-dad7087f122f` and passed **830 tests, 0 failed,
1 ignored**, again across 33 successful result groups.

Final additional checks passed:

- `cargo +stable fmt --all -- --check`, under heavy-job ticket
  `4fa1ff94-ef61-47d7-8a16-65233d20c9e3`.
- `openspec validate improve-help-presentation --strict`.
- `openspec validate allow-unwrapped-single-layer-answers --strict` for the
  separate proposal-only follow-up.
- `git diff --check`.

No review blockers remain. All 26 help-change implementation/verification tasks
are complete. The change remains unarchived.

### Subsequent global presentation refinement

The user approved shared opening separation across all terminal outcomes and
shared usage syntax between help and parser errors. This deliberately replaces
the earlier guided-only gap and help-only syntax-style boundaries. Six new tasks
in section 5 track the refinement; all six are now complete.
The reviewed plan keeps explicit invocation-scoped delivery state, first actual
output channels and prefix-failure policies separate from colour eligibility.
Canonical clap usage/context evidence remains plain and unchanged; only trusted
displayed syntax is shared.

Implementation review passed with no source blockers. The reviewer confirmed
explicit shared state, claim-before-prefix failure handling, first actual
channels, once-only warning combinations, independent spacing eligibility,
canonical/displayed usage separation, native wrapping and safe opaque fallback.
The bounded documentation findings about version text and displayed-syntax
scope have been reconciled.

Focused admitted serial results: **454 passed, 0 failed, 1 existing ignored**:
325 binary tests, 14 interactive add, 72 interactive init, 2 interactive operation
diagnostic, 13 interactive question, 13 interactive usage and 15 captured usage
tests. The final redirected-help no-gap assertion was rerun and passed separately.
The full serial suite passed under ticket
`bf52a640-4d37-4de4-812b-50a04a4e6f8e` using:

```sh
env RUSTUP_TOOLCHAIN=stable cargo +stable test --locked -- --test-threads=1
```

Final result: **836 passed, 0 failed, 1 existing ignored**, across 33 successful
result groups. The ignored test remains the existing child-only controlled
terminal driver. This serial run verifies the new refinement and supersedes the
earlier initial-implementation totals as the current full-suite evidence.

Current-refinement evidence is under:

```text
/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-global-presentation-review
```

Reviewed split streams, ANSI/plain captures and guided frames at 40/80 columns
for `opening-root-help`, `opening-root-error`, `opening-compact-success` and
`opening-warning-{result,error,guided}` in styled and colour-disabled forms.
Help/version/success first output is on stdout with stderr empty. Root/parser and
operational errors start on stderr. A duplicate-layer warning starts on stderr;
a later stdout result has no added prefix. A warning followed by guided add has
no second opening gap. Root errors now display `[ARGS]` in both plain and styled
forms; at 40 columns, the usage wraps natively with two-space supporting indent.
Canonical clap usage/context evidence and command-specific source requirements
are independently protected by unit and captured tests.

Visual review used the actual captures and supplementary representative-palette
HTML replays, not physical terminal profiles. The neutral cyan Usage label,
bold command and dim placeholders match help and remain readable on representative
dark/light backgrounds; ordinary recovery remains normal and only the error
headline is red. One opening gap supplies consistent breathing room without
extra introductions, banners or repeated gaps. Existing warning prose and
recovery layout were not redesigned; native width-aware changes here concern
trusted usage syntax. This improves beauty and scanability, a calmer experience,
functional syntax accuracy and ease of moving between help and errors without
changing parser behaviour or automation output.

Formatting, explicit `cargo +stable build --locked` debug rebuild and final replay
generation passed under ticket `765912fb-4dae-4979-8c01-3813c728493d`. Final
images preserve the initial blank row (rather than HTML's default first-newline
suppression), and the root-error/success visual checks were repeated. Strict
validation of both changes and `git diff --check` passed.
No review blockers or verification steps remain. All 32 tasks are complete and
the local debug binary is rebuilt. Prior captures below describe the original
help implementation.

Subsequent punctuation refinement adds a full stop to the root introduction;
command summaries and option descriptions remain unchanged. The debug binary
was rebuilt and the focused binary/terminal help checks passed: 16 binary tests
and 6 terminal/helper tests, 22 total, under heavy-job ticket
`a727826c-160c-48db-bf86-50b045860a9a`. Strict OpenSpec validation and
`git diff --check` passed. The full-suite totals above precede this punctuation-only
refinement; a further full-suite run is not claimed.

The ignored test is `interaction::author_tests::terminal_driver`, an existing
child-only controlled author terminal driver, not a newly suppressed failure.
Serial success does not claim resolution of the earlier concurrent
author-discovery timing failures.

## Initial-implementation wording and experience review

### First-time-reader wording review

The review compares the command list with both command pages, not only string
assertions. Source and actual rendered-output reviews are complete.

- Root previously said `Build projects from shared layers`. The new
  `A development system for shared code, configuration and project files.`
  introduces the product without promising that the prototype already builds
  projects. The README link offers more context without replacing offline help.
- Init previously said `Initialise a layer in the current directory`. The new
  `Set up the current directory as a layer` identifies the directory itself as
  the object. Its supporting paragraph explains the layer manifest as the
  identifying file, the refusal to overwrite it, and that no separate project
  directory is created. A reader does not have to infer those distinctions from
  implementation details.
- Add previously said `Declare verified local layer dependencies without fetching
  or rendering`. The new `Add one or more layers to the current layer` makes the
  action and single-or-batch scope clear. Its opening paragraph explains the
  recorded dependency relationship, the nearest-layer-manifest destination, and
  local directory sources. The Behaviour section says explicitly that files
  are not copied, avoiding an overstatement of what “Add” currently does.
- `Never prompt, even in a terminal` becomes `Run without asking questions` for
  `--non-interactive`. Input guidance still explains interaction eligibility and
  that any init input flag selects the prompt-free route.
- `Optional name override` becomes `Set the layer name`, keeping the safe
  directory-name suggestion locally in the description. The Input section
  retains lowercase/scoped-name rules and explains the no-suggestion case,
  unchanged explicit validation, and directory examples.
- Author now leads with `Credit a person or organisation`, followed by the
  literal-name/shorthand input shape. Email and URL descriptions retain the
  `--author` dependency; the URL retains its scheme requirement. Author guidance
  still covers missing contacts, suggestion sources, offline behaviour,
  permission boundaries, and publication/privacy consequences.
- Description says `Describe what the layer provides or is used for`; format
  says `Choose the layer manifest format`, retaining the YAML default and actual
  filename. Generated choices and the Format section preserve the distinction
  between creation format and read-time priority.
- Add's source input says `Supply local layer directories`, with its path base
  alongside it. `--answers` says `Supply answers as a JSON object or from a file,
  without prompts`. The Answers section retains the grouped input shape,
  strict-JSON/file routing, distinct path base, completeness and validation
  policy, shell quoting, read-only files and no-secrets warning.
- Generic `Print help` becomes `Show general help` or
  `Show help for hydragen init` / `Show help for hydragen add`. The full path
  removes ambiguity about what the flag shows without suggesting another input.
  `Show version` retains the native version control. Only help flags are taught;
  the removed help command is not offered as an alternative.
- Application-owned parser summaries use `command`, matching `Commands:` in
  help. Internal clap types and opaque fallback details retain their own meaning;
  this is terminology consistency, not a change to invalid-input acceptance.

The detailed source/path/answer rules are still substantial, but remain grouped
under the sections where the developer needs them rather than overloaded into
command summaries. This change does not hide essential help in the long variant
or on the documentation website. No wording implies that init is repeatable in
an already-initialised directory or that add requires multiple sources.

### Terminal experience review

Reviewed actual PTY help transcripts at 40 and 80 columns, plus 100-column
coverage, alongside guided init/add required-input, rejection/retry, optional
skip, format selection, completion and cancellation captures. Colour-disabled
frames and help transcripts were read directly. The help review used:

```sh
hydragen --help
hydragen init --help
hydragen add --help
```

Both short and long variants and global-control placements are covered by the
tests above. Guided comparison commands were `hydragen init` and
`hydragen add ../rules` inside isolated fixture directories. Help remains on
stdout; prompts/completion remain on stderr with no duplicate stdout result.
Guided completion exits 0, deliberate cancellation exits nonzero without writes.

Evidence directory on this review machine:

```text
/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/hydragen-help-review
```

The harnesses export `HYDRAGEN_USAGE_EVIDENCE`, `HYDRAGEN_QUESTION_EVIDENCE`
and `HYDRAGEN_OPERATION_EVIDENCE` there. Useful capture families are:

- `help-{root,init,add}-{short,long}-native-{40,80,100}-{styled,plain}`:
  original ANSI bytes and equivalent plain text.
- `required-{styled,plain}-{40,80}-{0,13,14}`: guided add split streams and
  intermediate active/rejected/restored frames.
- `init-parity-{styled,plain}`: required Name, rejected uppercase input,
  author/contact choices, optional Description correction and format selection.
- `phase3-guided-retry-{completed,cancelled}-{styled,plain}-{40,80,100,120}`:
  guided init split streams and terminal screen snapshots.
- `usage-root-{notreal,render}` and `usage-removed-help*`: compact diagnostics.

For visual inspection, the actual ANSI captures were also replayed into offline
HTML and viewed as `*.review.png` images using headless Chrome. The replay and
capture scripts live only in the approved temporary directory, not in Hydragen.
They were run under heavy-job ticket `7339dd84-063b-40f8-9ebe-e2571e3261f8`.
These images use representative dark/light palettes and Menlo; they are not
screenshots of configured physical-terminal profiles. Transcript/frame
observations remain the source of truth for payloads, wrapping and interactions.

Explicit experience assessment:

- **Beauty:** Cyan section headings, bold runnable syntax and quieter
  placeholders establish a consistent hierarchy across generated and authored
  sections. The normal-foreground descriptions and privacy guidance remain
  prominent. Help uses the same restrained cyan/bold/dim language as prompts
  without borrowing their session frames or success/failure colours.
- **Enjoyment:** The overview is calm and scannable, with one documentation
  destination and one help convention. No logo, banner, spinner or repeated
  operational opening interrupts reading. Init/add detail is still substantial
  at 40 columns, but predictable section boundaries make it navigable rather
  than disguising length by hiding safety guidance.
- **Functionality:** Usage and prose wrap natively, source requirements remain
  visible, and continued examples retain complete arguments and quoting.
  The full documentation URL is intentionally emitted as one token; a terminal
  may visually autowrap it at 40 columns without a newline added to the payload.
  Unicode content is preserved. Help/plain/version/diagnostic boundaries remain
  distinct, and the command terminology matches the Commands heading.
- **Ease of use:** The command list lets a reader choose setup versus addition,
  says one or more layers rather than requiring a batch, and names the current
  directory/current layer accurately. Full-command-path help labels and the
  root hint make the next action clear. Both colour-disabled and styled output
  retain sufficient whitespace, next-line input descriptions and all local
  default/path/answer/privacy guidance.

Dim syntax remained legible in the representative dark/light renderings,
including the format-choice annotation; important prose was not dimmed.
Physical-terminal theme/contrast behaviour is still unverified. Prompt redraws
and narrow completion autowrap remain existing native behaviour; this work does
not claim a prompt redesign or a compact-help mode.

Foundations and glossary review is complete: the existing product values and
terms are sufficient; no new glossary term or palette rule in product values
is needed. Current/future help authoring guidance is in AGENTS.md.

## Verification limitations

- No Windows/Linux or MSRV execution claimed.
- Actual PTY transcripts, frames and representative-palette renderings were
  reviewed; no light/dark physical-terminal profile coverage is claimed.
- Serial test success does not establish that the previously observed
  concurrent author-discovery timing failures are resolved.
