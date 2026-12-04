## 1. Confirm policy and establish regressions

- [x] 1.1 Review the conservative transformation and shared flag-only default policy with the user; include the approved limited Latin accent removal and consistent composed/decomposed spellings, leaving broader transliteration out of scope.
- [x] 1.2 Add failing regression cases for `HT001`, separator conversion, preserved digits, Latin accent removal, canonical-equivalence pairs, unsupported/standalone-mark fallback, explicit-value preservation, and cause-specific name feedback.

## 2. Derive optional suggestions and preserve both input routes

- [x] 2.1 Replace the fatal directory-default helper with explicit optional suggestion derivation, distinguishing content rejection from schema setup failure and validating complete candidates through the maintained schema.
- [x] 2.2 Select a maintained Unicode-normalisation implementation for limited Latin accent removal rather than an ad hoc replacement table; verify minimum Rust support and cost, and implement equivalent handling of composed/decomposed spellings without broad transliteration or partial-name salvage.
- [x] 2.3 Thread the optional default through guided Name input; offer the actual validated default or require an empty Name with inline retry, without warnings solely for missing suggestions.
- [x] 2.4 Start author preparation once after target/schema checks and suggestion derivation even when the suggestion is absent; retain existing bounds, prompt responsiveness, cancellation and cleanup.
- [x] 2.5 Reuse the candidate for omitted flag-only names; give specific `--name` recovery when absent without prompts or discovery, and bypass derivation for explicit names.

## 3. Explain applicable validation causes

- [x] 3.1 Extend approved schema-backed diagnostic facts to explain recognised actual name failures without a second acceptance grammar, English-message parsing or stale policy assumptions.
- [x] 3.2 Adapt shared flag-only and guided feedback to use the relevant causes, field/flag context and safe candidate display without full rule dumps or misleading absolute-path-as-name wording.
- [x] 3.3 Cover uppercase-only, spaces-only, other syntax/prefix/length failures, multiple causes, controls, unknown policy and internal schema failure; demonstrate unchanged content acceptance and truthful write state.

## 4. Align product guidance and specifications

- [x] 4.1 Refine the existing DX value and everyday-development scenario in FOUNDATIONS.md with helpful non-blocking suggestions, the concrete `HT001` and `café` examples, and CLI-wide diagnostic relevance; preserve all eight values.
- [x] 4.2 Replace contradictory unchanged-default/early-failure rules in AGENTS.md, including author preparation prerequisites, and extend the diagnostic relevance checklist in AGENTS.md and docs/cli-diagnostics.md.
- [x] 4.3 Revise existing README/help guidance concisely, documenting transformed defaults, absent-suggestion behaviour and automation without adding an exhaustive conversion tutorial.
- [x] 4.4 Sync approved delta requirements into maintained specifications without dropping unrelated scenarios; update openspec/design-questions.md with the implemented decision link and leave archived artifacts unchanged.
- [x] 4.5 Review revised documentation as a first-time reader; confirm that names, suggestions, explicit input, directory paths and fallback behaviour are understandable without prior discussion. Check whether any glossary clarification is actually needed.

## 5. Verify functionality and experience

- [x] 5.1 Run captured-output and bounded actual-terminal tests for suggested/unsuggested Name, empty retry, override, cancellation, all formats, required preflight failures, colour-disabled/basic terminals and narrow widths.
- [x] 5.2 Verify flag-only, CI and each redirected-stream route never prompts or discovers authors; explicit values are not normalised and no layer manifest is written before complete valid input.
- [x] 5.3 Recheck author timing and cleanup while Name has no default and receives retries; preserve existing deadlines and no competing prompt/spinner output.
- [x] 5.4 Review representative error families together for relevance, truthful causes, useful context, beauty, enjoyment, functionality and ease of use rather than approving snapshots alone.
- [x] 5.5 Run strict OpenSpec validation, Rust tests, formatting, strict all-target lint and applicable policy tests; record toolchain/environment, results and evidence limitations before proposing merge.
