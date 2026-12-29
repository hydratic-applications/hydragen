# CLI diagnostic family coverage

This is the maintained presentation audit map. “Migrated” describes construction
and delivery, not a claim that validation behavior changed. Remove's separate
operation-specific prerequisite policy permits safe declaration deletion with
retained-data warnings; generic strict checks remain unchanged. Source-access,
file-state and exit/stream policies still apply.
Test names below identify coverage to run; their presence is not a passing-run
record. Record actual commands and results separately when validating a change.

## Migrated application-owned families

| Family and production location | Role and trust boundary | Coverage |
| --- | --- | --- |
| Metadata, decoding, schema setup and typed violations — `src/diagnostics/content.rs` | Static field/schema labels; escaped file, instance path, keyword, guidance and opaque cause. Related Field/Constraint rows stay adjacent; root location remains `<root>`. | `tests/add_diagnostics.rs`, `tests/operation_diagnostics.rs`, `tests/interactive_operation_diagnostics.rs`; content source units; `tests/interactive_diagnostic_roles.rs` |
| Answer association — `content.rs` | Strict callers retain separate Answer group/Available answer keys blocks, location and no generic migration Tip. Remove preserves unmatched groups silently; their presence does not establish dependency selection. `AnswerKey` Display already escapes; do not escape twice. | `tests/add.rs`, `tests/answer_associations.rs`, `tests/operation_aware_remove_cli.rs`; separate silent preservation from demonstrated selected-cleanup limitations |
| Source question definitions — `src/diagnostics/questions.rs` | Origin/location, related Field/Constraint, conflicts, details, setup/resource facts and final useful Tip. Source schema owns validity, not presentation. | `tests/interactive_diagnostic_roles.rs`, question source units, `tests/questions_schema.rs` |
| Saved/supplied answers and answer files/inline maps — `questions.rs` | Effective keys, saved/file/inline/collected locations, resource/limit/observed rows, presence/source-schema rules and causes are escaped values. Keep optional omission, saved nonreplacement and no-fallback correction facts. | `tests/interactive_questions.rs`, `tests/interactive_diagnostic_roles.rs`, `tests/answer_keys_collection.rs`, `tests/questions_optional.rs`; questions source units |
| Add verification, bases and conflicts — `src/diagnostics/add_verification.rs` | Typed Source/Existing dependency/Current layer role, escaped identity, normal typed occurrence. Field/path/reason/conflict context precedes recovery; relative-base text remains prose. A conflicting source may deliberately be a plain heading used as a normal field value. | `tests/add_diagnostics.rs`, `tests/interactive_add.rs`, shared `tests/add_diagnostic_support` and `tests/diagnostic_body_support`; source units |
| Remove selection and identity lookup — `src/diagnostics/removal.rs` | One failed action and known reason share a logical severity headline; unknown, ambiguous and unavailable identity remain distinct. Concrete recovery uses the observed selected filename. Typed Layer/Existing dependency/Current layer headings and numbered Matching declaration retain normal escaped values. Selection, source access and true write state are unchanged. | `tests/remove_cli.rs`, `tests/interactive_remove.rs`, `tests/removal.rs`, `tests/diagnostic_wrapping.rs`; removal source units |
| Init metadata, flags, name suggestions and prerequisites — `src/diagnostics/operations.rs` | Field/input flag/cause labels; rejected names/components are not filesystem paths. Preserve occupied-target, cause-specific correction and schema-policy fallback. | `tests/init.rs`, `tests/operation_diagnostics.rs`, `tests/interactive_operation_diagnostics.rs`, `tests/author_metadata.rs`; operations source units |
| Edit, encoding, replacement, staging and cleanup — `operations.rs`, `removal.rs` | Escaped details/cause/staging path/cleanup failure. Outer wrappers own recovery and truthful operation state; do not inherit a child's no-change claim. | operation fixtures and source-unit deterministic replacement/edit seams; `tests/questions_persistence_edit.rs`, `tests/remove_cli.rs` |
| Completion/reporting — `operations.rs`, `removal.rs`, `main.rs` | Completion failure is labelled; created/updated/unchanged state comes from typed flow. Primary completion write/flush precedes queued post-write warnings; a returned failure suppresses them. One truthful report state, no rollback or cancellation claim. | `tests/operation_diagnostics.rs`, `tests/interactive_operation_diagnostics.rs`, `tests/remove_cli.rs`, `tests/output_failure_support`; deterministic shared completion-gate source units |
| Removal result identity — `src/removal.rs`, `src/presentation.rs` | Stored reference is primary for every selector. Optional local name is separate display metadata, populated only after successful plan preparation. Display-only failures/discoveries are silent; published references retain versions without parentheses. Selection and ownership do not depend on enrichment. | `tests/removal_reference_results.rs`, removal cache/proof units and updated single/batch PTY completion checks |
| Shared dependency identity — CLI presentation, guided add/question context and known-question diagnostics | Use the retained raw declaration reference plus local declared name consistently for add/remove, no-op, Already present, answer-only feedback and guided identity. Keep names, answer keys, destination identities and failure-source evidence distinct. No new lookups or formatted backend identity fields. | Shared composer tests, add outcome/alias/answer-result tests, actual guided/diagnostic delivery and existing removal regression coverage; execution recorded in `unify-dependency-labels` and the later `integrate-main-removal` |
| Known root/init/add/remove parser failures — `src/usage_errors/facts.rs` | Choices, commands, conflicts, required inputs and Tip use authored labels. Clap values/suggestions are escaped; usage/help comes only from verified command metadata. | `tests/usage_errors.rs`, `tests/interactive_usage_errors.rs`, init/add parser PTY cases; facts/catalog source units |
| Unknown parser context/fallback — `src/usage_errors.rs` | Outer Arguments/Command/Value/Details/Cause/count/Tip labels are authored. Payload contents remain opaque even when they spell labels. Unknown ownership must not invent usage/examples. | usage source units, `tests/diagnostic_safety.rs`, parser hostile-value PTY cases |
| Central Tip, explicit blocks and groups — `src/diagnostic_body.rs` | Ordered `Supporting` blocks and typed `Row`; related rows adjacent, distinct blocks exactly one literally empty line, all group continuation lines four-space indented. No independent fields bucket. | diagnostic-body source units; `tests/diagnostic_body_support`, `tests/diagnostic_style_support`; captured and PTY families |
| Actual operational error delivery — `src/main.rs`, `src/diagnostics.rs` | Main calls `render_error`, retaining roles through final `Diagnostic::render`, not plain `.body()` followed by headline decoration. | actual CLI operation/add/remove/question PTY cases; `terminal_error_delivery_retains_authored_roles_and_plain_display_is_unstyled`; structural guard |
| Duplicate discovery warning — `src/diagnostics.rs` | Yellow headline, normal priority prose, typed neutral Tip, deduplicated before dependent failure; stderr/best effort and one invocation gap remain. | `tests/interactive_add.rs::duplicate_warning_uses_shared_yellow_headline_once_before_red_errors`, duplicate-warning operation fixture, `tests/interactive_questions.rs` warning-first cases |
| Failed post-creation observation warning — `diagnostics.rs` observation/warning delivery helpers | Same production composition, `render_severity`, invocation gap and best-effort writer logic. Escaped rich context and Tip retain roles without inheriting no-change state. | Source units `failed_observation_delivery_keeps_roles_blocks_stderr_and_one_shared_opening_gap` and `failed_observation_delivery_is_best_effort_even_when_gap_or_body_writes_fail` |
| Remove selected-cleanup limitations — removal diagnostic delivery | After replacement and successful completion write/flush only. Warn from reviewed typed facts proving an existing selected-key member whose deletion was withheld by unknown surviving ownership. Unmatched, shared-with-survivors, opaque-only and unrelated configuration are silent. No saved payloads, nested schema fragments or whole-audit incompleteness claims. Cap relevant notices, not core proof; keep authored labels through best-effort delivery and preserve already-updated state. | `tests/operation_aware_remove_cli.rs`, `tests/interactive_remove.rs`; positive withheld-cleanup, silent matrix, overflow and warning/completion failure source units; runtime verification is recorded separately |
| Shared layer-context paths — `src/diagnostic_paths.rs`, diagnostic adapters and operation delivery | Default filesystem display to the established layer root, not nested invocation cwd. Keep raw references/keys/metadata and opaque causes unchanged. Native-component relationships and typed roles govern shortening; unknown aliases, outside/recovery targets and volumes keep useful fallback. No display-only I/O. | Path-adapter units, `tests/layer_context_diagnostics.rs`, verification/operation fixtures and affected terminal families; actual platform coverage belongs in verification |
| Shared prose/literal layout — `src/diagnostic_layout.rs`, `diagnostic_body.rs`, `presentation.rs` compact diagnostic boundary | Explicit authored prose wraps by display cells; literal/opaque atoms and their internal spaces do not. Typed headline/body roles survive final delivery, with severity-styled headline continuations, neutral supporting content and hanging label/Tip indentation. Canonical `.body()` stays unwrapped; native usage/examples are not rewrapped. | Layout/body units, `tests/diagnostic_wrapping.rs`, logical-headline-aware family helpers and production-boundary guards; executed results belong in the successor verification record |
| Compact results — `src/presentation.rs`, `src/help.rs` counted-label helper | Added/Already present/Removed sections use neutral bold cyan and typed dim counts; Removed trailing colon is separately accented. Answer-only updates use one compact `Saved answers for <labels> to <destination>.` result; references-added results omit additional answer summaries. Single-result emphasis and vertical dependency outcome groups remain distinct. | `tests/interactive_add.rs` grouped results, `tests/interactive_remove.rs`, `tests/interactive_diagnostic_roles.rs::added_dependency_with_recorded_answers_has_only_the_dependency_completion`; presentation source units |

