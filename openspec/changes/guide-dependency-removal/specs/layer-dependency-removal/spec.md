## MODIFIED Requirements

### Requirement: Provide a prompt-free batch removal command

The CLI MUST provide `hydragen remove [<layer> ...]`, removing only selected
direct declarations and their associated saved answer groups. Explicit selections
MUST execute without prompts or confirmation. No selections MUST use
`guided-dependency-removal` when interaction is eligible; otherwise they MUST
return a missing-selection usage error before project access.

Remove MUST NOT delete source directories or project/workspace/contribution
files, fetch, render, capture contributions, traverse dependency chains, contact
a registry, mutate Git, or generate a lockfile.

Global `--non-interactive` MUST work before or after remove. Help and parser
failures MUST precede current-directory resolution, schema preparation, layer
discovery/loading, and mutation. Explicit argument verification failures MUST NOT
fall back to guided selection.

#### Scenario: Remove several dependencies without interaction

- **WHEN** valid selections are supplied in a terminal or automation
- **THEN** removal prepares one batch update without questions or an introduction
- **AND** leaves source directories, content, contributions, workspace state, and Git unchanged

#### Scenario: Missing arguments do not inspect project state in automation

- **WHEN** remove has no selections and shared interaction eligibility is disabled
- **THEN** it reports the shared usage failure on stderr with status 2
- **AND** no current-directory resolution, schema preparation, discovery, or write occurs

#### Scenario: Missing arguments permit eligible guided selection

- **WHEN** remove has no selections and the shared interaction gate permits questions
- **THEN** it follows the guided dependency-removal requirements rather than returning the missing-selection error

### Requirement: Integrate help and feedback with the shared CLI experience

Root help MUST list remove beside init and add. `remove -h` and `remove --help`
MUST follow shared width-aware help presentation, next-line argument descriptions,
single/batch examples, and concise selection, cleanup and scope explanations.
Help MUST show optional positional selections and explain both guided bare use and
required explicit selections in automation. It MUST explain exact stored-path
matching, whole-batch unknown failure, source-independent exact/guided selection,
source-dependent name lookup, automatic answer deletion and no content deletion.
It MUST exit zero on stdout before project access. Eligible terminals MUST share
help styling, including trusted usage/example presentation; CI, redirection and
explicit colour controls MUST preserve readable plain help. Automatic help
commands MUST remain disabled.

One effective removal MUST report `Removed <dependency> from <destination>.`.
Multiple removals MUST report `Removed layers from <destination>.` followed by
a `Removed (N):` list. Explicit requests MUST retain first-request order and known
names when name lookup established them, otherwise stored references. Guided
results MUST retain declaration order and stored references without source reads.
Explicit completion MUST occur once on stdout without a guided frame or operation
introduction; guided completion MUST occur once in the stderr session without a
duplicate stdout result. All successful writes MUST use shared success
presentation when eligible and equivalent plain wording otherwise. The empty-list
outcome MUST follow guided-dependency-removal's informational no-op policy.

Warnings/errors MUST go to stderr. No banner MUST appear. All output paths MUST
share one invocation first-output state: one initial blank line when all standard
streams are terminals and CI is disabled, independent of colour; no added gap
for redirected/CI output. The first actual output's channel MUST own the gap and
subsequent warnings, sessions or reporting failures MUST NOT repeat it.

Errors MUST follow `docs/cli-diagnostics.md`: typed facts, shared composition,
trusted command usage/help, relevant cause/recovery, escaped display data and
truthful mutation state. Ineligible missing-selection invocations MUST say
`Remove requires at least one layer.` and explain supplying selections or using
an eligible interactive terminal. Unknown explicit selections MUST identify the
argument and accepted forms. Returned completion write/flush failures after
replacement MUST retain nonzero status and already-updated state without rollback.
Existing terminal/CI/colour controls MUST apply.

#### Scenario: Help is reviewed at normal and narrow widths

- **WHEN** root and remove help are captured and viewed at established review widths
- **THEN** prose and examples remain useful, both removal routes and answer cleanup are explained, and no project access occurs

#### Scenario: Terminal opening is shared across messages and streams

- **WHEN** warnings precede an explicit outcome or guided session, or delivery fails
- **THEN** only the first actual output attempts the opening gap under existing terminal gates

#### Scenario: Deduplicated named single result

- **WHEN** several explicit arguments select only `rules` in destination `app`
- **THEN** the result is `Removed rules from app.` without repeated names or batch groups

#### Scenario: Exact path result needs no source name

- **WHEN** only stored `../rules-source` is selected explicitly or through the picker in destination `app`
- **THEN** the result is `Removed ../rules-source from app.` on the route's completion stream
- **AND** no source is read merely for feedback

#### Scenario: Automation and styled explicit results agree

- **WHEN** the same explicit batch succeeds in CI, redirected output, colour-disabled or eligible styled terminals
- **THEN** wording, ordering, streams and success agree while decoration follows the shared gates

#### Scenario: Completion delivery fails after replacement

- **WHEN** explicit or guided completion returns a write/flush error after replacement
- **THEN** the CLI reports already-updated state with nonzero status, not cancellation or no change
