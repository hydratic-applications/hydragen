# Init short-flag verification

Verified on 2026-12-04 on Apple Silicon macOS with Rust/Cargo 1.99.1 using the
installed `stable` toolchain explicitly. Added its missing rustfmt component;
the global default toolchain configuration was not changed.

## Automated checks

- `cargo +stable fmt --all --check` — passed.
- `cargo +stable test --locked --test init --test author_discovery_routes -- --test-threads=1`
  — passed: 51 init tests and 16 discovery-route tests.
- `cargo +stable test --locked -- --test-threads=1` — passed: 795 tests,
  zero failures, three existing ignored tests. The ignored tests are the
  child-only terminal driver and the two documented upstream cliclack #115
  regressions.
- `openspec validate add-init-short-flags --strict` — passed.
- `git diff --check` — passed.

Parser coverage verifies each short/long mapping, mixed spellings, missing
values, unsupported formats, repeated options in both spellings, contact
requirements satisfied by `-a`, init-only scope, long-only contact/interaction
controls, and unchanged help/version shortcuts.

Integration coverage compares output bytes across all five formats for minimal
and optional metadata, including Unicode, whitespace, escaping, and author
shorthand with matching explicit contacts. Independent decoding checks the
expected data. Existing field-order tests also pass. Short-form validation and
contact conflicts retain canonical long-flag diagnostics, no-write failures, and
schema-backed validation. `-n` overrides invalid directory-name defaults.

Production-route tests cover terminal/CI combinations through the real dispatch
path. Executable canaries verify no source-tool processes on excluded routes;
bounded actual-terminal tests confirm each short input flag suppresses prompts
and Git/GitHub discovery, including `-a`, `-d`, and `-f` without name. These tests
do not claim to instrument arbitrary file reads or platform account APIs.

An initial default-parallel binary test run passed the new parser/help tests but
failed three existing deadline-sensitive author-discovery tests:
`public_contacts_reuse_only_existing_requests_and_preserve_website_profile_alternatives`,
`effective_deadline_stops_a_stalled_gh_without_starting_next_page`, and
`author_cutoff_preserves_profile_and_first_page_and_reaps_stalled_later_page`.
All three passed in the complete serial run without changing discovery code or
loosening test bounds. Parallel-run stability is not established by the serial
result.

## CLI and documentation review

Reviewed captured help and the error family for missing short-option values,
invalid format, unsupported `-v`, and schema-invalid short metadata. Reviewed
actual-terminal help at 40 and 80 columns, parser-error transcripts at both
widths, raw headline colour, and compact short-format success.

The four short/long option labels remain easy to scan, descriptions and choices
wrap cleanly, and help remains plain with no session opening. Missing-value
errors consistently identify the canonical long option; format errors retain
choices and useful recovery guidance. Styled errors colour only the headline.
Error text retains the existing wrapping behaviour rather than introducing a
new width policy. The concise results and absence of extra decoration preserve
the intended one-shot experience.

Read the revised README and agent input-route guidance as a first-time reader:
the mapping, equivalent behaviour, mixing of spellings, and long-only exceptions
are explicit. FOUNDATIONS.md already covers the relevant DX and efficiency
values; no new product belief or glossary term needs to be added.

## Local evidence

The full test log is at
`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/add-init-short-flags-tests.log`.
Terminal evidence is in the sibling `add-init-short-flags-evidence/` directory,
including `short-flags-help-*`, `short-flags-parser-*`, and
`context-excluded-short-*` transcripts. These are local verification evidence,
not build/test inputs or portable repository assets.

## Pull-request integration verification

Before creating the pull request, merged `origin/main` at `4ec5de3` (PR #20,
safe init layer-name suggestions). Resolved overlapping guidance and specification
changes by preserving the newer directory-only suggestion behaviour and adding
the equivalent short spellings, not restoring the older default rules. The
archived delta requirements exactly match their synced main-spec counterparts.

Re-ran `cargo +stable test --locked -- --test-threads=1` on the combined code:
**815 passed, zero failed, three existing ignored tests**. Formatting, strict
validation of both affected main specifications, and diff whitespace checks also
passed. These results supersede the earlier baseline-only run for the PR.

The combined test log is
`/private/var/folders/p9/02qtjw2138dd0jbmmjb0k45r0000gp/T/opencode/add-init-short-flags-pr-tests.log`;
terminal captures are in the sibling `add-init-short-flags-pr-evidence/` directory.
