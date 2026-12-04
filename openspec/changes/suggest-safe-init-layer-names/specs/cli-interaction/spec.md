## MODIFIED Requirements

### Requirement: Select an interaction mode without blocking automation

The CLI MUST accept global `--non-interactive` before or after the subcommand.
For init, it MUST select flag-only input whenever any of `--name`, `--author`,
`--author-email`, `--author-url`, `--description`, or `--format` is explicitly
supplied, regardless of terminal/CI state or value validity. Otherwise, init MUST
enable guided input only when all three standard streams are terminals, the
explicit non-interactive flag is absent, and CI is disabled. A non-empty `CI`
other than `0` or `false`, compared without case sensitivity, MUST disable
interaction; unset, empty, `0`, and `false` MUST NOT disable it by themselves.

When interaction is disabled, the CLI MUST NOT prompt, read answers from standard
input, or open another terminal. Init MUST use supplied flags and documented
defaults: omitted layer name uses the validated directory-name suggestion under
the layer-initialization specification or fails with specific `--name` recovery
when unavailable; omitted author and description stay absent; omitted author
contacts stay absent unless supplied explicitly through shorthand or contact flags;
omitted format is YAML (`layer.yaml`). Contact flags without `--author` MUST fail
usage validation, not trigger a default author or a question. The inferred format
MUST NOT count as an input flag. Prompt eligibility MUST remain separate from
compact status styling and colour preferences.

The initial add command MUST require source arguments and remain prompt-free in
every environment. Missing arguments MUST be a clap usage failure, not a guided
flow. `--non-interactive` MUST remain accepted without changing add's required
arguments or disabling otherwise eligible compact status styling.

#### Scenario: Default terminal interaction

- **WHEN** init runs without input flags, with all three standard streams attached to terminals, no `--non-interactive` flag, and CI mode disabled
- **THEN** it enables guided input, including the final format selector

#### Scenario: Metadata flags select flag-only input

- **WHEN** init receives `--name` in an otherwise eligible interactive terminal, with or without optional input flags
- **THEN** it uses only supplied flags and documented defaults without prompts or guided-session presentation
- **AND** omitted optional metadata fields remain absent from the layer manifest
- **AND** eligible compact status styling does not turn it into a guided session

#### Scenario: Optional metadata flags without a name override

- **WHEN** init receives author or description flags without layer name, even in an eligible interactive terminal
- **THEN** it uses the validated directory-name suggestion and supplied metadata, or fails with specific `--name` recovery when no suggestion exists
- **AND** it does not ask for name, other metadata, or format

#### Scenario: Format alone selects flag-only input

- **WHEN** init receives `--format jsonc` without metadata flags in an otherwise eligible interactive terminal
- **THEN** it uses the validated directory-name suggestion, omits author and description, and creates `layer.jsonc` if other conditions are satisfied
- **AND** it asks no questions and uses no guided-session presentation

#### Scenario: Explicitly disable interaction in a terminal

- **WHEN** `--non-interactive` is supplied before or after `init`, even with terminal streams
- **THEN** init does not prompt and uses supplied flags, the directory-name suggestion, and the YAML format default when omitted
- **AND** omitted author and description remain absent
- **AND** the flag does not independently disable eligible compact terminal styling

#### Scenario: A standard stream is redirected or closed

- **WHEN** any of standard input, output, or error is not a terminal
- **THEN** init does not prompt or attempt to read answers from another terminal

#### Scenario: CI has a terminal

- **WHEN** init runs without input flags, CI mode is enabled, including by `CI=1` or `CI=true`, and all standard streams are terminals
- **THEN** init still runs non-interactively
- **AND** it uses the directory-name suggestion and YAML default without asking questions

#### Scenario: CI is explicitly disabled

- **WHEN** `CI` is unset, empty, `0`, or `false` in any letter case
- **THEN** that value alone does not prevent otherwise eligible terminal interaction

#### Scenario: Add never asks for missing sources

- **WHEN** add runs without source arguments in an interactive terminal or automation
- **THEN** clap reports the missing arguments without prompts, layer manifest discovery, or file changes

#### Scenario: Add accepts the global interaction control

- **WHEN** valid local-source arguments are supplied with `--non-interactive` before or after add
- **THEN** add remains argument-only
- **AND** compact status styling follows the shared presentation policy independently

