## MODIFIED Requirements

### Requirement: Display concise paths without losing source context

CLI diagnostics MUST prefer original supplied or stored reference spelling when
it unambiguously identifies a dependency source. Resolved directory identity MUST
remain separate from reference spelling. Relative sources MUST remain based on
the selected declaring layer manifest's directory, not invocation cwd.

Filesystem paths displayed in an established layer context MUST default to
layer-root-relative spelling, including the selected layer manifest itself.
The established init target MUST serve as init's base. A nested invocation MUST
NOT be treated as the same base. The CLI MUST supply concise base context when
needed to interpret relative paths, using existing observations only.
Paths outside that root MUST retain meaningful base/identity context: use an
unambiguous relative spelling when supported by known native-component facts,
otherwise retain a useful absolute path. Different native volumes/roots,
uncertain alias relationships and real-path recovery MUST NOT be hidden by
forced relativity. Actionable file/field/line locations, conflict identities,
symlink refusal paths and staging/cleanup paths MUST remain identifiable.

Formatting MUST NOT add filesystem/network work, canonicalize paths for display,
rewrite accepted/stored references or answer keys, reinterpret metadata as paths,
blindly reduce paths to basenames, use string-prefix subtraction, or edit opaque
error text to shorten paths. Typed base/path roles and known identity facts MUST
govern shared presentation across commands, not a remove-only shortcut. Before a
layer base is established, diagnostics MUST preserve honest supplied/known
context rather than invent a root.

#### Scenario: Nested invocation uses the declaring directory

- **WHEN** add or remove is invoked in `layer-b/src` and reports a relative-source failure or current layer manifest location
- **THEN** supplied/stored references retain their spelling and `layer.yaml` denotes the file at the layer-b root
- **AND** necessary base context distinguishes that root from the invocation directory without repeating the absolute root for every path
- **AND** lookup, storage and discovery rules remain unchanged

#### Scenario: Aliases and genuine conflicts retain identity

- **WHEN** different spellings or symlink aliases name one resolved directory
- **THEN** presentation does not imply they are distinct identities or change no-op handling
- **AND** a duplicate-existing-declaration diagnostic explains the shared identity without repeating the same resolved path
- **WHEN** a genuine name/source conflict is reported
- **THEN** both relevant references and enough resolved context to distinguish them remain available

#### Scenario: Current and dependency symlinks retain their different policies

- **WHEN** the selected current layer manifest is symlinked
- **THEN** refusal retains its actionable path and regular-file guidance
- **WHEN** a dependency layer manifest is a symlink to a regular file
- **THEN** this presentation change does not introduce a refusal

#### Scenario: Self context and outside paths

- **WHEN** an affected file is the selected root layer manifest or an unambiguously located sibling layer manifest
- **THEN** display defaults to `layer.yaml` or a meaningful spelling such as `../layer-a/layer.yaml`, with necessary base context
- **AND** an absolute stored reference remains unchanged as configuration data

#### Scenario: Relativity cannot safely identify the target

- **WHEN** existing facts do not establish a safe native relative relationship, or recovery needs an absolute real path
- **THEN** the diagnostic retains the necessary absolute path and useful context
- **AND** opaque parser/I/O causes and metadata are not rewritten to look relative

## ADDED Requirements

### Requirement: Limit operation warnings to relevant limitations and consequences

Across current and future CLI commands, warnings MUST explain actual limitations
or consequences of the requested operation, not unrelated pre-existing
configuration findings or incompleteness of an unrequested audit. Required
interpretation, selection, preservation and execution checks MUST still finish
or block under the operation's existing contract. Maintained schema validity,
strict add/init gates and generic strict validation MUST remain unchanged.
Successful operations and silence MUST NOT certify unrelated configuration.
The CLI MUST NOT advertise an unimplemented checking command.

Warning relevance MUST derive from typed operation facts, not English matching,
generic finding counts or the mere presence of preserved data. Discovery warnings
that affect actual file selection and post-create duplicate-check limitations
MUST remain available with established deduplication. Removing optional audit work
MUST NOT bypass schema setup, parse/resource/filesystem safety or required proof.

#### Scenario: Safe removal with unrelated defects

- **WHEN** selected removal can be proved safe but unrelated metadata, legacy groups or own questions are invalid
- **THEN** those values are preserved and do not trigger operation warnings or a claim of whole-document validity
- **AND** required safety failures still block without writes

#### Scenario: Duplicate selection affects the operation

- **WHEN** discovery observes multiple supported layer manifest filenames in a directory actually used by the operation
- **THEN** the CLI retains the once-per-directory warning explaining actual selection and non-merging
- **AND** this relevance rule does not hide a dependent failure

### Requirement: Deliver primary success before relevant post-write warnings

After completed creation/replacement, CLI delivery MUST attempt the established
primary completion write and flush before relevant post-write warnings. Compact
completion MUST retain stdout and native guided completion stderr; warnings and
errors MUST retain stderr, existing style gates and exit semantics. Selection
warnings before dependent use/failure MUST retain their existing timing and
deduplication. All messages MUST share the invocation's first-output state.

Each post-write warning MUST remain independently truthful about completion and
the relevant consequence without a repeated success paragraph or validity claim.
Program-order delivery MUST NOT be described as guaranteed cross-stream receipt.
A returned completion write/flush failure MUST retain the existing fatal
already-created/updated diagnostic and suppress queued routine post-write
warnings. Best-effort warning/error delivery, partial/staged/completed failure
states, no rollback and no terminal reopening MUST remain unchanged.

#### Scenario: Completion and a relevant consequence

- **WHEN** an operation completes and has a relevant post-write warning
- **THEN** completion write/flush is attempted first on its established channel, followed by best-effort stderr warning delivery
- **AND** there is at most one invocation-opening gap and no stream/exit change

#### Scenario: Completion delivery fails

- **WHEN** completion write or flush returns an error after mutation
- **THEN** the operation retains nonzero status and attempts the truthful already-created/updated error
- **AND** queued routine post-write warnings are not delivered and mutation is not rolled back

#### Scenario: Warning delivery or cross-stream observation differs

- **WHEN** completion succeeds but a post-write warning cannot be delivered or independently redirected streams are observed out of order
- **THEN** warning delivery remains best effort without changing completed-write status
- **AND** any received warning remains understandable without relying on prior stdout receipt
