## MODIFIED Requirements

### Requirement: Document the generic explicit-answer alternative in add help

Clap add help MUST describe the long-only `--answers <VALUE>` option as an inline
strict-JSON object or file path selecting entirely prompt-free execution. For
one effective requested layer it MUST explain that either a direct question/value
object or a layer-name-grouped object is accepted. For multiple effective
requested layers it MUST explain that layer-name grouping is required, using
verified layer names rather than path basenames.

Help MUST show a direct single-layer example, note that the existing grouped
form remains valid, and show a grouped multi-layer example. It MUST explain that
answer files follow the same layout rules, preserve copyable shell quoting and
deliberate continuations, and keep concise input descriptions with detailed
rules in the relevant section. The focused question/answer reference MUST
document grouped precedence and the explicit wrapper for question/layer-name
collisions.

Help MUST explain leading-`{` detection and the `./` escape for literal
brace-prefixed paths, without introducing `--answers-json` or automatic
parse-to-file fallback. Help MUST keep required source arguments, global
`--non-interactive`, existing source-path semantics, and the shared help
presentation policy. It MUST NOT imply per-question flags, answer-file fallback
questions, automatic defaults, rendering, or registry support. The option MUST
remain scoped to add, not init or root.

#### Scenario: Discover the automation route

- **WHEN** add help is requested
- **THEN** it shows the shared inline-or-file option and explains its prompt-free behaviour alongside required sources
- **AND** it reads no file, prepares no schemas, and preserves successful stdout help under the shared plain/styled policy

#### Scenario: An option missing its value is a parser failure

- **WHEN** `--answers` has no value or is supplied to init rather than add
- **THEN** clap reports the corresponding usage error through shared presentation before operational dispatch
- **AND** no file reads, prompts, or writes occur

#### Scenario: Choose the least redundant supported answer form

- **WHEN** a developer reads add help after this follow-up is implemented
- **THEN** the single-layer example shows `{"variant":"primary"}`, explains that `{"ui":{"variant":"primary"}}` remains valid for layer ui, and distinguishes grouped batch input
- **AND** the reference explains the verified-request count, identical file rules, and collision escape without claiming flattened stored answers
