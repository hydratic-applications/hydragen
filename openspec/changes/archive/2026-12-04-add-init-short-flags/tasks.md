## 1. Add and verify the argument spellings

- [x] 1.1 Add explicit clap short forms `-n`, `-a`, `-d`, and `-f` to the existing init fields in `src/main.rs`, without new fields, preprocessing, dependencies, or changes to help/version defaults.
- [x] 1.2 Add parser tests for all four mappings and mixed spellings; verify missing values, invalid formats, repeated options using both spellings, contact requirements satisfied by `-a`, and rejection outside init preserve clap behaviour.
- [x] 1.3 Update help assertions for the short/long pairs; verify `--author-email`, `--author-url`, and `--non-interactive` remain long-only, root help/version shortcuts work unchanged, and `-v` remains unsupported.

## 2. Verify command and interaction equivalence

- [x] 2.1 Extend init integration tests to compare equivalent long/short output bytes across all five formats, including preserved metadata, omission rules, and generated field order.
- [x] 2.2 Cover `-n` bypassing an invalid directory-name default, schema-invalid short metadata, and `-a` shorthand with equal/conflicting contact flags; verify existing diagnostics and no-write failures.
- [x] 2.3 Extend discovery-route tests and bounded actual-terminal tests to prove every short input flag selects prompt-free, discovery-free execution, including `-a`, `-d`, and `-f` without name; retain child-process cleanup.

## 3. Document and review the increment

- [x] 3.1 Revise the existing README init usage explanation with a compact short-form mention/example, and update AGENTS.md input-route guidance to include equivalent spellings without implying new behaviour.
- [x] 3.2 Using an installed supported Rust toolchain explicitly if needed, run formatting, relevant tests, and the full test suite without changing global toolchain configuration; record any environmental blockers.
- [x] 3.3 Review captured and bounded terminal help/errors at narrow and ordinary widths for clarity, visual appeal, and consistency, not just passing assertions; read revised documentation as a first-time reader.
- [x] 3.4 Record verification in the change, update the pending implementation status in `openspec/design-questions.md` when complete, and confirm no foundations or glossary revision is warranted before archiving.