#### Scenario: Contact flags never start guided discovery

- **WHEN** either contact flag is supplied, with or without its required author flag
- **THEN** the invocation never starts guided input, project/identity discovery, Git/gh probes, workers, or network requests
- **AND** missing required author is a usage error rather than an interactive completion

### Requirement: Collect metadata through a guided cliclack session

Guided init MUST use cliclack to collect Name, Author, unresolved Author email,
unresolved Author URL, Description, and Layer manifest format in that order,
without input flags. Init MUST NOT combine input flags and prompt answers within
one invocation or require a final confirmation. Skipping Author MUST bypass both
contact steps. A contact supplied through recognised explicit Author shorthand
MUST skip its later prompt; no representation-choice question MUST be added.

Before the first prompt, the session MUST explain once that Enter accepts the
current selection/default or skips empty optional text. Optional metadata prompts
MUST be labelled as optional. Author, contact, and Description text inputs MUST
start empty, without helper value placeholders, discovered defaults, or editable
prefilling. The Name prompt's placeholder MUST represent its actual default value
when one exists; without a suggestion, Name MUST start empty and required without
a fabricated default or helper value.

After any bounded preparation wait and indicator cleanup, if the frozen snapshot
contains at least one distinct name, the Author step MUST use a native cliclack
single-choice selector. It MUST list every grouped name with its source hint,
then `Enter another author`, then `Skip`. Groups MUST be ordered by explicit
project attribution, corroborated repository organisation, developer identity,
then other memberships under the contextual-ranking requirement. The first group
with a project declaration, corroborated repository context, or developer-identity
source MUST be initially selected. If only uncorroborated membership groups exist,
`Enter another author` MUST be initially selected instead. Enter MUST accept the
current selection. Choosing a name MUST set the author object's name and retain
that selected group's contact evidence without opening another Author prompt.
Multiple author names MUST NOT be selected or combined. Long lists MUST remain
navigable without discarding names.

Choosing `Skip` MUST omit author and proceed directly to Description, without
opening a text input or asking for confirmation. Choosing `Enter another author`
MUST open the same empty optional Author text prompt used when discovery finds
no names. An empty answer there MUST also omit author and proceed to Description,
without restoring any discovered name or returning to the selector. If discovery
finds no names, init MUST bypass the Author selector entirely and open that shared
text prompt directly. Non-empty explicit text MUST use the shared shorthand/literal
name interpreter and MUST NOT infer suggestions by matching its name back to
discovered groups. Action identity MUST be separate from candidate name text.
Omission MUST NOT depend on special input tokens or undocumented key combinations.

Before prompts or author preparation, init MUST derive an optional directory-name
suggestion under the layer-initialization specification. A present suggestion MUST
satisfy the maintained schema; absence MUST NOT prevent guided setup. Internal
schema setup and existing target safety failures MUST still stop before prompts
or discovery. An explicit `--name` MUST bypass suggestion derivation and select
flag-only execution rather than author discovery.

The Name prompt MUST display an available schema-valid suggestion as its default
and accept it when the user presses Enter without text. Without a suggestion,
empty submission MUST receive required-Name feedback and remain at Name. A typed
name MUST override any default and satisfy the same schema definition without
silent conversion. Any schema-invalid typed name, including a whitespace-only
answer, MUST receive cause-specific inline correction feedback and another
opportunity to answer. Literal author names and description MUST remain arbitrary
non-blank strings, including Unicode and surrounding whitespace, not subject to
layer-name syntax. Author and description MUST be optional independently. An empty
text answer MUST skip the optional field, while a non-empty whitespace-only answer
MUST be rejected with inline feedback. Accepted component values MUST be preserved,
apart from recognised shorthand syntax removal; skipped fields MUST be absent
rather than empty strings or `null`. The completed Author step MUST show the
accepted name for a selected option or literal input, or the accepted explicit
shorthand when it supplied contacts, never source hints or action labels.
After an optional field is skipped through an empty answer or selector Skip,
its completed prompt MUST show a dimmed, italic `Skipped` indicator rather than a
blank answer. This is presentation only: it MUST NOT become a default or stored
value, appear before submission, or mark accepted values, cancellation, or format
choices as skips. Bypassed contact prompts MUST NOT add synthetic completed rows.

