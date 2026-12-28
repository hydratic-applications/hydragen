# Final coverage residual inventory

## What this record establishes

The final local Linux report measures **22,760 / 23,055 lines (98.72%)**, leaving
**295 missed lines**. There are **38 measured files**, of which **27 contain
missed lines**. The ledger below partitions those 295 lines without changing the
measurement scope or claiming 100% coverage.

- Measured head: `a07e6bd0bf0294a13f9cd656a331114348b9b658`.
- Inventory: `target/coverage-final/evidence/summary.json`.
- Exact source snapshot: `target/coverage-final/source/`.
- Scope: **Linux arm64, stable workspace/all-targets, distinct canonical lines**.
  This includes measured inline unit tests, test helpers and controlled-terminal
  fixtures in the tracked Rust sources; it is not a production-only denominator.
- All file paths and line numbers in the ledger are relative to that **source
  snapshot**, not to subsequent checkout or documentation changes.
- The evidence describes a local workflow simulation. Run ID/attempt `1/1` are
  local metadata, not hosted GitHub run identifiers. The documentation containing
  this ledger is necessarily later than its measured source snapshot.

The retained `evidence/gate-results.json` records the local total gate passing at
the ongoing 90% threshold. Its separate simulated pull-request check reports
3,039 / 3,114 changed lines (97.59%) against
`90cdc7aeda31aa68035ac7bb2eb683d8f8fcdae5`. Those are local results, not evidence
that a hosted PR, workflow, main-branch badge or release has run.

Final stable/MSRV suites, Windows cross-checks and the Linux coverage run were
reported passing during closeout. **Native Windows execution and real-console
restoration remain unverified**: cross-compilation/checking does not execute the
Windows-only path or process behavior.

This is the closeout inventory for PR handoff, not an instruction to implement
more tests, alter guards or close the limitations below. No source edits, new
seams, exclusions, fabricated hits, deliberately failed assertions or denominator
changes were made for this record. No builds or tests were run during this
documentation-only review. Parent and independent closeout review subsequently
validated both the exact partition and the stated classification boundaries.

## How to read the classifications

- **I — demonstrated invariant:** the stated current control flow, producer or
  immutable representation prevents this branch. The claim is limited to that
  boundary, not to all future schemas or library versions.
- **P — platform/privilege-specific:** the measured environment does not exercise
  the required native-platform or effective-permission condition.
- **T — test-failure or intentionally uncalled:** an assertion/error-return edge,
  forbidden callback, emergency test cleanup or unused trait implementation.
  Executing it merely for coverage would not demonstrate missing product behavior.
- **M — mapping/observation uncertainty:** the reported source location is a
  macro/closing-brace attribution or a timing-dependent test-harness tail. The
  line summary does not establish a missing behavioral contract or an invariant.
- **R — reachable-failure testing limitation:** a legitimate failure/closure
  boundary remains unexercised, or its reachability has not been resolved.
  Difficulty finding a witness is **not** proof that it is unreachable. The
  explanation distinguishes known reachable races from unresolved library behavior.

Each ledger bullet names only missed lines. Lists and inclusive ranges partition
the corresponding file's inventory exactly once. Counts are observations, not
reasons to remove checks.

A read-only comparison of this ledger with the retained summary verified all
**295** missed lines across **27** files exactly once, with no extra lines or
duplicates. Classification totals are **39 I**, **4 P**, **190 T**, **24 M** and
**38 R**. This mechanical partition check is not independent validation of each
classification's reasoning.

Historical gap-pass-1 discovery and validation/CLI notes informed the review, but
their old line numbers and pending test statuses are not used as final evidence.
The final split GitHub fixture and interaction helpers were read in the final
source snapshot. Previously targeted formatter/conversion lines that are now
covered do not appear in this ledger.

## Discovery and process preparation

### `src/author_discovery/github.rs` — 13 missed lines

