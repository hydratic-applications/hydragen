## 1. Explicit-input interpretation

- [ ] 1.1 Confirm the implemented collection baseline and its pending specifications; keep this follow-up distinct from the help-only implementation and preserve existing grouped APIs where practical.
- [ ] 1.2 Separate strict inline/file JSON decoding and origin capture from plan-dependent layout binding, without changing leading-brace routing, native path spelling, file bases, duplicate-key rejection, or read-only input handling.
- [ ] 1.3 Bind both accepted layouts using verified deduplicated explicit requests: permit direct question/value input for one recipient, preserve grouped precedence whenever its exact layer key is present, and require grouping for multiple recipients without validation fallback.
- [ ] 1.4 Validate direct input through maintained answer-group definitions and normalize into the existing grouped representation; reuse frozen source validators, required/optional policy, resource limits, saved conflicts, completeness, and final-plan checks.
- [ ] 1.5 Carry typed layout provenance into diagnostics so direct pointers refer to actual root question keys, grouped pointers retain their real layer prefix, and saved-answer locations remain unchanged.

## 2. Regression and safety coverage

- [ ] 2.1 Cover inline/file equivalence for direct and grouped single-layer input, all supported answer value types, empty objects, repeated source arguments, and existing unrequested dependencies. Verify unchanged grouped persistence in all representable destination formats.
- [ ] 2.2 Cover grouped multi-layer input and rejection of ungrouped batches, including existing requested dependencies, questionless sources, missing required values, unknown layer/question keys, and no guessed recipient.
- [ ] 2.3 Cover exact-name precedence, malformed grouped input, mixed-looking keys, layer/question-name collisions, literal nested data, and a declared question named answers; prove that failed interpretations are never retried.
- [ ] 2.4 Cover actual-input JSON pointers and escaping, file versus inline attribution, strict/duplicate-key failures, schema/presence/resource failures, saved-answer conflicts, and unchanged no-prompt/no-stage/no-write guarantees in terminal and unattended execution.

## 3. Help, guidance, and verification

- [ ] 3.1 Update add help and executable examples only after parsing supports both forms: show direct single-layer input, retained grouped input, grouped batches, and identical file rules while preserving current help styling and native wrapping.
- [ ] 3.2 Update docs/layer-questions.md, focused README examples, and AGENTS.md explicit-answer rules; explain verified-request counting, grouped precedence/collision escape, unchanged persistence, and local path/privacy/safety rules. Review from a first-time reader's perspective and avoid new glossary synonyms.
- [ ] 3.3 Run formatting, focused inline/file/plan/diagnostic/persistence/terminal tests and the full regression suite using required heavy-job admission. Record verification outcomes and limitations; mark the proposed shared decision implemented only after success.
- [ ] 3.4 Synchronize the implemented collection baseline before synchronizing or archiving this follow-up's modified requirements; validate the complete change without altering historical artifacts or the separate help change's scope.
