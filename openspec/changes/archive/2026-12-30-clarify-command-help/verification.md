# Command-help and CLI wording verification

## Scope and baseline

This increment changes human-facing copy and help grouping, not command
behaviour. The root overview is the unchanged comparison baseline.

Baseline observations on Apple Silicon macOS, 30 December 2026:

- Built with `cargo +stable build --locked`, using Cargo 1.99.1. The first
  unqualified Cargo invocation failed because rustup has no default toolchain;
  using the installed stable toolchain required no global configuration change.
- Captured 48 bounded actual-terminal help outputs: root, init, add, and remove,
  each with `-h` and `--help`, at 40, 80, and 100 columns, both styled and
  `NO_COLOR=1`. All exited zero; styled output contained SGR controls and
  colour-disabled output did not.
- At 80 columns, baseline long plain help contained 19 lines for root, 90 for
  init, 81 for add, and 55 for remove. Line count is context, not an acceptance
  criterion.
- Read each command's 80-column page. Init's Author section mixes shorthand,
  contact mechanics, discovery permissions, representation history, and a generic
  publication caveat. Add mixes invocation rules with answer migration and
  implementation detail. Remove explains ownership proofs instead of their
  practical effect. Adjacent prose blocks have no blank-line separation.

Local raw captures live in the ignored `.slim/deepwork/help-before/` directory;
they are review aids, not runtime or test assets.

## Retained-reference review

The README already covers init suggestions, author discovery and contacts,
shorthand, input routes, format, and generated compatibility. The glossary
defines name syntax and author representation. `docs/layer-questions.md` covers
schema rules, exact answer keys, aliases, migration, name lookup, and conservative
removal cleanup. `docs/layer-compatibility.md` covers support maintenance.
Removing those details from help does not require copying the old paragraphs
into another document. Essential invocation rules remain in help.

## Implementation evidence

- Added typed bullet lists and shared paragraph/example spacing in `src/help.rs`.
  Each bullet is wrapped by clap at the same width with a four-space indent;
  replacing only its first indent with the equal-width `  - ` prefix retains
  native wrapping and hanging alignment without a second wrapping engine.
  Trusted complete-document help recovery and diagnostic usage are unchanged.
- The actually wrapping bullet proof covers 40/80/100 columns, both native help
  variants, and plain/styled composition. It checks continuation columns,
  paragraph/example breaks, unchanged item text, and width/style equivalence.
- Replaced superseded help-only prose assertions with essential-fact and structure
  checks. Existing operational/safety assertions remain.
- Scoped help checks passed: `cargo +stable test --bin hydragen --test
  interactive_usage_errors --test interactive_init help -- --test-threads=1`
  ran 34 tests successfully (27 binary, 1 init PTY, 6 integration/support).
- The first full stable run reached `tests/init.rs` and found two more retired
  help expectations: old discovery copy and an example runner treating new blank
  separators as empty commands. Updated only those help tests: skip empty
  separators, check the three actual examples, and retain successful execution,
  exact persisted-value checks, stderr/status checks, and one-file-only assertions.
  Existing author/contact and metadata execution tests still protect their
  behaviour independently of which examples are shown in help.
- The next run passed those 52 init tests and reached a third stale help-only
  assertion in `tests/interactive_remove.rs`: “no source access” was replaced by
  the equivalent user instruction about exact entries when sources are
  unavailable or names are ambiguous. Its result/error checks, native controls,
  style/width gates, no-session checks, and successful-help checks remain intact.
  The final full rerun uses `--no-fail-fast` to exercise all binaries even if a
  later test fails.
- Refreshed all 48 actual-terminal captures after final copy corrections in
  `.slim/deepwork/help-final/`. All 12 root outputs are byte-identical to baseline.
  All 24 styled/plain pairs have identical layout after stripping SGR and PTY
  carriage returns. Raw bytes are decoded before removing carriage returns to
  avoid universal-newline conversion inventing blank lines from doubled CRs.
- At 80 columns, final long plain pages are root 19 lines/68 words (unchanged),
  init 57/258 (from 90/543), add 77/385 (from 81/471), and remove 45/172 (from
  55/284). These counts describe the edit; they are not a writing quota.
- Formatting, whitespace checks, strict OpenSpec validation, and validation of the
  new assessment against `schemas/versioning-assessment.schema.json` passed.
  All assessment evidence file references resolve.

Final stable run passed:

```sh
cargo +stable test --locked --no-fail-fast -- --test-threads=1
```

It ran 48 targets: **1,232 passed, 0 failed, 1 ignored**. The ignored case is the
existing child-only `interaction::author_tests::terminal_driver`, not a skipped
regression. This includes all current help/style/width/gate tests, syntax-first
and hostile-layer-state checks, example execution, diagnostic families,
completion/write failures, and init/add/remove operational regressions.
Question PTY evidence was also retained through `HYDRAGEN_QUESTION_EVIDENCE`.

The same full serial suite passed on the minimum supported Rust version:

```sh
cargo +1.89.0 test --locked --no-fail-fast -- --test-threads=1
```

Rust 1.89.0 also ran 48 targets with **1,232 passed, 0 failed, 1 ignored**, the
same existing child-only terminal driver. Each build/test suite and the final
terminal-capture matrix used the OpenChamber heavy-job wait/claim admission.
No version, input grammar, or global toolchain setting was changed.