- Lines 282, 357 — **R**. These are the REST-profile and organisation contact
  extraction error-return sites. Invalid contact content is normally omitted;
  these propagate validation-infrastructure failure rather than ordinary bad
  email/URL data. Shared schema handling does not demonstrate execution of these
  collector callsites. No real source-response witness was established for them;
  they remain explicit testing limitations, not inferred invariants.
- Lines 291, 293, 331, 366, 368 — **R**. Profile/organisation publication and
  viewer enrichment can encounter fatal validation or closure between request,
  normalization and publication. A concurrent close can legitimately return
  false and stop collection. Shared context race tests establish atomicity at
  the context boundary, not coverage of every collector exit.
- Lines 487, 489 — **T**. The final in-process response fixture panics and renders
  request arguments only if its fixed response queue is exhausted unexpectedly.
  These are not the old shell-fixture request-log paths.
- Lines 742, 743 — **T**. Closed-request callbacks must configure neither a helper
  nor a runner. Their panic bodies intentionally remain uncalled.
- Lines 1476, 1477 — **M**. A worker can be finished before the final yield loop.
  The test still joins it and checks completion timing. The missed body/brace
  depends on scheduling, not an identified absent product contract.

### `src/author_discovery/identity.rs` — 22 missed lines

- Line 50 — **R**. Environment-name publication can lose a race with context
  closure after the initial active check. Returning before Git/account work is
  a real exit; the final report does not exercise this particular caller boundary.
- Lines 200, 201 — **R**. A parsed Git record may encounter publication failure
  or a closing context before it is stored. The loop must propagate failure or
  stop. Existing context-level publication tests do not close this caller gap.
- Lines 368-371, 377-379, 394, 395, 435, 517, 742, 999, 1080, 1081, 1083, 1088 —
  **T**. Forbidden Git/account/environment callbacks, unexpected fixture-variable
  arms, and the fixed deadline fixture's error-return edge. They protect closed
  contexts, abandonment, the shared Git budget and usable-login fallback. Their
  execution would contradict the surrounding test's expected result.
- Lines 1114, 1115 — **M**. The final worker yield-loop body and brace can be
  bypassed when completion has already arrived; joining and result assertions
  remain the meaningful checks.

### `src/author_discovery/mod.rs` — 1 missed line

- Line 332 — **I**. The enclosing contact-hint pattern admits Email, Website or
  ProfileUrl. It excludes Url, so the nested Url arm cannot be selected through
  this branch.

### `src/author_discovery/preparation.rs` — 25 missed lines

- Line 301 — **M**. Closing-brace attribution after local identity collection;
  there is no independent operation or failure contract at this location.
- Lines 812, 822, 1064, 1222 — **T**. Test-lane publication error-return sites for
  fixed valid fixture records. They preserve unexpected setup failures rather
  than representing an untested ordinary publication value.
- Lines 886, 887 — **M**. Scheduler-dependent tail of a completed worker wait.
  Completion acknowledgement and joined result are checked without requiring a
  yield iteration.
- Lines 993, 1094-1100, 1106-1114, 1116 — **T**. Failure-only timeout diagnostics:
  requests, trace events, deadlines, context state, reservations, fatal state and
  completion-channel state are rendered only when expected fixture progress fails.
  They are retained diagnostics, not normal-success paths to force into execution.

### `src/author_discovery/process.rs` — 11 missed lines

- Lines 614-616, 622-624 — **T**. Uncalled `inner`/`into_inner` forwarding methods
  on a test child wrapper. The exercised runner uses its other methods while
  retaining real child ownership and native cleanup.
- Lines 781, 789, 798 — **T**. Spawn callbacks forbidden after source expiry,
  reservation exhaustion or context closure. Running the panics would violate
  the no-spawn/no-slot-leak contracts.
- Lines 950, 951 — **M**. A completed worker may require no final yield iteration;
  result and cleanup assertions still run.

### `src/author_discovery/project.rs` — 8 missed lines

- Line 304 — **T**. A closed collector must not call the project-file reader.
- Line 736 — **P**. This assertion runs only when the test process actually
  cannot open its mode-000 fixture. The measured runner can read it, as privileged
  runners may. Other-source retention and unchanged permission bits are still
  asserted; permission denial must not be claimed from mode bits alone.
