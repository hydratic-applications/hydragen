# Verification

## Integration scope

The branch began at `9c327cc`. The first base, `c7c1599`, introduced required
layer compatibility, compact answer-only summaries and grammatical inline lists.
A local merge checkpoint, `b18f562`, reconciled those conflicts and explicitly
recorded runtime verification as pending. It was not pushed alone.

The fetched base then advanced to
`0e030262ea849dad1a18b18c26f199b37fa3d863`, adding local self-add and bounded
new-edge cycle checks. The final validation target is the combined tree after
that second merge, not the first checkpoint.

## Source review

Independent review approved the shared compatibility boundary, operation-specific
removal proof, typed compatibility diagnostics, retained-reference labels,
compact answer summaries and shared inline grammar.

The new-edge graph integration preserves incoming identity, budgets and failure
facts while retaining the branch's effective declaration/answer-key capture.
Removal does not acquire graph traversal. A graph-budget fixture now uses two
distinct stored spellings for one directory so it remains valid under strict
answer-key uniqueness; explicit duplicate-key rejection coverage remains.

The current development corpus's answer-persistence case supplies and expects
`./shared` rather than the former declared-name key `shared`. Policy review
approved exactly those two current-case changes under the 0.x policy. All other
case identity, support, payload and non-mutation assertions remain unchanged;
historical committed baseline evidence and evaluator logic are not rewritten.

## Execution status

All source and test lanes were frozen and independently reviewed before runtime
verification. Resource admission initially waited for macOS memory pressure; the
reported two-hour delay was queue time, not compiler or test execution.

The first compilation found a test-only type-inference error, corrected with an
explicit `Option<String>`. Subsequent compilation passed every target. Clippy
then exposed larger nested error payloads; localized boxes preserve concrete
source chains and state while reducing their storage. These corrections preceded
the fresh combined gate reported below. Intermediate lint or compilation results
were not counted as passing full test suites.

The fresh gate `merge-removal-gates-2r32z38e` passed:

- Stable compilation of every test target.
- All-target stable Clippy with warnings denied.
- Formatting.
- Stable: **1,230 passed, 0 failed, 1 existing ignored**, 48 targets.
- Rust 1.89.0: **1,230 passed, 0 failed, 1 existing ignored**, 48 targets.
- Pinned Python compatibility-helper safeguards: **39 passed**.

The PR-mode corpus check initially stopped on the current development
`add-local-incomplete-refusal` case: its required headline fragment ends with the
former period, while the reviewed logical action/cause headline uses a colon.
Explicit policy review approved replacing that period with the exact colon,
retaining every other field. This is the third specifically reviewed adjustment
to the current 0.x corpus, not an immutable historical-baseline correction.

After that data-only correction, `merge-removal-compat-gates-ciqh28_k` passed
all **39 helper safeguards** again and the **PR-mode candidate corpus and
assessment check**, using the same explicit immutable comparison base.
Evaluator/helper code, support ranges and historical expectations are unchanged.
Rust source did not change after the passing 1,230-test runs, so those results
remain the combined-source evidence rather than a claim of a new Rust execution.

Raw/plain terminal transcripts are retained under
`merge-removal-gates-2r32z38e/terminal/{stable,msrv}`. Review covered narrow cycle
output, incomplete nested-edge attribution and compact guided answer-only
completion. Logical headline wrapping, literal path overflow, neutral supporting
fields, graph arrow syntax, shared labels and natural conjunctions remain
distinct and readable.

## Delivery and limits

The combined verification gates pass. Commit and push after final evidence review,
preserving both histories without rebasing or force-pushing. Local CLI installation
and user fixture updates are outside this request.

Version remains `0.1.0`; no release-readiness claim is made by this development
merge. Execution was on Apple Silicon macOS, using serial tests, one Cargo build
job, stable Rust and Rust 1.89.0. Python 3.14 used an isolated environment with
`jsonschema==4.25.1`. Linux/Windows and default-parallel execution were not run.
The compatibility evaluator is a repository check, not a publishing gate.

## CI follow-up: portable diagnostic fixtures

