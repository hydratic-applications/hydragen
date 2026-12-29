## MODIFIED Requirements

### Requirement: Report actual additions separately from pre-existing dependencies

Successful add MUST exit zero and report its result once: on stdout for unguided
execution, or through the native guided session on stderr without duplicate
stdout completion. Completion MUST follow successful persistence when a write is
needed. It MUST distinguish semantic reference/answer changes from actual
destination write state.

When at least one reference is newly added, completion MUST use the established
dependency result, whether or not new answers were also saved. Exactly one
effective requested dependency MUST use `Added <dependency> to <destination>.`
For multiple effective requested dependencies, completion MUST retain the
destination headline and separate nonempty counted `Added` and `Already present`
groups. Layout MUST use verified deduplicated requested names, not raw argument
count or unrequested existing declarations. Each reference outcome group MUST
preserve first-appearance request order. A repeated new source MUST remain only
under `Added`; `Already present` MUST mean present before this invocation.

When answers are inserted without any new references, completion MUST use one
sentence, `Saved answers for <dependency names> to <destination>.` Names MUST
include only layers receiving new answers, once each in verified request order,
joined with comma-space. One receiving layer MUST use the single-name sentence
even if multiple layers were requested. This answer-only result MUST NOT append
reference outcome lists.

Completion MUST NOT include a separate `Answers saved` heading, answer-saving
counts or groups, or answer payloads. Added results MUST NOT append an additional
answer-saving sentence. These rules MUST apply equally to guided collection,
inline/file `--answers`, and other unguided execution; they MUST NOT change
combined reference/answer persistence or validation.

With neither new references nor new answers, an actual canonical-byte update MUST
report `Formatted layer manifest for <destination>.` without claiming a
dependency/answer addition or a no-op. Only unchanged canonical repeats MUST
report no changes needed: one effective requested dependency MUST use
`No changes needed: <dependency> is already a dependency of <destination>.`;
multiple effective requests MUST retain the existing no-change headline and
counted `Already present` group. Optional omissions/skips MUST NOT count as saved
answers or semantic updates.

Reference additions, answer insertions, and formatting-only updates MUST use
green-check success styling where eligible. True canonical no-ops MUST use shared
blue informational styling with no automatic `Info:` prefix. Sentence-form layer
names MUST retain consistent bold emphasis in the status colour. Group labels,
counts, and supporting content MUST retain their established hierarchy. Plain
output MUST preserve meaning without ANSI or status icons. Shared CI, terminal,
redirection, colour-disable, and invocation-opening rules MUST remain unchanged;
`--non-interactive` MUST control questions independently of styling.

Completion MUST omit the layer manifest path by default and MUST NOT introduce a
banner, per-source success messages, or an extra session. Only actual eligible
missing-answer collection MUST establish a guided session; questionless, fully
answered, and all `--answers` executions MUST retain compact execution. Sentence
results MUST end with one newline on unguided delivery, without extra groups or
blank lines. Warnings/errors MUST remain on stderr. Returned completion
write/flush failures MUST retain the actual updated/unchanged state and existing
nonzero handling, not claim no files changed after a completed replacement.

#### Scenario: Guided single addition with a new answer

- **WHEN** add collects `button_variant: primary` for new `layer-a` and successfully saves its reference and answer in `layer-b`
- **THEN** the guided outro reports `Added layer-a to layer-b.` once on stderr with eligible success styling
- **AND** no `Answers saved` block, answer count, answer payload recap, or stdout completion follows it
- **AND** the reference and answer are both persisted

#### Scenario: Prompt-free single addition with answers

- **WHEN** one dependency and its new answers are saved using inline or file `--answers`
- **THEN** stdout contains `Added <dependency> to <destination>.` followed by one newline, with no additional answer summary or prompt frame
- **AND** saved data matches the validated input

#### Scenario: One dependency is added without new answers

- **WHEN** one effective requested dependency is added without inserting answers
- **THEN** completion retains the same single added-result sentence without a one-item group or count

#### Scenario: Repeated arguments identify one new dependency

- **WHEN** repeated or alias arguments identify the same new named dependency
- **THEN** completion uses the single added-result sentence and does not classify a repeated new argument as already present

#### Scenario: Mixed additions and harmless repeats with new answers

- **WHEN** two requested dependencies are new and one was already declared, and new answers are saved for any of them
- **THEN** completion retains the destination headline, `Added (2)` and `Already present (1)` groups in their established order
- **AND** it omits answer-saving groups and sentences, payloads, the layer manifest path, and unrequested dependencies
- **AND** the entire validated reference/answer update is persisted before success

#### Scenario: One answer-only update is a successful change

- **WHEN** `layer-a` is already present and missing answers are saved without a new reference in `layer-b`
- **THEN** completion reports `Saved answers for layer-a to layer-b.` with eligible green success styling
- **AND** it does not report no changes or append an already-present list

#### Scenario: Several layers receive answers without new references

- **WHEN** existing dependencies are requested as tooling, rules, tooling and both distinct layers receive new answers in app
- **THEN** completion reports `Saved answers for tooling, rules to app.`
- **AND** it includes neither counts nor `Already present` / `Answers saved` groups
- **AND** it does not expose answer values

#### Scenario: Only a subset of a repeated batch receives answers

- **WHEN** several existing dependencies are requested and only rules receives new answers
- **THEN** completion reports `Saved answers for rules to <destination>.`
- **AND** fully answered layers and layers whose optionals were only skipped are absent from that sentence

#### Scenario: One dependency was already present without a write

- **WHEN** all supplied references identify one already-present dependency and valid saved values produce an identical canonical candidate
- **THEN** completion retains the single no-changes-needed sentence and eligible blue informational styling
- **AND** it does not stage or replace the layer manifest

#### Scenario: Only one multi-result reference group is populated

- **WHEN** several effective requested dependencies are all new, or all are already present with identical canonical bytes and no new answers
- **THEN** completion retains only the relevant nonempty counted reference group
- **AND** additions use success styling while a true no-op uses informational styling

#### Scenario: Semantic repeat formats the destination

- **WHEN** references and answers are unchanged but canonical formatting updates destination bytes
- **THEN** completion reports `Formatted layer manifest for <destination>.` with eligible green success styling
- **AND** it claims neither new answers/dependencies nor no changes

#### Scenario: Optional questions are skipped

- **WHEN** guided collection only skips optional questions and adds no references or answers
- **THEN** its single stderr completion reports formatting success if bytes changed, otherwise the canonical no-op result
- **AND** it saves no skip marker or otherwise unnecessary empty answer group

#### Scenario: Plain automation output preserves meaning

- **WHEN** add runs with CI enabled or any redirected standard stream and has sufficient valid input
- **THEN** the appropriate added, answer-only, formatting-only, or no-op result appears on stdout without ANSI or decorative status icons
- **AND** warnings/errors remain on stderr and successful operations exit zero

#### Scenario: Unrequested declarations do not affect completion

- **WHEN** the current layer has unrelated existing dependencies
- **THEN** those declarations neither appear in completion nor affect single/grouped layout selection

#### Scenario: Reporting fails after replacement

- **WHEN** a reference/answer or formatting replacement succeeds but the established completion write/flush path returns an error
- **THEN** add retains nonzero failure handling and attempts a diagnostic stating that the layer manifest was already updated
- **AND** it does not claim cancellation or no files changed
