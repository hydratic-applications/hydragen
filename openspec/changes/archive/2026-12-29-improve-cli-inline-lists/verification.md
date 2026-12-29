# CLI list presentation verification

## Site audit

Reviewed application-owned dynamic joins and static CLI prose. Layout is chosen
before punctuation; none of the existing layouts requires redesign for this
increment.

- `presentation::add_introduction`: inline operation sentence, `and`; verified
  deduplicated requested layer names, not paths or all existing dependencies.
- `presentation::add_completion`: inline answer-only sentence, `and`; only layers
  receiving new answers. Existing per-name bold/status-colour styling stays.
- `diagnostics::duplicate_warning`: inline filename inventory, `and`; short fixed
  filenames. Selection-priority syntax remains ` > `, not English prose.
- `usage_errors::facts`: inline diagnostic inventories; required/conflicting
  arguments use `and`, while possible values, commands, and spelling suggestions
  use `or`. Quoted items remain quoted.
- `layer_manifest::LayerManifestError::Missing`: inline filename alternatives,
  `or`, in the library-facing human diagnostic.
- `author_discovery`: compact Author/email/URL source-family annotations, `and`.
  Internal detailed source hints use the same shared grammar. Grouping, source
  order, contact attribution, Enterprise hosts, and eligibility remain intact.
- `help` and root command summary: static source-family, stream, input-flag,
  character, path-alternative, and operation-boundary enumerations gain Oxford
  commas. File-access recovery prose does too.
  Syntax examples and clap-owned possible-value annotations are not English
  inventories composed by Hydragen and retain native syntax.
- Other static diagnostics use appropriate `and`/`or` grammar, including
  reference alternatives and file-access recovery. Review corrections together
  with their known causes rather than changing every comma in prose.

Preserved layouts and exclusions:

- Counted `Added` / `Already present` groups remain one dependency per line.
- Source-grouped verification failures retain independent labelled blocks.
- Author/contact/format/question selectors retain native vertical option rows.
  A source annotation within a row is still inline; wrapping remains native.
- Help command/option sections remain vertical with native wrapping.
- `usage_errors::opaque` retains raw context evidence and third-party rendered
  leaves unchanged. Its comma joins encode opaque evidence, not inferred English.
- Schema/format diagnostics, command/input syntax, paths, version components,
  priority chains, persisted values, and machine-oriented output remain outside
  the inline formatter. Whitespace and newline joins remain structural.

## Checks

The first attempted Cargo invocation found no default Rust toolchain;
the installed `stable` toolchain is used explicitly without changing user config.

Completed initial checks:

- `cargo +stable test --locked --lib`: 130 passed at the initial formatter stage.
- `openspec validate improve-cli-inline-lists --strict`: valid.
- The new assessment validates against
  `schemas/versioning-assessment.schema.json` with JSON Schema Draft 2020-12
  using an isolated `uv` environment and pinned `jsonschema==4.25.1`.
- An initial all-target compilation exposed one missing slice borrow in the
  command-alternatives branch; corrected. The subsequent run exposed remaining
  comma-only source-summary expectations in existing fixtures; corrected without
  weakening source order, eligibility, contact, or terminal assertions.
- `cargo +stable fmt --all --check`: passed after formatting.
- `cargo +stable clippy --locked --all-targets -- -D warnings`: failed on three
  existing `clippy::result_large_err` diagnostics in `src/lib.rs`'s
  `create_init`, `create_init_observing`, and `create_init_writing` signatures.
  The current stable toolchain is Rust 1.99.1. The error type and these functions
  are unchanged; the only diff in `src/lib.rs` is `pub mod inline_list;`.
  No lint suppression, API refactor, or support-policy change was made to conceal
  this unrelated limitation.
- A full default-parallel all-target run reached every target. Besides remaining
  old human-text expectations (subsequently corrected), it observed one
  process-lifecycle timing failure:
  `preparation_cancel_drop_and_lifetime_stop_owned_processes_and_reject_late_publication`
  returned `Err(Abandoned)` where `Err(Unavailable)` was expected. That assertion
  and its implementation were not changed; the full serial rerun passed that
  test unchanged. This is evidence of a transient contention-sensitive failure,
  not proof that all parallel scheduling will be reliable.
- Final `cargo +stable test --locked --all-targets --no-fail-fast -- --test-threads=1`:
  **1,006 passed, zero failed, one intentionally ignored child-only terminal
  driver**, across 35 targets. All 69 interactive-init tests and all 15
  interactive-question tests passed, including contextual/contact wrapping,
  cancellation, the new list-width matrix, and existing persistence safeguards.
  The complete command log is
  `/Users/Leyton/.local/share/opencode/shell/4415b89b86d1176f5d72971a70815b56e9e34684/sh_2bf7c7622001PjEOkJvUXf3kGb.out`.
- Final `openspec validate improve-cli-inline-lists --strict`,
  `cargo +stable fmt --all --check`, and `git diff --check`: passed.
  The compatibility record was revalidated successfully offline; the separate
  historical compatibility evaluator was not run because no independently
  supplied comparison-base context was provided. No historical baseline,
  publishing readiness, Windows execution, or cross-terminal-font guarantee is
  claimed by this increment.