- Lines 795-798, 801, 802 — **T**. Emergency nonblocking FIFO-writer cleanup
  unblocks a worker only if a regression makes the reader stall. It precedes the
  failing test report and is not needed in normal nonblocking execution.

### `src/author_discovery/repository.rs` — 5 missed lines

- Lines 642, 643, 653, 654 — **T**. Helper-configuration callbacks must remain
  uncalled when the required local repository marker/root evidence is absent,
  even with foreign routing variables or global work-tree configuration.
- Line 823 — **T**. Unexpected argv panic in the fixed read-only command fixture.

## Shared validation, canonical data and atomic replacement

### `src/author.rs` — 8 missed lines

- Lines 279, 284, 296, 318, 337, 342, 429, 470 — **T**. Unexpected recognition or
  component-error variants in shorthand/author tests. Passing tests assert the
  expected parts, field paths and schema failures instead of entering these panics.

### `src/dependencies.rs` — 10 missed lines

- Lines 339, 340, 342 — **P**. Windows-only refusal of root-relative paths that
  lack a drive. The new Windows-gated test contrasts those references with
  drive-absolute and ordinary relative paths. The Linux report cannot execute
  this predicate; cross-check success is not a native Windows runtime result.
- Line 536 — **I**. Existing dependency strings have already passed the complete
  maintained layer manifest schema. The same immutable reference definitions
  govern subsequent classification. An invalid declaration fails before this
  loop unless that schema/classifier agreement changes.
- Line 583 — **I**. Published arguments become errors and continue before a
  successful requested source is recorded. Only local sources reach this guard.
- Line 604 — **I**. The preceding condition has matched the same immutable origin
  as Existing; it cannot change variant before destructuring.
- Lines 703, 757, 792, 934 — **T**. Unexpected variants in formatter-preservation,
  disappearing-directory, disappearing-selected-file and cached-error tests.
  The corresponding real failure and retention assertions are on the passing path.

### `src/layer_manifest.rs` — 7 missed lines

- Lines 171-173 — **I**. Extraction receives the same immutable document after
  complete schema validation and question compilation. Current valid metadata
  shapes fit the typed representation. Direct extractor mismatch tests cannot
  make that unvalidated input pass the loader's earlier check. This remains a
  useful fallback against future schema/type drift.
- Lines 442-444 — **I**. `serde_json::to_value` serializes concrete derived
  Metadata containing strings, optional string/object authors and JSON-valued
  extras with string keys. It has neither a fallible user serializer nor
  unsupported JSON key/number types. This is not an I/O sink. Keep the error
  translation for future representation changes.
- Line 520 — **T**. Unexpected error variant in the direct extractor mismatch test.

### `src/layer_manifest/decode.rs` — 1 missed line

- Line 250 — **T**. Unexpected successful decoding in the serde byte-array
  rejection test; entering it contradicts the JSON-compatible-data contract.

### `src/layer_manifest/edit.rs` — 7 missed lines

- Lines 110-112, 117 — **I**. The same accepted additions are revalidated against
  frozen validators. Additions' entries are private and exposed only as a shared
  slice; planning already validated those unchanged values, presence rules and
  resources. There is no source reload here. Public destination-data mutation
  cannot mutate these entries. Retain this defense without manufacturing an
  invalid-plan constructor.
- Lines 182-184 — **R**. Exact TOML answer roundtrip mismatch is a real
  loss-prevention refusal, but no successfully serialized and decoded unequal
  answer was demonstrated. Null and oversized integers fail earlier; many tested
  scalar/container boundaries do roundtrip. Those examples are not an exhaustive
  impossibility proof. The native serializer/decoder limitation remains open,
  without substituting fake decoded data.

### `src/layer_manifest/encode.rs` — 3 missed lines

- Lines 56-58 — **R**. Whole-document decoded-value mismatch is the corresponding
  loss-prevention guard. No concrete valid document reaching successful encoding
  and decoding with unequal data was identified. Existing canonical tests are
  not proof for every possible value or future library behavior. The check stays
  necessary; the absence of a witness does not close this limitation.