The final `Layer manifest format` question MUST be a selector with choices labelled
by the extensions `yaml`, `yml`, `toml`, `json`, and `jsonc`, without a leading dot or
`layer.` prefix, in priority order. `yaml` MUST be initially selected and accepted
by Enter. The completed prompt MUST also show the extension alone.
The selector MUST NOT allow arbitrary filenames or rename the fixed basename.
Format MUST be kept separate from metadata. No file MUST be created until all
guided answers, including format, are complete.

Guided validation feedback MUST identify the current field and explain how to
correct the answer in prompt terms, without referring to metadata flags. For an
optional field, it MUST also explain that clearing the field and pressing Enter
skips it. Guided and flag-only input MUST use the same metadata validation rules;
adapting the message MUST NOT change validation or stored values. Flag-only
validation diagnostics MUST continue to identify the relevant flag without
starting prompts. The meaning of guided feedback MUST remain clear without colour.

Prompt-specific wording MUST be derived from structured schema failures, not a
second validity check or matching human-readable validator messages. Known
non-blank failures MUST receive non-blank correction guidance; other schema rule
failures MUST retain accurate field/path and applicable rule information, including
captured author components. Known name failures MUST explain applicable causes
without dumping unrelated naming rules. Internal schema setup failures MUST stop
init before prompts or writes, without asking the user to retry valid metadata
or mislabelling them as invalid answers.

#### Scenario: Initialise through prompts

- **WHEN** an eligible terminal user runs `hydragen init` without input flags
- **THEN** cliclack asks Name, Author, unresolved Author email, unresolved Author URL, Description, and Layer manifest format in order
- **AND** only after valid answers, optional skips, and a format choice does init create the layer manifest

#### Scenario: Skip optional fields

- **WHEN** the user answers Name with a valid name and submits empty optional text or chooses selector Skip
- **THEN** that field is omitted and its completed prompt shows `Skipped`
- **AND** author omission bypasses both contact steps without preventing description, and contact omission affects only that contact

#### Scenario: Accept or override the directory-name default

- **WHEN** the directory supplies a valid suggestion such as `ht001` for `HT001`
- **THEN** Name shows that suggestion as its default and Enter without text accepts it
- **AND** typing a valid name uses that exact answer instead
- **AND** parent-path text is not part of the default

#### Scenario: One discovered name still offers visible alternatives

- **WHEN** exactly one distinct name eligible for initial selection is found and no other distinct names are found
- **THEN** the selector offers that name, Enter another author, and Skip
- **AND** the discovered name is initially selected

#### Scenario: Unusable directory suggestion does not block guided setup

- **WHEN** guided init passes target and schema checks but the directory supplies no usable suggestion
- **THEN** init opens an empty required Name prompt without a warning, fabricated default, or `--name` error
- **AND** author preparation starts once and continues while Name is answered or retried
- **AND** empty submission remains at Name with required-field feedback and no write

#### Scenario: Reject an invalid guided name without changing it

- **WHEN** the developer types a layer name such as `Shared-Config` or `café`, whether or not a default exists
- **THEN** schema-derived inline feedback explains the applicable correction to Name without referring to flags
- **AND** the answer remains editable rather than silently converted, no file is written, and author preparation is not restarted
- **AND** uppercase-only feedback omits unrelated naming rules

#### Scenario: Preserve arbitrary accepted author and description

- **WHEN** literal author name or description contains Unicode, uppercase, or surrounding whitespace and satisfies its non-blank schema definition alongside a valid layer name
- **THEN** the accepted component is preserved unchanged rather than subjected to layer-name restrictions
- **AND** discovery normalization does not transform explicit author or description input

#### Scenario: Accept the initially selected author

- **WHEN** the user presses Enter on the initially selected author name
- **THEN** that name becomes the author object's name and the completed step shows the accepted name rather than `Skipped`
- **AND** the next prompt is Author email, using only the selected group's evidence

#### Scenario: Choose a different discovered name

- **WHEN** several distinct names are listed and the user chooses a non-initial name
- **THEN** only the selected name becomes the author object's name and the next prompt is Author email
- **AND** neither source hints nor other groups' names or contacts are stored or offered as its metadata

#### Scenario: Skip directly from the selector