The failed-observation tests inject a writer into the same production delivery
path; they do **not** exercise OS stderr handle acquisition or a public CLI
failed-observation process end to end. Their later completion output is simulated
writer output, not actual command completion/exit. Duplicate-warning PTY/process
tests independently cover real stderr/process routing, warning ordering and
subsequent command outcomes. Keep these evidence boundaries explicit.

## Already consistent and intentional boundaries

| Disposition and location | Why retained; narrow boundary | Coverage |
| --- | --- | --- |
| Already consistent — help palette and usage/example syntax in `src/help.rs` | Same neutral hierarchy; native width-aware wrapping, bold trusted syntax and dim placeholders. Not a universal body renderer. Usage/Example stay adjacent. | `tests/interactive_usage_errors.rs`, `tests/help_output_support`, `tests/usage_body_support` |
| Already consistent — severity/status headlines and invocation gates in `src/presentation.rs` | Red/yellow/green/blue semantics, single-result name emphasis, opening gap, CI/redirect/colour controls remain established. | presentation source units; operation/parser/init/add/remove/question PTY gates and opening tests |
| Native — explicit help and version | Successful stdout, parser-first, help document layout; version unstyled. No diagnostic frame or footer migration. | `tests/interactive_usage_errors.rs` hostile-layer/help/version and redirect-mask tests |
| Native — guided prompts, optional controls, rejection/cancellation in `src/interaction.rs` | Cliclack owns input/redraw/retry/Skip/completed rows. Do not replace controls or style their strings as compact fields. | `tests/interactive_init.rs`, `tests/interactive_questions.rs` required/optional/retry/Skip/cancel and no-early-write cases |
| Native — dynamic headers/JSON-entry prose in `src/question_prompts.rs` | Source/question attribution is quiet native context, not a compact source heading. Preserve payloads and escaping. | question prompt source units; interactive question narrow/native frames |
| Native — provenance and progress in `src/author_discovery`, interaction and author-wait code | Stable dim source summaries and native progress have their own supported hooks and resource/cancellation rules. Adjacent compact diagnostics still follow the shared model. | `tests/interactive_init.rs`, `tests/author_discovery_routes.rs`, source discovery/wait units |
| Opaque — library `Display`, external parser/schema/I/O and unexpected causes | Keep escaped useful data, not inferred internal labels. An authored outer Field/Details/Cause label is **not** exempt. Plain Display and SourceHeading plain summary/value uses are legitimate. | `tests/diagnostic_safety.rs`, hostile parser/operation/source cases, source fallback units and guard synthetic adjacent-label cases |