### Specification coverage

- Layout selection and future-command guidance: `AGENTS.md#list-presentation`,
  `docs/cli-diagnostics.md#lists-and-layout`, and the site audit above.
- Individual outcomes / independent failure groups: existing
  `multiple_mixed_and_internal_empty_add_results_keep_wording_and_group_layout`
  plus new `inline_grammar_and_vertical_groups_stay_distinct_at_review_widths`.
- Inline filename inventory and priority syntax:
  `duplicate_filename_inventory_uses_oxford_comma_without_changing_priority_syntax`.
- Alternative values, joint requirements, quoting, and escaping:
  `inline_diagnostic_lists_distinguish_joint_requirements_and_alternatives`
  and `missing_layer_manifest_lists_filename_alternatives_without_changing_path_escaping`.
- Empty, single, pair, three, and longer lists with both conjunctions:
  `inline_list::tests`; literal items and duplicates remain caller-owned.
- Styled/plain grammar and normal-weight separators:
  `answer_list_punctuation_has_status_colour_without_name_emphasis`
  and existing introduction/completion presentation tests.
- Author/contact source grouping, first-source order, host suffixes, contact-only
  attribution, and unchanged accepted values: existing author-discovery grouping
  tests, updated only for deliberate grammar changes.
- Stable picker focus, aligned actions, theme reset, wrapping, clearing, and
  cancellation: existing interaction and real-terminal init tests, including
  `contextual_organisation_rows_and_contacts_stay_stable_at_review_widths`
  and `contact_sources_wrap_and_clear_independently_with_scoped_themes_in_real_terminals`.
- One/two/three/four answer recipients and inline/file input:
  `inline_answer_lists_use_conjunctions_and_oxford_commas_for_inline_and_file_input`.
- Duplicate/subset recipients and no payload exposure:
  `answer_only_completion_names_only_receiving_layers_in_deduplicated_request_order`.
- Guided/unguided delivery, persistence, counted groups, formatting-only, canonical
  no-op, and completed-write reporting state: existing completion/persistence
  regressions plus the new width-matrix terminal test.

## Terminal presentation review

Reviewed real split-stream PTY transcripts from the passing
`inline_grammar_and_vertical_groups_stay_distinct_at_review_widths` test:
40-, 60-, and 80-column terminals, each styled and `NO_COLOR`, covering guided
three-layer answer-only introductions/completions, mixed reference result groups,
and two independent source failures. Raw ANSI, plain transcripts, and prompt
frames are saved under
`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/inline-lists-questions/`.

Also reviewed the 40/60/80-column `context-author-active-*` terminal-screen
captures from the passing contextual-author test under
`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/inline-lists-operations/`.
These are actual terminal-emulator screen observations, not just joined strings.

Findings:

- **Ease of use and functionality:** `Add tooling, rules, and ui to app` and
  the answer-only outro read as complete English lists. Exactly the three
  receiving layers are named; result channels and stored answers are unchanged.
- **Scanning:** `Added (2)` followed by tooling/ui on their own lines and
  `Already present (1)` followed by rules retain their hierarchy in both colour
  modes. Independent failures retain separate ordered source labels, causes,
  recovery, and one no-change statement.
- **Beauty and enjoyment:** The added conjunctions remove the abrupt raw-data
  feel of comma-only sentences. Separators stay quieter than bold layer names;
  no extra banners, instructions, counts, icons, or completion groups were added.
- **Narrow widths:** A long answer outro may wrap physically while remaining one
  logical sentence, as intended by the existing answer-summary contract.
  Long Enterprise source annotations still wrap naturally across several lines,
  especially at 40 columns. This is the explicit cost of retaining complete
  provenance, not a newly invented vertical inventory or silent truncation.
- **Stable interaction:** Contextual Author options remain separate native rows.
  The contextual-author test verifies their wording and physical wrapping remain
  fixed as focus moves, with dim annotations and no extra description rows.
- **Scope of evidence:** Observed on macOS/Apple Silicon PTYs. These tests do not
  establish identical font rendering in every terminal emulator or Windows.

## Product and documentation review

The existing foundations' DX value already requires readable, consistent
presentation and useful diagnostics. No new product value or glossary term is
needed. Standing operational guidance belongs in `AGENTS.md`; historical changes
remain unchanged. The completed unsynced answer-summary change retains its other
completion rules; this change explicitly supersedes its comma-only choice.

Read the revised `AGENTS.md` rule and diagnostic reference as a first-time
developer: layout selection is explained before grammar, both conjunctions have
concrete examples, vertical-layout uses are explicit, and syntax/opaque-data
exclusions prevent mechanical replacement. No prior design conversation is
needed to choose the layout or formatter. Every delta-spec scenario maps to
the checks or review evidence above; platform, lint, and baseline gaps are
explicit rather than hidden by passing snapshots.