- **WHEN** the user chooses Skip in the Author selector
- **THEN** author is omitted, the completed step shows `Skipped`, and the next prompt is Description
- **AND** no author text input, contact step, or confirmation is shown

#### Scenario: Enter another author through the shared text prompt

- **WHEN** the user chooses Enter another author and types `Example team` into the next prompt
- **THEN** the shared empty optional Author input collects that literal name
- **AND** empty optional email then URL inputs follow without suggestions, and the eventual author object records that name

#### Scenario: Empty custom author still skips

- **WHEN** the user chooses Enter another author and presses Enter without text in the shared Author input
- **THEN** author is omitted, the completed input shows `Skipped`, and the next prompt is Description
- **AND** no discovered name is reapplied, contact prompt opened, or selector shown again

#### Scenario: No names means direct optional text entry

- **WHEN** no usable names are discovered
- **THEN** no Author selector appears and the shared empty optional Author input opens directly
- **AND** typing a valid name supplies author, followed by unresolved empty contact inputs, while empty Author omits it and proceeds to Description

#### Scenario: Candidate names cannot trigger selector actions

- **WHEN** a usable discovered name is literally `Skip` or `Enter another author` and the user selects that name option
- **THEN** it is stored as the selected author object's name rather than interpreted as an action

#### Scenario: Correct invalid answers

- **WHEN** any typed non-empty metadata answer is whitespace-only
- **THEN** the prompt identifies the field and explains how to supply a non-blank answer without referring to a metadata flag
- **AND** it allows another attempt and creates no file while input remains invalid or incomplete

#### Scenario: Clear an invalid optional answer to skip

- **WHEN** a whitespace-only answer is submitted for Author, Author email, Author URL, or Description
- **THEN** feedback explains supplying a non-blank answer and clearing the field then pressing Enter to skip
- **AND** clearing and submitting omits that field and shows submitted-skip feedback
- **AND** clearing Author also bypasses both contact steps

#### Scenario: Flag-only validation retains flag context

- **WHEN** a metadata flag is supplied with an empty or whitespace-only value
- **THEN** its diagnostic identifies that flag and the invocation fails without asking a replacement question
- **AND** it uses compact terminal error styling or plain captured/unattended output as appropriate
- **AND** no files are created

#### Scenario: Guided validation without colour

- **WHEN** guided input is available but terminal colour is disabled and a non-empty whitespace-only answer is submitted
- **THEN** the field and correction or optional-skip instructions remain understandable from the text
- **AND** validation, retry, and no-early-write behaviour are unchanged

#### Scenario: Author choices without colour

- **WHEN** guided input is available without terminal colour and author names are discovered
- **THEN** optional labels, grouped source hints, selection, custom entry, and Skip remain understandable without colour, including contact steps

#### Scenario: Accept the default format

- **WHEN** the user completes the metadata questions and presses Enter on the initial format selection
- **THEN** init creates `layer.yaml` if exclusive creation and writing succeed
- **AND** no format property is added to the layer manifest

#### Scenario: Choose another format without renaming the layer manifest

- **WHEN** the user chooses `yml`, `toml`, `json`, or `jsonc` from the selector
- **THEN** init creates the corresponding fixed `layer.<extension>` filename in that format if creation succeeds
- **AND** the identifying name entered earlier does not alter the filename

#### Scenario: Cancel during either author input route

- **WHEN** the user cancels in an Author/contact selector, shared optional text input, or later unfinished prompt
- **THEN** init exits unsuccessfully with the existing cancellation feedback and no layer manifest is created

### Requirement: Discover guided author names

Guided init MUST start best-effort author discovery once in the background after
successful target preflight, schema readiness, and optional directory-name
suggestion derivation, before Name and without waiting for discovery to complete.
An absent suggestion MUST NOT prevent discovery or guided setup. It MUST
collect usable candidates from supported project author declarations,
`GIT_AUTHOR_NAME`, applicable Git `author.name` and `user.name` values, the current
local account's display/full name, and its login username. It MUST NOT stop after
the first usable candidate. If the account API cannot supply a usable login
username, it MUST also collect usable platform-appropriate environment usernames:
`LOGNAME` then `USER` on Unix, or `USERNAME` on Windows. Otherwise it MUST NOT add
environment username alternatives. Associated contacts MUST be collected only
through the supported contact-evidence requirement, independently of name validity.