## Authored-prose adoption record

`clarify-and-wrap-diagnostics` reviewed the current compact families below.
This records source-boundary decisions; executed results belong in that change's
verification record. The recovery inventory contained 64 production correction
assignments plus `missing_current` construction and parser Tip rows. Counts help
find sites; they do not prove adoption or runtime correctness.

| Source family | Explicitly adopted authored content | Literal, opaque or native boundary retained |
| --- | --- | --- |
| `operations.rs` | Init/input/load/edit/replacement/completion headlines, recovery, supporting explanations and typed operation state; all 27 inventoried corrections | Commands, flags, filesystem locations and metadata leaves are literal. Open library action strings and child I/O/parser/schema details remain opaque; closed replacement-operation clauses are authored prose. |
| `content.rs` | Metadata/schema/association outer explanations and all five corrections | Field/reference/key/path leaves are literal. Upstream schema-authored guidance, validator details and structured constraint/key-list values remain opaque. Outer labels/connective text are not exempt. |
| `add_verification.rs` | Direct/grouped problems and recovery, including 11 corrections and the struct-initialized missing-current correction | Source identities, conflict paths, references and occurrence data keep typed/literal roles. Child I/O/decoder detail remains opaque. |
| `questions.rs` | Answer-file/inline/collection/definition problems, 12 corrections and state | Question IDs, keys, files, pointers and commands are literal; decoder/validator/evaluation details remain opaque. Recovery distinguishes an existing recorded path from a new source's first supplied path. |
| `removal.rs` | Single action/reason headlines, grouped problems, seven corrections and relevant cleanup explanations | Requests/keys/locations stay literal. Unknown, ambiguous and unavailable identity are distinct typed cases; completed-cleanup effects remain independently proven. |
| `diagnostics.rs`, `diagnostic_paths.rs`, `io_context.rs` | Discovery/output/base prose and two corrections opt into the shared text model | Paths remain literal. `io_context` forwards typed errors and source chains to migrated adapters rather than inventing another prose sink. |
| `usage_errors.rs`, `usage_errors/facts.rs`, `usage_errors/catalog.rs` | Supported summaries, four authored suggestion kinds, choice/list separators and outer help prose | Arguments, choices and help commands are literal. Copied Suggested/custom/raw/external framework payloads are opaque. Trusted usage/examples remain native. |
| `diagnostic_body.rs`, `diagnostic_layout.rs`, compact `presentation.rs` | Structured headline, rows, groups, recovery, outer help and state use shared cell-based layout | Existing String conversions remain opaque until explicitly classified. Canonical `.body()` is unwrapped; native/direct opaque presentation, help/version, prompts, provenance, progress and result statuses retain their narrow layouts. |