### `src/layer_manifest/schema.rs` — 7 missed lines

- Lines 532, 599, 660, 727, 961, 992, 1512 — **T**. Unexpected setup/content/
  reference variants, the fixed test field-list wildcard, and the invalid-schema
  detail test's negative arm. These include a new negative arm in the actual
  failing-formatter test; they are not the formerly uncovered production formatter
  return path.

### `src/lib.rs` — 8 missed lines

- Lines 472, 489, 515, 516, 529, 542, 543, 622 — **T**. Forbidden observation
  after failed write; unexpected write-error shape; observation/write before
  validation; write after collision; observation/write after failed open; and
  the test's fixed metadata-field wildcard. The callbacks enforce ordering,
  no-extra-I/O and truthful partial-write state.

### `src/name_suggestion.rs` — 3 missed lines

- Lines 228, 241, 250 — **M**. These locations are inside passing
  `assert!(matches!(...))` tests for unsupported characters, useless suggestions
  and schema-invalid candidates, not in the production transformation. The
  line-only summary does not resolve macro/negative-arm region attribution.
  No assertion was deliberately failed to manufacture coverage.

### `src/questions/schema.rs` — 46 missed lines

- Lines 270-272, 383-385 — **T**. No-op `Write::flush` implementations on local
  byte-counting writers. The serializer writes without flushing its caller-owned
  writer. These satisfy the trait, not a missed filesystem durability operation.
- Lines 537, 538 — **I**. Fixed bundled question-definition validators use known
  selectors and cannot be corrupted by an authored question. Source-authored
  invalid schemas take the Content arm. This defensive Setup translation stays
  distinct from an input failure.
- Lines 597-602, 604, 605 — **I**. The bounded canonical copier has already
  accounted for retained keys, exact encoded bytes, delimiters, depth and all
  nodes using the same limits. Duplicate aliases are omitted before copying;
  subsequent inspection does not grow the tree. A second over-limit result
  requires a defect in that accounting. Keep this independent consistency check.
- Lines 629-633, 635 — **R**. Registry add/prepare failure translation remains
  an unresolved library-boundary limitation under **jsonschema/referencing 0.68.0**.
  The final code still bounds the schema, checks Draft 2020-12, rejects nested
  resource IDs and non-fragment references, validates the meta-schema, then
  registers the canonical resource with deny-retrieval. This eliminates many bad
  inputs, not every possible root-identity/URI/resource-indexing failure. No real
  failure witness or exhaustive registry invariant was established at closeout.
- Lines 644-648, 650 — **R**. Declared-root `$id` lookup failure remains unresolved
  for the final 0.68.0 registry. Registration usually makes the lookup succeed,
  but the final source review does not prove that for every allowed relative or
  opaque identity. Preserve `/$id` attribution; do not substitute a fake resolver
  failure and call it demonstrated input reachability.
- Lines 655-660 — **R**. Resolution to a different resource's contents remains
  an open isolation-safety boundary for 0.68.0. Nested-resource/anchor restrictions
  constrain collisions, but do not themselves prove every root-URI aliasing
  behavior of the library. No cross-resource witness was established. The earlier
  0.67.0 uncertainty has **not** been promoted to an invariant after the upgrade.
- Lines 755-759, 761 — **I**. Preparing the known retained required-answer
  definition uses the same fixed validator set already initialized by the earlier
  definition check. Authored source data cannot remove or corrupt that definition.
  This guard prevents genuine future bundled-setup failures becoming input retries.
- Lines 809-812 — **I**. `compile_map` preserves Setup classification if question
  compilation reports bundled machinery failure. With the fixed ready validators
  above, authored input reaches content/profile/resource failures instead. Keep
  this propagation rather than misattribute an internal failure to a layer author.
- Lines 984, 989 — **T**. Unexpected error/provenance variants in the alias-conflict
  attribution test.