Git values MUST be read for the init directory using Git's own configuration and
include handling, with their scopes and internal origins recorded. Distinct names
from applicable repository-local, global, and other active scopes MUST remain
available even when another scope overrides them. Inactive conditional includes
MUST NOT be scanned. The lookup MUST work without a repository or email address.
Presentation MUST put project-declared authors first, then the corroborated
repository-organisation group when present, then `GIT_AUTHOR_NAME`, Git
`author.name`, Git `user.name`, optional GitHub profile name, account display/full
name, account username, environment username fallbacks, and remaining GitHub
organisation groups. Each group MUST occupy only its strongest tier. Project
files MUST be ordered `package.json`, `Cargo.toml`, `pyproject.toml`, with entries
in declaration order. This MUST be a stable tie-break within the project tier,
not a reason to hide other project names. Remaining organisation names MUST be
sorted by normalized name and then login. Within each Git key, normal scope
precedence MUST determine ordering, with later definitions first within a scope.

Discovered candidates MUST have surrounding whitespace trimmed. Empty values,
invalid text encoding, and control characters, including embedded line breaks and
terminal escape sequences, MUST be rejected as discovery input. Remaining names
MUST satisfy the maintained schema's author-name definition. These discovery
checks MUST NOT transform explicit user answers. Content failures MUST discard
only that invalid field; internal schema setup failures MUST remain fatal before
prompting or writing.

Names MUST be grouped by exact equality after trimming, with one option per
distinct name. Grouping MUST NOT change case, internal whitespace, or spelling.
Groups MUST retain their source-priority position except for the explicit
repository-context tier change. Each group MUST retain all distinct contributing
sources in their existing order and the underlying contact-bearing source records.
Hints MUST identify project filename/field, Git key and scope, account-name/username
source, environment variable, GitHub identity/host or safe repository association
as appropriate. Typed evidence MUST distinguish project declarations,
developer-identity sources, GitHub memberships and repository corroboration without
guessing entity type from spelling. Hints MUST be safe single-line display text
and MUST NOT expose full configuration paths, remote URLs, credentials or unrelated
account details. Source hints MUST NOT become author metadata.

Discovery MUST NOT require Git, `gh`, authentication, or network access to complete
init. It MUST NOT initiate authentication, read prompt answers, or change identity
settings or project files. Remote requests MUST be limited to the existing optional
GitHub source; local Git and account lookup MUST remain local. Discovery MUST NOT
infer new names from email addresses, hostnames, commit history, or remote URLs.
The contextual-ranking requirement permits remote context to corroborate an
already accepted organisation record only, without adding names or contacts.
Unavailable sources, failed reads, malformed configuration, invalid candidates,
and timeouts MUST be silent and non-fatal and MUST NOT discard names from
successful sources. If all sources are unusable, the result MUST contain no names.
Discovery MUST NOT read npm author preferences, `DEBFULLNAME`, generic `NAME`, or
Git committer identity in this increment. Git subprocesses, including optional
repository-context reads, MUST share a 500 ms execution budget, use bounded output
capture and disconnected stdin, and be terminated and reaped on timeout. Context
work MUST NOT precede identity work at its expense. Exhausting that budget MUST
skip remaining Git subprocesses without preventing the local-account fallback.

Flag-only execution MUST NOT perform author or contact discovery, including
repository-context inspection for ranking. This includes any input flag, explicit
non-interactive mode, CI mode, or any non-terminal standard stream. Omitted author
MUST remain absent on that route; explicit author input MUST use the shared
interpreter and schema without consulting machine identity. Help, version,
argument-usage failures, and failed target preflight MUST NOT perform discovery.

#### Scenario: Git author environment name leads the identity tier

- **WHEN** guided init has no usable project-declared author or corroborated repository organisation but has a usable `GIT_AUTHOR_NAME` and other usable identity sources
- **THEN** the trimmed environment author name is the first grouped option
- **AND** discovery also collects usable names from the other sources

#### Scenario: Repository and global names remain available

- **WHEN** `GIT_AUTHOR_NAME` and effective `author.name` are absent, and repository and global configuration supply different usable `user.name` values
- **THEN** guided init offers both names, with repository before global and their scopes identified
- **AND** applicable conditional includes and enabled worktree settings are read through Git, without scanning inactive includes

