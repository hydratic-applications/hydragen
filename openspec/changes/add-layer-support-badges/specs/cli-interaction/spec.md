## ADDED Requirements

### Requirement: Eligible guided badge consent preserves existing init routes

Guided init SHALL offer `Install the Hydragen badge in your README?` only at a
confirmed Git root with safe unambiguous GitHub.com origin. Use native cliclack
yes/no, initially No, after Description and before the final format selector,
with concise README/check-workflow footprint guidance.

No Git/origin, unsupported host including GitLab/Azure/Enterprise, or unsafe/
ambiguous origin SHALL omit the offer. Any init input flag, CI, disabled
interaction, or redirected standard stream SHALL disable badge prompts,
preparation, and installation. No new init badge flag is introduced.
Declining SHALL start no badge network work and continue normal init.

#### Scenario: Declined or flag-only init

- **WHEN** badge consent is declined or init uses its flag-only/unattended route
- **THEN** ordinary init metadata, format, discovery boundaries, and writes remain
- **AND** no badge lookup, README edit, or checker/enforcement setup occurs

#### Scenario: Accept consent before format

- **WHEN** an eligible guided author accepts badge setup
- **THEN** consented read-only preparation may overlap the final format prompt
- **AND** the actual mode/files are explained once ready without delaying earlier input

### Requirement: Native loading feedback only for actual waits

Preparation SHALL have reviewed finite process/request/byte/time limits independent
of author lookup, targeting at most five seconds of visible discovery waiting.
Use native cliclack indicators on stderr during actual waits, preserve cancellation,
clear feedback before prompts/diagnostics, and never render behind another input.
Ready results SHALL add no artificial delay.

Unknown visibility SHALL remain unknown: optional init skips with recovery while
explicit installation errors. Timeouts SHALL stop unneeded work and clean up
owned children; no retry loop, login, account switch, or permission expansion is
permitted. Resource limits and cleanup are implementation evidence obligations.

#### Scenario: Metadata arrives during format input

- **WHEN** preparation completes while the format selector is active
- **THEN** workers neither render nor consume terminal input
- **AND** no spinner is added for an already-ready result

#### Scenario: Actual wait expires

- **WHEN** preparation cannot finish within its finite bounds
- **THEN** the native indicator is cleared and work cleaned up
- **AND** the correct optional skip/explicit error is reported without guessed visibility

### Requirement: Quiet explicit intent and repeat behaviour

Explicit installation SHALL not repeat init's badge opt-in. Initial interactive
stored-text setup MAY offer default-No remote enforcement with its separate
scope explained; complete plain repeats SHALL not re-offer it or upgrade pins.
Install-only `--require-check` supplies remote intent, not force or blanket
noninteractive execution. Shared unattended rules still apply to local choices.
Refresh/check SHALL remain prompt-free.

#### Scenario: Complete repeated installation

- **WHEN** local setup is complete and no explicit enforcement request exists
- **THEN** it receives compact informational feedback without another guided session
- **AND** no remote enforcement health claim or settings change occurs

### Requirement: Quiet manual handoff with non-blocking verification

For uncertain README insertion, the CLI SHALL avoid filename/title/placement
menus and provide the agreed explicit best-effort attempt or manual handoff.
After managed writes, show insertion intent and selectable snippet, offer
clipboard copy explicitly, then accept Enter to check the manually edited README.
It SHALL never copy automatically or make clipboard availability mandatory.

On non-detection, warn briefly and allow another copy/edit/check or continuation.
Accepted omission SHALL produce unverified—not completed insertion—feedback,
including the effect on the installed checker. Ctrl-C SHALL remain cancellation,
with actual post-write state, rather than implicit skip.

#### Scenario: User continues after non-detection

- **WHEN** the user chooses to proceed without detected insertion
- **THEN** otherwise valid setup may succeed with an explicit warning
- **AND** it does not trap the user or claim the badge/check is already correct

### Requirement: Consistent task-first help and accurate outcomes

Nested task help and parser errors SHALL use the shared graph, full command
paths, opening separation, styling/width controls, streams, and no-operational
dispatch policy. Explain install versus refresh versus check, local/remote scope,
`--require-check` omission/repeats, and the absence of `--refresh-only`.

Intent messages SHALL not claim completed work. Completion SHALL distinguish
local no-op/change, README-unverified, enforcement configured/execution-pending,
and partial/uncertain failures. Init SHALL keep one existing stderr completion;
guided explicit decisions SHALL complete on stderr; unguided results on stdout.
No duplicate success, product banner, or false no-files-changed cancellation is allowed.

#### Scenario: Wrong task option

- **WHEN** `repo check badge --require-check` is supplied
- **THEN** the shared parser diagnostic points to the valid command/option scope
- **AND** no project, Git, schema, or API work occurs

#### Scenario: Enforcement configured before first run

- **WHEN** immediate rule creation succeeds but execution is not observed
- **THEN** feedback distinguishes configured enforcement from runtime verification
- **AND** it does not add an unrequested bootstrap-run prerequisite