## Regression guard and review obligations

`tests/diagnostic_style_support` replaces blanket supporting-ANSI bans with
positive expected-role checks: neutral labels must be accented, while identities,
numbers, data and ordinary prose must not acquire styles. Trusted syntax has a
narrow separately checked palette. New fields need corresponding expectations.

`tests/diagnostic_presentation_guard.rs` is an executable, bounded structural
backstop. It checks production prose sinks in diagnostic adapters for new
preformatted authored-label strings without depending on a fixed English label
whitelist. It checks named production error/warning delivery boundaries, including
writer-injection wrappers, against plain `.body()` flattening. Synthetic new labels
and a delivery bypass must fail; nearby native controls or explicitly escaped
opaque data must not exempt an adjacent application label. Static authored fields,
ordinary prose and a plain source heading as a field value remain allowed.

This focused token guard is not a full Rust parser or arbitrary data-flow proof.
Review new modules/output paths, update its bounded scope and this matrix, and
retain actual delivery tests. Do not broadly exempt whole files or permit all
ANSI/colon-bearing strings. No guard, fixture, source or build script loads
planning artifacts.

Cross-family validation must retain normal/narrow terminal widths, plain/styled
equivalence, hostile controls and label-like data, ordinary Unicode/backslashes,
all redirect masks, CI, dumb terminals, explicit disables over force, and
non-interactive styling. Preserve no-write, exact-reference/source-independent
selection, alias handling, parser-first ordering, streams/exits, opening gaps,
child cleanup and partial/completed-write state assertions.