#### Scenario: Author-specific Git configuration wins without requiring email

- **WHEN** no usable `GIT_AUTHOR_NAME` exists and effective `author.name` and `user.name` differ, with no configured email
- **THEN** guided init offers both names with `author.name` before `user.name`

#### Scenario: Global configuration works before Git setup

- **WHEN** init runs outside a repository and global Git `user.name` is usable
- **THEN** guided init includes that name without creating a Git repository

#### Scenario: Collect account alternatives even when Git supplied a name

- **WHEN** Git supplies a name and both account display/full name and login username are usable
- **THEN** discovery collects all of them, with account values following Git values
- **AND** identical values are grouped rather than repeated

#### Scenario: Environment usernames are a last account fallback

- **WHEN** the account API cannot provide a usable login username
- **THEN** discovery collects usable platform-appropriate environment username values after other sources
- **AND** a usable account display/full name does not prevent this username fallback

#### Scenario: A successful account username lookup avoids environment alternatives

- **WHEN** the account API provides a usable login username and environment username variables differ
- **THEN** the account username is included and environment usernames are not consulted

#### Scenario: The same name from multiple sources is one choice

- **WHEN** Git local `user.name` supplies ` Alex Morgan ` and account display name supplies `Alex Morgan`, with no project or repository-context evidence supporting that group
- **THEN** the selector contains one `Alex Morgan` option whose hint identifies both sources
- **AND** it retains its Git-priority position and repeated source labels are not duplicated
- **AND** any associated contact records remain attached to that group

#### Scenario: Distinct spellings are preserved

- **WHEN** sources supply `Alex Morgan`, `alex morgan`, and `Alex  Morgan`
- **THEN** those remain separate options rather than silently rewriting the names

#### Scenario: Reject unsafe or invalid discovered values

- **WHEN** a discovery candidate is blank after trimming, has invalid encoding or control characters, or fails its field's content validation
- **THEN** it is not displayed or accepted as a suggestion
- **AND** discovery continues without warning, retaining independently valid name/contact fields

#### Scenario: Git lookup fails or stalls

- **WHEN** Git is missing, configuration cannot be read, or lookup exceeds the shared execution budget
- **THEN** discovery silently tries the local-account fallback
- **AND** a timed-out Git child is terminated and reaped without reading terminal input
- **AND** any names already found remain available

#### Scenario: No usable identity is available

- **WHEN** all discovery sources are absent, fail, or yield unusable names
- **THEN** the Author text prompt starts empty, with no author selector, warning, or invented author
- **AND** Enter omits author and bypasses both contact steps

#### Scenario: Automation does not discover or infer an author

- **WHEN** init selects flag-only execution despite project author files, discoverable local identity, and available authenticated GitHub access
- **THEN** it performs no author/contact lookup or identity questions and no project-author reads or repository-context reads for ranking
- **AND** it does not probe for `gh`, inspect authentication, or make network requests
- **AND** absent author stays absent and explicit author components are interpreted and validated without consulting local identity

#### Scenario: Non-executing and rejected invocations do not look up identity

- **WHEN** help, version, an argument-usage failure, or a failed initial target check stops init
- **THEN** no author or contact discovery occurs

#### Scenario: Missing name suggestion does not suppress author preparation

- **WHEN** guided init passes its safety and schema checks but supplies no directory-name suggestion
- **THEN** author discovery starts once before the empty required Name prompt
- **AND** it remains bounded and does not infer a layer name from author evidence

### Requirement: Prepare author suggestions during earlier input and bound visible waiting

Eligible guided init MUST start one read-only preparation attempt before displaying
Name, after interaction selection, target preflight, schema readiness, and
optional directory-name suggestion derivation. Absence of a suggestion MUST NOT
prevent preparation or the Name prompt. It MUST NOT await optional discovery before
displaying Name. Preparation MUST continue while Name is answered or retried,
without restarting work or consuming the additional Author-step wait allowance.
Local and optional GitHub source work MUST be able to progress independently;
neither lane MUST wait for the other before beginning. Resource use MUST be
bounded rather than spawning an unbounded worker for every candidate.

