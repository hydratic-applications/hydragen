# Add completion verification

**Status:** Complete. All 13 implementation tasks are done. The initial full serial
Rust suite passed 998 tests across 35 targets; after the “to” wording follow-up,
all 444 affected binary/add/question-terminal tests passed again. Neither run had
failures; each had one existing ignored child-only driver.

## Environment and scope

- Date: 2026-12-29; Apple Silicon macOS.
- Installed stable Rust: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`.
- This shell has no default Rust toolchain; all Cargo commands explicitly select
  `+stable`. No global toolchain setting was changed.
- Builds and test suites use OpenChamber workload admission and a foreground claim
  for the command's entire lifetime.
- Only production completion rendering changed, in `src/presentation.rs`.
  `src/main.rs`, answer validation/storage, canonical serialization, maintained
  schemas, source verification, and replacement code are unchanged.

## Automated checks

The focused admitted command was:

```sh
HYDRAGEN_QUESTION_EVIDENCE=/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/add-completion-evidence \
  cargo +stable test --locked --bin hydragen --test add --test interactive_questions -- --test-threads=1
```

Results: **444 passed, 0 failed, 1 existing ignored child-only driver**:

- Binary unit tests: 394 passed, 1 ignored.
- Captured add integration tests: 36 passed.
- Actual-terminal question integration tests: 14 passed.

The tests independently check saved values and reference order, source files,
permissions and absence of staging leftovers; output assertions alone do not
establish persistence. Existing tests cover canonical no-op inode/mtime retention,
formatting-only writes, optional omission, cancellation, and truthful returned
completion write/flush failures after combined and answer-only writes.

The full serial Rust regression command is:

```sh
cargo +stable test --locked --all-targets -- --test-threads=1
```

Result: **998 passed, 0 failed, 1 existing ignored child-only driver**, across
35 targets. This includes the unchanged init, dependency/answer persistence,
schema, diagnostics, and terminal suites as well as the modified completion tests.

`cargo +stable fmt --all -- --check`, `git diff --check`, and
`OPENSPEC_TELEMETRY=0 openspec validate simplify-add-answer-summary --strict`
passed.

## Terminal presentation review

`guided_add_and_answer_only_completions_end_at_one_concise_outro` exercises twelve
native split-stream terminal sessions: added, single answer-only and batch
answer-only outcomes at 40/80 columns, with styling and `NO_COLOR`.
The test retains the existing bounded waits, terminal-state checks and child
cleanup. It also proves stdout is empty and persisted configuration matches the
answers accepted by the controls.

Reviewed the resulting ANSI transcripts and plain text, including:

- `concise-added-80-styled.stderr.plain.txt`
- `concise-added-40-plain.stderr.plain.txt`
- `concise-answer-only-40-styled.stderr.ansi.txt`
- `concise-batch-answer-only-40-plain.stderr.plain.txt`
- `concise-batch-answer-only-80-styled.stderr.ansi.txt`

These files are under the evidence directory named in the focused command; they
are local review evidence, not maintained implementation assets or test inputs.

The single-add transcript ends with:

```text
◇  Which button variant?
│  layer-a · button_variant
│  primary
│
└  ✓ Added layer-a to layer-b.
```

The accepted answer remains beside its question; no separate answer inventory
appears below the outro. Green status text and bold layer names retain the
existing hierarchy without added decoration. `NO_COLOR` keeps the same meaning
without colour or a decorative status check. Answer-only results name only
receiving layers and fit one sentence; narrow terminals can naturally wrap longer
sentences rather than truncate names. No custom wrapping or terminal control was
introduced.

Design judgement: this is visually quieter, easier to scan, and more pleasant
because the session ends with one clear result instead of an unexplained
one-item inventory. Functionally, answer-only writes remain explicit successes;
usability does not depend on remembering what the old count represented.

This review uses actual PTY output and captured native frames, not a screenshot
or a physical-terminal/font review. Windows/Linux behaviour, other terminal
emulators and the minimum supported Rust toolchain were not revalidated here.

## Compatibility assessment

Added `changes/versioning/simplify-add-answer-summary.json`, classified
`development` for package `0.1.0`. Exact old output changes intentionally; input,
persisted data, streams, exit status and filesystem guarantees do not.

Prepared a private temporary Python virtual environment with the project's pinned
`jsonschema==4.25.1` requirement, then called the maintained
`check_compatibility.records` with `compatibility_support.Schemas`. All six current
assessment records passed maintained-schema and filename/ID validation, including
the new record.

The maintained candidate semantic corpus also passed all **six cases**, running
the built `target/debug/hydragen` through `compatibility_corpus.run_cases` after
loading `tests/compatibility/corpus.json` and selecting cases for package `0.1.0`
through the maintained schema/version helpers. This was a separately admitted
offline check with no comparison commit or historical code execution.

Before the PR handoff, queried GitHub's `repos/hydratic-applications/hydragen/branches/main`
API and explicitly selected its immutable SHA
`d307d7e5b4af4a5cda5ae93aa46f8b8e47ccfba7` as the manual comparison context.
It matched the branch's starting commit. The admitted PR-mode check passed:

```sh
python scripts/check_compatibility.py --mode pr --candidate-root . \
  --binary target/debug/hydragen \
  --comparison-base d307d7e5b4af4a5cda5ae93aa46f8b8e47ccfba7
```

Here `python` was the temporary virtual environment's interpreter described above.
The evaluator reported that candidate corpus and assessment checks passed under
development policy. No historical stable baseline was fabricated or required for
`0.1.0`. This is a manual PR-mode check, not release readiness or a publishing
barrier; CI supplies its own event-specific comparison context.

## Documentation and scope review

Updated the existing completion guidance in `AGENTS.md` and the relevant
design-question decision. The foundations' quiet-interaction/DX value already
covers this refinement, and no term gained a new meaning; neither
`FOUNDATIONS.md` nor `GLOSSARY.md` needed changes. No README output tutorial,
new CLI flag, schema, dependency, or support-policy change was introduced.

The revised guidance explains when each result applies, which layer names appear,
and why answer-only saves must not be classified as no-ops. It does not require
the reader to know the earlier discussion or the removed block's purpose.

## PR wording follow-up

The user approved replacing “in” with “to” before the destination layer name.
The only production change in this increment is that literal separator;
all layer names retain the existing bold green emphasis in styled output.
Current design/specification examples, test expectations, and agent guidance
now use `Saved answers for tooling, rules to app.`

Reran the focused command above with evidence output directed to
`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/add-completion-to-evidence`:
**444 passed, 0 failed, 1 existing ignored**. Reviewed the new styled
80-column batch and plain 40-column single-answer outro transcripts; “to” appears
before the destination, with names still bold in styled output and no answer recap.
The initial 998-test full-suite result predates this wording-only refinement;
the full suite was not rerun locally for this one-literal change.

Added `changes/versioning/clarify-answer-save-destination.json`; all seven current
assessment records passed schema/filename checks. The admitted full PR-mode
evaluator also passed again against the same immutable comparison SHA, now
confirmed by PR #30's `baseRefOid`. Formatting, whitespace and strict OpenSpec
validation passed. No foundations or glossary revision was needed.