**0.68 reassessment boundary:** the final lockfile resolves both jsonschema and
referencing to 0.68.0, and the profile/registration/lookup sequence above was
rechecked against the final source. Passing upgraded tests establish the exercised
examples, not a proof of registry exhaustiveness. All three registry groups remain
R. This ledger does not claim a new upstream implementation proof or authorize
additional research/implementation.

### `src/replacement.rs` — 2 missed lines

- Lines 425, 611 — **T**. Cleanup callbacks must not execute after successful
  rename. They protect the commit boundary: staging ownership is disarmed without
  another fallible operation that could misreport completed replacement.

## CLI diagnostics and guided interaction

### `src/diagnostics/add_verification.rs` — 9 missed lines

- Line 155 — **I**. The ambiguity-set producer explicitly skips Current origins,
  so the Current label cannot enter that set through the normal diagnostic flow.
- Line 210 — **I**. Current origins return earlier, and the preceding guarded
  match handles every non-Current Missing layer manifest. The later inner Missing
  arm cannot be reached for the same immutable error.
- Line 435 — **I**. Current prerequisite failures return before name claims are
  built. Actual name conflicts are attributed to Existing declarations or
  Arguments, with Current only a previous reserved claim. This fallback remains
  for future producers, not a current verifier scenario.
- Lines 1130, 1468, 1474, 1907, 1969, 2054 — **T**. Unexpected content, metadata,
  structured-author or conflict variants in diagnostic contract tests.

### `src/diagnostics/content.rs` — 1 missed line

- Line 139 — **I**. The same QuestionDefinition variant is recognized and returned
  above the later correction match, so its second arm is structurally excluded.

### `src/diagnostics/operations.rs` — 4 missed lines

- Lines 916, 918, 1084, 1145 — **T**. Unexpected name-guidance/content or
  post-create I/O variants in tests for precise causes and truthful write state.

### `src/interaction.rs` — 8 missed lines

- Lines 1126, 1260, 1291, 1321 — **T**. Unexpected typed validation/completion/
  input-context variants in assertions preserving original schema and I/O facts.
- Lines 1309, 1521, 1853, 1867 — **T**. Cancellation callbacks intentionally
  uncalled for ordinary EOF/operational/interrupted failures without deliberate
  cancellation. They prevent falsely reporting cancellation and losing causes.

### `src/interaction/author_terminal.rs` — 29 missed lines

- Lines 65, 87, 104, 125, 139, 158 — **T**. Error-return edges in controlled
  test-source lanes publishing fixed valid author/contact fixtures. This entire
  module is test-only; these are not untested release-mode author sources.
- Lines 219, 305 — **T**. Unexpected controlled-source name or input-error shape.
- Line 488 — **R**. A test PTY reader can receive data after its event receiver
  is dropped; send failure then ends the reader cleanly. Normal completion and
  destructor tests do not guarantee a data send at that exact disconnect boundary.
  It remains a reachable harness-cleanup limitation, not a product invariant.
- Lines 527, 544, 586, 629, 641, 657, 732, 1295 — **T**. Timeout, missing-choice,
  terminal-restoration or selection-visibility failure diagnostics. Rendering
  these transcript/settings arguments requires a failed test assertion or search.
- Lines 648, 649 — **M**. The post-exit event-drain loop can already be closed
  before it starts. The line summary does not establish a missing terminal-close
  contract.
- Lines 714-716, 719 — **M**. The polling tail is bypassed when key-preserving
  terminal flags are already installed at the first check. This is a timing
  observation, not proof the wait branch is impossible.
- Lines 746, 747 — **M**. Destructor kill/poll cleanup may observe the child
  already exited and need no sleep iteration. The separate destructor test
  verifies actual PID disappearance/reaping rather than requiring a delay.
- Lines 826-828, 831 — **M**. The external source can already have its killed
  status at the first poll. The result is still checked for SIGKILL; the
  deadline/sleep tail need not execute to establish that result.

### `src/interaction/author_wait.rs` — 4 missed lines

