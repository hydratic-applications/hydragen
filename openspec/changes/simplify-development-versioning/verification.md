# Verification

## Scope and review

Removed the root versioning ledger, historical-release evaluator, two harness
schemas, duplicate corpus/harness tests, and related CI setup. Runtime source,
the maintained layer manifest schema, and ordinary Rust tests are unchanged.
No permanent retirement guard was added, following the user's correction.

Independent read-only review found no blocking issues with scope, retained
coverage, workflow security, maintained references, or first-time-reader clarity.
The foundations already express development freedom and stable promises; no
product-philosophy change was needed.

## Retained corpus coverage

All eleven removed corpus cases have ordinary Rust coverage:

- Minimal JSON and TOML init: `tests/init.rs`:
  `every_format_flag_alone_uses_directory_name_and_exact_filename`, and
  `tests/layer_compatibility.rs`:
  `direct_library_init_builds_complete_minimal_documents_without_changing_metadata_input`.
- Occupied init refusal: `tests/init.rs`:
  `every_existing_and_requested_format_pair_refuses_without_reading_or_changes`.
- Combined dependency/typed-answer persistence and source/extra-data preservation:
  `tests/questions_persistence.rs`:
  `complete_file_combined_answer_only_and_noop_persistence_preserve_metadata_in_five_formats`,
  and `tests/layer_compatibility.rs`:
  `accepted_multispace_requirements_survive_combined_answer_only_and_formatting_updates`.
- Missing required answers: the missing, incomplete, and inline refusal cases
  in `tests/add.rs`, including
  `missing_answers_without_file_fail_and_full_batch_and_saved_checks_precede_file_reads`.
- Unsupported source refusal before question interpretation:
  `tests/compatibility_diagnostics.rs`:
  `unsupported_content_is_gated_before_invalid_names_authors_dependencies_and_question_compilation`.
- Existing local self-reference refusal: `tests/add_diagnostics.rs`:
  `captured_verification_family_retains_facts_structure_and_exact_no_write_state`,
  fixture `self-existing`.
- New cycle refusal and tolerated pre-existing downstream loop:
  `tests/dependencies.rs`:
  `new_edges_reject_only_return_paths_and_prefer_proof_over_missing_branches`.
- Incomplete transitive check refusal: `tests/dependencies.rs`:
  `transitive_failures_retain_inner_edge_and_batch_origin_without_mutation`,
  and diagnostic fixture `graph-incomplete`.
- Re-add without transitive audit: `tests/dependencies.rs`:
  `target_ancestors_are_not_searched_and_only_new_edges_traverse_chains`.

No unique behaviour gap required porting tests. This mapping establishes current
coverage, not a historical preservation obligation.

## Executed checks

- `git diff --check`: passed.
- `OPENSPEC_TELEMETRY=0 openspec validate simplify-development-versioning --strict`:
  passed after adding the policy delta.
- Initial `cargo test --locked` could not select a toolchain because no default
  is configured. No global settings were changed.
- Explicit `cargo +stable test --locked`: passed across 48 test targets;
  1,232 tests passed, none failed. One existing child-only controlled terminal
  driver is ignored by the normal harness; no tests were newly ignored.
- Coverage/workflow suite with isolated `diff-cover[toml]==10.6.0`:
  all 58 tests passed.

## Coordination and limits

The two recent parallel sessions were notified not to restore ledger additions
or evaluator setup. The badge session acknowledged and removed its 18
branch-local assessment additions. Other branches still need merge/rebase
review; deletion and agent guidance are not automatic enforcement.

No GitHub-hosted Linux/Windows CI runs or local minimum-Rust run are claimed.
The existing stable/MSRV/Windows jobs remain in the workflow.
