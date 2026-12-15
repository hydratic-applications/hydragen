## 1. Reconciled plan and coverage gate

- [x] 1.1 Review proposal/design and all four delta specs against the accepted JSON Schema direction, AGENTS validation authority, foundations, and question 14; preserve the separate philosophy change.
- [x] 1.2 Obtain independent coverage approval for the concrete schema-position/reference/resource profile, typed-value routes, source-preserving persistence, and eligible-terminal file-isolation matrix before runtime implementation. Prior architecture/direction approval is not implementation or coverage completion.

## 2. Backend: schema, frozen source model, and persistence

- [x] 2.1 Extend maintained layer manifest root definitions for optional question maps, object/boolean schemas, answer maps with arbitrary JSON values, and shared identifier/alias structure; keep init generation unchanged and runtime fixtures outside OpenSpec.
- [x] 2.2 Implement terminal-independent in-memory alias normalization at exactly the documented root/map/single/array schema positions, including definitions without enabling a legacy dialect. Test equal/conflicting aliases, property-name dictionaries, literal enum/const/default/examples/required data, and unknown extension payloads; preserve authored bytes.
- [x] 2.3 Reuse jsonschema 0.59 Draft 2020-12 meta-validation/compiler and offline format assertions with an offline deny-retrieval registry. Attribute invalid authored schemas separately from bundled setup failures; support canonical and alias schemas through one API.
- [x] 2.4 Enforce the initial reference profile before compilation: root $id allowed, nested $id refused, fragment-only $ref/$dynamicRef to recognized local schema positions/anchors, acyclic references allowed, recursive graphs refused, and no network/file/cross-question retrieval. Add deterministic acceptance/refusal tests.
- [x] 2.5 Enforce schema limits (256 KiB, JSON tree depth 32, 2,048 JSON value nodes including literal data, 4,096 reference-expanded schema-position visits), answer limits (64 KiB, depth 64, 4,096 value nodes), and library regex backtracking 10,000. Test exact/over boundaries and attributed resource/evaluation failures without weakened validation.
- [x] 2.6 Retain already-loaded requested source documents and compiled schemas in verified direct-request observations, deduplicate by verified identity, freeze definitions, and expose deterministic request/BTreeMap question order without traversing transitive or unrequested questions.
- [x] 2.7 Implement typed JSON answer planning with absent-vs-null/false/0/empty-string distinction, whole-schema validation on every route, saved valid reuse, invalid current saved failure, preserved saved extras, and completeness for every declared question without defaults or optional-question semantics.
- [x] 2.8 Implement read-only strict JSON answer-file decoding using maintained duplicate-key guards at every depth, maintained map definitions, exact requested layer/question checks, full-schema value checks, equal saved/file deduplication, conflict attribution, and combined completeness. Cover malformed/duplicate/wrong-shape/unknown/invalid/conflicting/incomplete files and distinct invocation-cwd file paths.
- [x] 2.9 Prepare enum candidate filtering with the full compiled validator and limits; expose original typed values in authored relative order and explicit literal-false/no-admissible-enum refusals. Do not add a general satisfiability analyzer.
- [x] 2.10 Extend insertion-only editors for absent answer roots/groups/keys and combined dependency/answer changes across JSON/JSONC, YAML/YML block/flow, and TOML inline/table/dotted layouts; preserve comments, field/reference order, authored schemas/aliases, line endings, final-newline presence, and existing boundary safeguards.
- [x] 2.11 Enforce actual lossless JSON-value representability through encoding and established-parser roundtrip; specifically test TOML nested null and numeric limits as no-mutation refusals, and accept representable mixed arrays rather than blanket-refusing them.
- [x] 2.12 Extend complete-candidate, frozen-answer, intended-decoded-change, and insertion-only proofs; independently specify exact source output/permitted insertions for reference-only, answer-only, combined, true no-op, unsafe-edit, and representation-refusal cases in all five formats.
- [x] 2.13 Preserve one hidden-sibling sync/close/permission-preserving atomic replacement for actual changes only. Test no staging during incomplete input/refusals, fully answered no-op byte/metadata retention, pre-replacement original preservation, cleanup failure attribution, and existing concurrency/file-identity limitations.
- [x] 2.14 Publish the CLI-facing typed API, source/error attribution, route-independent validation entry points, change/outcome distinctions, and focused backend test results for handoff; keep CLI rendering/templates out of backend code.

## 3. Independent backend review gate

- [x] 3.1 Obtain independent oracle review of schema authority, exact alias traversal, reference/resource profile, answer-file validation, frozen typed values, and insertion/atomic safety; reconcile actionable findings in the backend lane before CLI work.
- [x] 3.2 Run queue-admitted focused schema/library/editor validation with explicit installed toolchains and record results/limits. Keep unrelated concurrency-sensitive author-discovery baseline observations separate from feature regressions.

## 4. CLI: native prompts, isolated automation, and reporting