Preparation MUST have a 15-second lifetime from its start. Owned external source
operations MUST respect that deadline even if Name remains active. Separately,
entering the Author step MUST start a maximum 1,500 ms additional wait allowance
when preparation is still pending. Work MUST stop being awaited at completion,
the preparation deadline, or the Author deadline, whichever occurs first. Time
before Author MUST NOT count against its additional wait allowance. Requests,
pages, partial results, and Name retries MUST NOT reset either deadline. An
attempt already complete or expired before Author MUST be used immediately,
without a new lookup, artificial delay, or loading indicator. Git's 500 ms source
guard MUST remain independent and MUST NOT extend either effective deadline.

During an actual Author wait, the foreground MUST use a native cliclack loading
indicator on standard error with `Finding author suggestions…`. Its meaning MUST
remain clear without colour or animation. No indicator or background status
messages MUST compete with the active Name prompt. No minimum display duration
MUST delay ready results. The indicator MUST be cleared before displaying Author
or reporting cancellation/failure, without a synthetic completion success or
timeout warning for optional discovery.

Escape and Ctrl-C during this wait MUST cancel the whole guided invocation with
the established nonzero/no-files-changed outcome and one cancellation report,
not skip to Author or emit a duplicate generic error. Cancellation handling MUST
be provided by the foreground wait; drawing/cancelling a spinner MUST NOT be
assumed to detect keyboard cancellation. Only one foreground owner MUST read
terminal input or render prompts/progress at a time. Workers MUST NOT read
terminal answers, print output, render indicators, or change project/identity
files. Unexpected wait/terminal failures MUST remain errors rather than be
treated as unavailable names.

Usable candidates MUST be published incrementally and retained independently of
source completion order. At completion or either deadline, the foreground MUST
close collection and freeze one snapshot before opening Author. Grouping and
source priority MUST apply to this snapshot, not to worker completion order.
Late results MUST NOT add/reorder choices, change the initial selection, reopen
prompts, or alter an accepted/skipped author. Empty snapshots MUST use the shared
optional Author text prompt; partial snapshots MUST retain every already
validated name without waiting for a timed-out source.

The preparation handle MUST cancel unneeded work, prevent new calls/pages, and
terminate/reap owned subprocesses on either deadline, Name cancellation, wait
cancellation, prompt failure, or session exit. Worker shutdown MUST NOT introduce
an unbounded foreground join. Non-interruptible local platform calls MUST be
isolated from the foreground wait with bounded worker count and closed result
publication after cancellation/cutoff; their eventual completion MUST NOT restart
work, print output, or affect prompts. Internal schema setup MUST be checked
before workers or Name, preserving the existing fail-before-prompt guarantee.
Flag-only and early-exit paths MUST start no preparation, timers, or workers.

#### Scenario: Results are ready while Name is being answered

- **WHEN** discovery completes while the developer is answering Name
- **THEN** Name input is not blocked or accompanied by a spinner
- **AND** Author uses the ready snapshot immediately with no loading indicator or extra delay

#### Scenario: Fast Name entry leaves a short residual wait

- **WHEN** the developer reaches Author 200 ms after preparation starts and discovery remains pending
- **THEN** a cliclack loading indicator appears for up to an additional 1,500 ms, unless completion or the lifetime limit occurs first
- **AND** the earlier 200 ms is not deducted from that visible-wait allowance

#### Scenario: Longer background preparation is useful rather than prematurely timed out

- **WHEN** discovery completes after three seconds and the developer spends four seconds answering Name
- **THEN** those results remain available at Author without having been discarded by a 1,500 ms launch-time GitHub timer
- **AND** Author opens without a lookup wait

#### Scenario: The preparation lifetime expires before Author

- **WHEN** preparation remains unfinished for 15 seconds while Name is still active
- **THEN** owned subprocesses are stopped, already validated results are retained, and Name remains usable
- **AND** reaching Author later uses those results immediately without restarting discovery or waiting again

#### Scenario: Partial results survive a visible-wait timeout

- **WHEN** the Author allowance expires while one source remains pending and other sources have supplied names
- **THEN** the indicator is cleared and the frozen partial choices are shown without a warning
- **AND** pending work is cancelled rather than extending the wait

#### Scenario: Source completion races with the cutoff

- **WHEN** a source finishes around the snapshot cutoff
- **THEN** its candidate is included only if published before collection closes
- **AND** any later result cannot change the displayed choices or default

#### Scenario: Name validation retry does not restart preparation