The first GitHub run failed despite the macOS results above. Stable Linux,
minimum-Rust Linux, and coverage all stopped at the same duplicate-warning test:
it required `layer.yaml and layer.json.` on one physical line. The warning's
path length changes the wrapping point between hosts. A 20-column terminal
reproduced this locally. The corrected test uses the existing literal-preserving
prose comparison at 20, 40, and 80 columns, retaining warning count, ordering,
severity colours, and structured-style checks.

Windows exposed separate test portability problems: rooted POSIX fixture paths
were not absolute Windows identities, expected filesystem paths used POSIX
separators, filesystem fixtures contained characters Windows forbids, and the
source guard did not recognize a CRLF-delimited test-module boundary. Some child
fixtures also mixed the temporary directory's short alias with its canonical
spelling. The follow-up uses native absolute identity fixtures and native path
expectations, canonical fixture working directories, Windows-valid hostile
Unicode filenames, and newline normalization only in the source-inspection test.
Hostile supplied answer keys remain covered on all hosts; POSIX control-containing
filenames remain covered where they can actually be created.

Production code, runtime path interpretation, schemas, historical corpus,
evaluator expectations, and support policy are unchanged. No tests are removed.
Compatibility impact is **none**, recorded separately in
`changes/versioning/fix-wrapped-duplicate-warning-test.json` and
`changes/versioning/fix-windows-diagnostic-fixtures.json`.

Local follow-up results on macOS:

- The interactive-add target and presentation guard: **24 passed**.
- The wrapping regression on Rust 1.89.0: **1 passed**.
- The nine affected unit/integration targets after portability edits:
  **597 passed, 0 failed, 1 existing ignored**.
- Formatting and whitespace checks passed.

These targeted results are not a new full-suite execution or evidence of Windows
execution. GitHub must verify the Windows-specific fixture branches and the full
Linux and coverage jobs after publication.

The fresh coverage run at `b7d2082` passed all tests, then stopped while validating
the report: `src/removal_core_tests.rs` had no LLVM source record. That file is
entirely a `cfg(test)` unit-test module, not production source. Move it unchanged
apart from its introductory comment to `tests/support/removal_core_tests.rs`,
retaining its original module context through the test-only path attribute.
Do not exempt it in the coverage validator or change thresholds. All **37**
relocated tests passed on both stable Rust and Rust 1.89.0; formatting passed.
Runtime behaviour is unchanged, with impact **none** recorded in
`changes/versioning/relocate-removal-unit-tests.json`. CI report validation and
threshold results still need a fresh run after this relocation.

The Testing workflow's Python source-filter regression independently caught the
same misplaced test module; its expectation and the coverage validator remain
unchanged. Windows rerun results confirmed that the native identity, filename,
separator and CRLF fixture repairs passed, leaving four path-context integration
failures. Canonicalizing the test working directory alone was insufficient:
Windows still returns an ordinary disk prefix for the current directory while
layer discovery retains the canonical verbatim disk prefix.

The corrective production change is confined to diagnostic path comparison.
For ordinary ASCII disk paths, compare the verbatim and ordinary native prefix
forms without filesystem reads. Navigation, device/UNC paths, ambiguous trailing
dots/spaces, reserved names and non-ASCII components retain conservative fallback;
stored paths and filesystem operations never use the display projection. This
patch has its own assessment, `compare-windows-diagnostic-prefixes`, and Windows
tests for equal/nested roots, siblings, different volumes and unsafe fallbacks.

After the prefix correction, macOS targeted checks passed **485 tests** with one
existing ignored test, plus **4** path tests on Rust 1.89.0. All **3** Python
source-filter compatibility tests passed after the relocation. Windows-specific
execution and full report/threshold validation remain GitHub-runner work.

At `f9ce092`, GitHub passed stable Linux, minimum-Rust Linux, report generation,
total coverage and changed-line coverage. Windows passed the new prefix tests
and the earlier failing path-context targets, leaving two stale test expectations:
one still expected the redundant root note, and the shared add-diagnostic fixture
used POSIX spelling for resolved sibling paths. Align those assertions with the
reviewed display fix, remove the obsolete Windows-prefix fixture workaround, and
leave supplied/stored reference assertions unchanged. Local affected add targets
passed **44 tests**, the **3** add-diagnostic tests passed on minimum Rust, and
formatting passed after removing that obsolete workaround. Fresh CI remains
required for the final test-only increment.