The assessment was schema-validated with the repository-pinned Python
`jsonschema==4.25.1` in an isolated ignored environment. This is not a claim that
the separate PR/release evaluator or protected publishing workflow ran; no
independently supplied comparison SHA was provided for that evaluator.

## CLI-wide editorial review

Reviewed all current application-authored output families, including producers
in `src/main.rs` (which delegates non-help copy to the shared adapters):

- Parsing and help recovery: `src/usage_errors.rs` and its facts/catalog modules.
- Init prompts, field correction, omission, cancellation, and completion:
  `src/interaction.rs`; author lookup progress in `src/interaction/author_wait.rs`.
- Dynamic add question/context headers, numeric/JSON entry feedback, optional
  omission and rejection: `src/question_prompts.rs`.
- Init/add/remove results, no-ops, mixed/count groups, formatting and answer-only
  updates: `src/presentation.rs`.
- Operational, content, compatibility, add-verification, question, and removal
  diagnostics: `src/diagnostics/` and shared delivery/path/body modules.
- Backend library error boundaries for decoding, schema checks, compatibility,
  question compilation, dependency planning, editing, and replacement.

Most existing non-help wording is already direct and useful. Kept native labels,
`Finding author suggestions…`, exact result templates, source-grouped errors,
relevant recovery, and truthful no-change/already-written state. Source-authored
question text, parser/schema details, external causes, command syntax, paths and
values were not subjected to editorial rewriting.

Three targeted changes:

1. Current-directory recovery now offers alternatives (“…or run the command from
   another accessible directory”) instead of repeating an accessibility check as
   a sequential instruction.
2. Failed guided init completion says “Could not show the initialisation result
   in the terminal” rather than “deliver initialisation terminal feedback”.
   Cause, recovery, and the already-created layer manifest statement remain.
3. An unanswerable question says “No valid answer” rather than “No admissible
   answer”. The dependency/question identity, schema-established reason,
   correction, and no-change state remain.

Scoped checks passed under heavy-job admission with `cargo +stable`:

- `test --bin hydragen diagnostics:: -- --test-threads=1`: 117 passed.
- `test --bin hydragen completion -- --test-threads=1`: 21 passed.
- `test --test interactive_questions missing_answer_gates_and_unanswerable_enum_remain_compact_in_real_terminals -- --exact --test-threads=1 --nocapture`:
  1 passed, exercising actual-terminal missing-answer and unanswerable-enum output.

Also captured the complete current-directory failure by deleting only an owned
disposable child's working directory before exec. It exited 1 on stderr with
empty stdout, retained the OS cause, offered the two recovery alternatives, and
said once that no files changed. Wrapped Tip indentation stayed intact.

The guided-completion failure is exercised through deterministic delivery-failure
seams, not an end-to-end broken-terminal process. Its complete diagnostic
composition was reviewed in context with cause, correction, and already-created
state; no delivery retry or cancellation claim was introduced.

Read the actual-terminal unanswerable-enum capture as a whole: it identifies
`../rules (rules)` and question `q`, retains the answer key and source layer
manifest, explains that no enum member satisfies the schema, tells the source
author to correct it, and reports no files changed. The shorter headline fits
the same factual diagnostic rather than removing its technical explanation.

## Experience review and limits

Reviewed revised whole pages alongside root help, at 40/80/100 columns, with both
help flags and styled/NO_COLOR output. Reviewed source facts alongside rendered
prose rather than using passing copy assertions as a readability verdict.

- **Beauty:** Consistent two-space sections, separated paragraphs/examples and
  four-space bullet continuations give the page a deliberate rhythm. Existing
  cyan headings and bold syntax remain restrained; no new decoration was added.
- **Enjoyment:** Init no longer requires reading discovery mechanics and a generic
  caveat to find basic input choices. Remove explains what to select and what
  changes without an ownership-proof tutorial. This reduces reading friction.
- **Functionality:** Short and long help retain the input/default/path/answer/
  removal/write-effect inventory. Examples preserve valid shell arguments,
  quoting and continuations. Root remains unchanged.
- **Ease of use:** Input routes and removal choices are easy to compare in short
  lists. Related sentences remain paragraphs instead of becoming a bullet per
  sentence. Source and answer-file path bases are stated separately. Add remains
  the longest page: retaining both bases and prompt-free answer rules is useful
  local guidance, not a reason to move essential instructions online.

Independent plan, documentation, non-help and core-help phase reviews completed.
Core review requested layer-versus-file and active-voice corrections; both were
applied before final captures. Final code/docs/assessment review found no blocking
defects and confirmed the capture comparisons independently, conditional on final
suite outcomes and completion-record updates. Both required full suites have now
passed and the design-question, task, and compatibility evidence records have
been reconciled. Final independent evidence signoff approved those outcomes and
records, with no remaining findings. This is not release or publishing approval.

The PTY captures prove actual terminal delivery and permit layout and ANSI
inspection; they do not establish visual contrast on every terminal background.
Windows, Linux, and light/dark terminal-background contrast remain unverified.
Widths below 40 columns are outside this review matrix; intact long-token
overflow remains intentional, including the documentation URL.