- **WHEN** the developer corrects an invalid Name answer
- **THEN** the same preparation attempt continues within its original lifetime
- **AND** no duplicate lookup or timer reset occurs

#### Scenario: Cancel Name while lookups are active

- **WHEN** the developer cancels at Name with background source operations running
- **THEN** the preparation handle closes, owned subprocesses are terminated/reaped, and no Author prompt, late output, or file creation occurs
- **AND** cancellation retains its single established report and nonzero exit

#### Scenario: Cancel during the visible loading indicator

- **WHEN** the developer presses Escape or Ctrl-C while waiting at Author
- **THEN** the indicator is cleared, pending work is cancelled, and init reports cancellation once and exits nonzero
- **AND** no author fallback prompt or layer manifest is created

#### Scenario: Disabled colour or basic terminal feedback

- **WHEN** a guided Author wait occurs without colour or animation support
- **THEN** the loading message still explains the wait and cancellation remains available
- **AND** the same deadlines, snapshot rules, and cleanup apply

#### Scenario: Required Name without a default retains bounded preparation

- **WHEN** Name has no suggestion and the user submits an empty answer, retries or cancels
- **THEN** Name remains responsive and the original preparation deadline is unchanged
- **AND** cancellation cleans up owned work and creates no file

### Requirement: Tailor recovery to typed error facts

Known typed errors MUST provide a concrete problem, relevant cause/location, and
cause-appropriate recovery where useful. Missing layer manifests, nonexistent
directories, decoding errors, schema content failures, internal schema setup,
permission/I/O errors, name conflicts, unsafe edits and replacement failures MUST
NOT all receive one generic recovery paragraph. Internal setup failures MUST NOT
blame valid input or suggest retrying it as correction.

Adapters MUST preserve useful field/instance paths, parser line/column facts,
flags, applicable schema-derived constraints and underlying causes. They MUST
explain the actual known cause rather than list every possible constraint on the
field. An uppercase-only name failure MUST identify uppercase letters and
lowercase correction, without unrelated punctuation, digits, scope or length
advice. Multiple established causes MUST remain actionable without implying that
one correction fixes independent problems. A name or suggestion problem MUST
identify its actual candidate or final directory component rather than imply the
complete absolute path was submitted as a name; genuine filesystem errors MUST
retain useful path context.

Untrusted data and opaque external/unexpected errors MUST use the existing
display-only escaping boundary without changing accepted arguments or stored
data. Meaning MUST NOT be recovered by matching completed English diagnostic
strings. Content acceptance MUST remain schema-backed; cause-specific explanations
MUST NOT introduce a second validity grammar. Policy-specific explanations MUST
be gated by approved schema evidence and fall back safely if that evidence changes
or a cause cannot be established. An uncertain cause MUST NOT be invented.

These diagnostic relevance rules MUST apply to current and future CLI commands,
including guided, flag-only, plain and styled feedback, without changing shared
layout, streams, statuses, write-state reporting or safety rules.

#### Scenario: Invalid source contents need correction rather than initialisation

- **WHEN** a dependency directory contains a selected layer manifest with invalid syntax or content
- **THEN** its file and useful decoder/schema location or constraint are reported
- **AND** recovery addresses that failure rather than recommending initialisation or a fallback file

#### Scenario: Unknown error payload remains safe and useful

- **WHEN** a failure is opaque or outside the known adapter shapes
- **THEN** a clear generic problem preserves useful escaped cause information
- **AND** controls cannot create terminal actions or spoof diagnostic structure

#### Scenario: Uppercase-only name rejection

- **WHEN** a user explicitly supplies `HT001` as Name or `--name` and the maintained schema rejects its uppercase letters
- **THEN** the diagnostic identifies uppercase letters and lowercase correction, retaining prompt or flag context as appropriate
- **AND** it does not imply the digits are invalid, print unrelated naming rules, or rewrite the value

#### Scenario: More than one established cause

- **WHEN** a rejected name has both uppercase letters and spaces under the approved schema policy
- **THEN** feedback addresses both applicable causes without adding unrelated rules or claiming only one change is needed

#### Scenario: Schema policy changes

- **WHEN** schema evidence no longer approves the known name-policy explanation
- **THEN** content validity still comes from the maintained schema
- **AND** feedback preserves structured failure details instead of using a stale specific explanation