- Lines 318-320 — **T**. The installed test callback must remain uncalled when
  its scoped terminal-operation injection is dropped without use. The test
  asserts both non-invocation and cleared thread-local injection state.
- Line 372 — **T**. Operational terminal failure must not invoke the deliberate
  cancellation feedback callback or erase its original I/O context.

### `src/main.rs` — 40 missed lines

- Lines 548, 654, 700, 716, 741, 861, 952, 1028, 1299 — **T**. Unexpected parser,
  command, UTF-8 rejection, completion or dependency-error variants in tests.
- Lines 1131, 1132, 1150, 1151, 1179, 1180, 1218, 1570 — **T**. File/inline/
  saved-answer routes must not select guided input or install a session; compact
  completion must not render an outro; failed startup cannot collect a handle.
- Lines 1624-1630, 1632-1636, 1638 — **T**. The parser-error `.map` success
  closure must not dispatch operational work. This includes its hypothetical
  `run_in` call and discovery/input callbacks, not a missing production command.
- Lines 1650-1652, 1654, 1669-1671, 1698-1700 — **T**. Preflight/schema readiness
  failures precede discovery/input; add must not invoke init's input/discovery
  callbacks. Their panic/increment bodies are intentionally unexecuted.

### `src/question_prompts.rs` — 11 missed lines

- Line 179 — **R**. Fatal boolean-validation propagation remains unresolved.
  Boolean payloads cannot exceed answer size/depth/node limits, and string regex
  constraints do not evaluate booleans. Those facts alone do not prove that every
  supported compiled schema/reference under 0.68.0 is incapable of an Evaluation
  failure. No real boolean witness or complete engine-level proof was established.
- Line 229 — **R**. Native optional-selector rejection logging is a known
  reachable adapter boundary: an optional boolean constrained to true can reject
  a false selection. Callback-level retry/delivery tests do not exercise this
  particular `cliclack::log::error` closure in the final line report. It remains
  an uncovered native-control wiring limitation.
- Line 246 — **R**. Fatal optional-selector validation propagation remains open.
  Enum values are prevalidated during planning, and boolean payloads have the
  restrictions above. Passing arbitrary oversized values to the private helper
  would not demonstrate a selectable production-route answer. No genuine frozen
  candidate failure or complete exclusion proof was established.
- Lines 365, 452, 486, 541, 616, 672, 685, 698 — **T**. Unexpected enum, rejection,
  attribution or resource variants; plus feedback forbidden after native-control
  failure. The expected paths preserve original errors and source attribution.

### `src/usage_errors.rs` — 2 missed lines

- Line 166 — **I**. The wildcard supports future non-exhaustive clap ContextValue
  variants. Locked clap_builder 4.6.10 currently provides exactly the seven variants
  handled above it: None, Bool, String, Strings, StyledStr, StyledStrs and Number.
  A current safe constructor cannot create the future variant.
- Line 747 — **T**. Unexpected suggestion-context shape in its escaping test.

## Measured files with no residual lines

The other 11 files are `src/diagnostic_body.rs`, `src/diagnostic_text.rs`,
`src/diagnostics.rs`, `src/diagnostics/io_context.rs`, `src/diagnostics/questions.rs`,
`src/layer_manifest/decode/yaml.rs`,
`src/layer_manifest/schema/name_diagnostics.rs`, `src/presentation.rs`,
`src/questions.rs`, `src/usage_errors/catalog.rs` and `src/usage_errors/facts.rs`.
This is a line-inventory observation, not a claim of exhaustive behavioral tests.

## Handoff boundaries

The exact ledger is intended for independent review against the retained summary
and immutable source. In particular, reviewer acceptance must not silently convert
R limitations into invariants, infer native Windows execution from cross-checks,
or turn a line-only macro/timing observation into a claimed missing behavior.

All necessary schema, isolation, loss-prevention, cancellation, resource-bound
and atomic-write checks remain intact. This record accepts neither fabricated
execution nor guard removal as evidence. It authorizes no further implementation;
it preserves the remaining uncertainty for the PR reviewer.