- [x] 4.1 Add clap's add-scoped long-only --answers option and integrate input-mode selection after successful parsing; preserve source requirements, help/version/parser-first behaviour, init semantics, global non-interactive placement, and all colour/CI/redirect gates.
- [x] 4.2 Wire full-batch/frozen question preparation before any guided opening; keep questionless/fully answered/file routes compact and entirely free of sessions. Ineligible input with missing answers must fail with useful terminal/file recovery, never piped input or terminal reopening.
- [x] 4.3 Implement the small shared cliclack adapter: filtered typed enum select, raw string text, boolean confirm, numeric strict-JSON text, and generic strict-JSON fallback for complex/ambiguous schemas. Validate every submitted payload with the same backend compiler/limits; preserve empty string and raw types without coercion/default insertion.
- [x] 4.4 Add shared structured diagnostics for authored schema/profile/resource failures, invalid saved values, file decode/map/key/value/conflict/completeness failures, format representability, and guided retries. Preserve useful authored pointers and both conflict locations, display-only escaping, streams, source grouping, and truthful write state.
- [x] 4.5 Integrate one cancellable guided session with native theme/wrapping/scrolling and in-memory progress; test Escape and Ctrl-C after multiple accepted questions across sources, EOF/I/O failures, one cancellation report, no staging/writes, and no duplicate stdout completion.
- [x] 4.6 Report reference-only, answer-only, combined, and no-op outcomes accurately; preserve legacy questionless text, request ordering, compact stdout vs guided stderr, green actual changes vs blue true no-ops, and no answer payloads in completion.
- [x] 4.7 Cover deterministic post-replacement completion write/flush failures for combined and answer-only updates, unchanged-state no-op failures, and cleanup/reporting boundaries without rollback, descriptor prechecks, or new propagation for best-effort diagnostics.
- [x] 4.8 Add captured CLI coverage for all answer JSON types, saved extras vs rejected supplied extras, invalid saved current values, alias/canonical schemas, strict parsing failures, help/usage before file reads, explicit source scope/order, full-batch-before-question failures, and no-question regressions.
- [x] 4.9 Add bounded split-stream real-PTY coverage proving complete/incomplete/malformed/duplicate-key/wrong-shape/unknown-layer/unknown-question/schema-invalid/invalid-enum/conflicting files never enter cliclack even in eligible terminals, with filesystem/no-staging assertions.
- [x] 4.10 Add bounded PTY coverage for native enum/text/boolean/numeric/JSON fallback inputs, full-schema enum filtering and boolean rejection, strict JSON correction, falsy/empty values, hostile control display with unchanged stored values, narrow/colour-disabled/long-list behaviour, and cancellation after progress.

## 5. Independent CLI and DX review gate

- [x] 5.1 Obtain independent oracle review of route isolation, native adapter scope, cancellation/persistence boundaries, all outcome/reporting states, and the complete captured/PTY acceptance matrix; reconcile findings before documentation/demo integration.
- [x] 5.2 Review actual help, prompts, correction/error families, cancellation, and completion together in bounded styled/plain terminals for beauty, enjoyment, functionality, and ease of use; record evidence separately from passing snapshots and inspect source preservation.

## 6. Documentation, authorised demo, and final integration

- [x] 6.1 Revise concise README and relevant focused references/contributor guidance for supported schemas, exactly two encouraged aliases with canonical equivalents, annotation-only defaults, required questions, generic JSON fallback, isolated answer-file route, profile/resource limits, and format representability without an exhaustive README tutorial.
- [x] 6.2 Reconcile current-status foundations/design-question/glossary notes with the agreed direction without overruling the product philosophy or rewriting separate historical artifacts. Review revised text from a first-time developer's perspective and check glossary links.
- [x] 6.3 Update the authorised HT001 layer-a layer manifest and prepare layer-b for a real terminal demonstration, preserving any existing metadata and dependencies rather than reinitialising it; preserve button content, do not render anything, and never use the external demo or OpenSpec as runtime build/test fixtures.
- [x] 6.4 Demonstrate native collection and persistence, rerun/no-op, complete file automation, and incomplete-file refusal without prompt fallback; inspect exact destination changes and report any format/support limitation honestly.
- [x] 6.5 Run queue-admitted final formatting, lint, tests, and practical MSRV/package independence checks using explicit installed toolchains; record baseline-sensitive failures and limits without unrelated cleanup.
- [x] 6.6 Run strict OpenSpec validation, reconcile all review findings and guidance conflicts, obtain final independent review, and produce a concise handoff of implemented behaviour, evidence, and remaining limitations. Mark tasks complete only from actual implementation/review results.

## 7. Same-PR inline answers through the existing flag

- [x] 7.1 Record the approved single-flag, leading-object detection contract, native-path escape, top-level object requirement and no-fallback rules in the existing change and contributor guidance.
- [x] 7.2 Implement shared strict inline decoding and typed argument attribution without duplicating validation, preserving native file paths, verification order, saved-answer reuse, prompt-free isolation, atomic persistence and no-ops.
- [x] 7.3 Cover detection boundaries, nested array/falsy values, duplicate/malformed/schema/key/conflict/incomplete input, file/path compatibility, native paths, parser-first handling and accurate inline diagnostics in focused library/captured tests.
- [x] 7.4 Prove complete and failing inline objects remain entirely prompt-free in eligible terminals, retaining existing guided/file interaction regressions and no-write assertions.
- [x] 7.5 Update existing help and user references with both forms, deterministic detection/escape and shell quoting/history/size considerations; preserve the minimal external example and avoid adding a second flag.
- [x] 7.6 Obtain bounded independent review and run admitted formatting, strict lint, stable/MSRV tests and practical package verification; update verification results and complete the same-PR handoff without commits or publication.
