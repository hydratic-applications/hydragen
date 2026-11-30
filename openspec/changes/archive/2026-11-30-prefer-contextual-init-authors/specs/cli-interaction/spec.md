## MODIFIED Requirements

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
prefilling. The Name prompt's placeholder MUST represent its actual default value.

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

Before prompts or author preparation, the directory-name default MUST satisfy the
maintained schema's shared lowercase layer-name definition. An invalid default
MUST fail with guidance to supply a valid `--name`, without silently trimming,
lowercasing, or sanitising it. A valid explicit `--name` MUST bypass default
derivation and select flag-only execution rather than author discovery.

The Name prompt MUST display the schema-valid current directory's name as a
default and accept it when the user presses Enter without text. A typed name MUST
override that default and satisfy the same schema definition without silent
conversion. Any schema-invalid typed name, including a whitespace-only answer,
MUST receive field-specific inline correction feedback and another opportunity
to answer. Literal author names and description MUST remain arbitrary non-blank
strings, including Unicode and surrounding whitespace, not subject to layer-name
syntax. Author and description MUST be optional independently. An empty text
answer MUST skip the optional field, while a non-empty whitespace-only answer MUST
be rejected with inline feedback. Accepted component values MUST be preserved,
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
failures MUST retain accurate field/path and rule information, including captured
author components. Internal schema setup failures MUST stop init before prompts
or writes, without asking the user to retry valid metadata or mislabelling them
as invalid answers.

#### Scenario: Initialise through prompts

- **WHEN** an eligible terminal user runs `hydragen init` without input flags
- **THEN** cliclack asks Name, Author, unresolved Author email, unresolved Author URL, Description, and Layer manifest format in order
- **AND** only after valid answers, optional skips, and a format choice does init create the layer manifest

#### Scenario: Skip optional fields

- **WHEN** the user answers Name with a valid name and submits empty optional text or chooses selector Skip
- **THEN** that field is omitted and its completed prompt shows `Skipped`
- **AND** author omission bypasses both contact steps without preventing description, and contact omission affects only that contact

#### Scenario: Accept or override the directory-name default

- **WHEN** the Name prompt opens
- **THEN** it shows the current directory's name as the default
- **AND** Enter without text accepts that name unchanged
- **AND** typing a valid name uses that answer instead of the default

#### Scenario: One discovered name still offers visible alternatives

- **WHEN** exactly one distinct name eligible for initial selection is found and no other distinct names are found
- **THEN** the selector offers that name, Enter another author, and Skip
- **AND** the discovered name is initially selected

#### Scenario: Invalid directory default stops before author discovery

- **WHEN** guided init would otherwise be eligible but the directory-name default violates the shared name definition, including uppercase or spaces
- **THEN** init fails before prompts, author preparation, or writes with guidance to supply a valid `--name`
- **AND** it does not lowercase, trim, sanitise, or replace the directory name with a discovered author

#### Scenario: Reject an invalid guided name without changing it

- **WHEN** the directory default is valid but the developer types a layer name such as `Shared-Config` or `café`
- **THEN** schema-derived inline feedback explains how to correct Name without referring to flags
- **AND** the answer remains editable rather than silently converted, no file is written, and author preparation is not restarted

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

### Requirement: Present concise author sources and quiet provenance labels

Active Author, email, and URL choices MUST retain native radio indicators without
added candidate or action icons. Raw labels and actions MUST start at the same
display column. Every visible candidate MUST append the same dimmed parenthesised
source-family summary whether focused or not. Focus MUST change only the radio
indicator and label styling, not row wording, suffix, spacing, or line wrapping.
No category suffix MUST replace or duplicate source summaries. Names MUST NOT be
interpreted as evidence of a person's or company's identity.

Summaries MUST derive from accepted structured sources, deduplicating families
in first-source order: `project metadata`, `Git`, `GitHub`, `local account`, and
`GitHub organisation`. Git settings/environment share `Git`, project files share
`project metadata`, and local-account/username sources share `local account`.
A corroborated repository-context marker MUST append `GitHub remote` after the
matched Author group's existing families, independently of focus. Contacts MUST
use only records supplying that exact contact, not every source of the name or
the Author-only repository marker. No summary MUST be derived by parsing English
hints. Project filenames, Git keys/scopes, account logins and raw remote URLs MUST
remain out of display summaries. Non-public GitHub hosts MUST retain `on <host>`
independently per source family, including the marker; public-host matching MUST
remain case-insensitive. Unsafe login/host components MUST still be rejected.
Families MUST join with comma-space, without a final `and`.

Full detailed hints, contact-field provenance, record identities, ordering,
eligibility, and provenance distinctions MUST remain internal even when display
families collapse. The repository-context hint MUST identify the `origin`
association without exposing remote URLs, repository paths, credentials, or
configuration paths. Visible summaries MUST NOT claim verified ownership or
authorship. This rule supersedes visible full-hint references in other
author-discovery requirements only in the picker. Presentation MUST preserve
grouping, typed actions, accepted values, omission, and cancellation; name ordering
and default eligibility MUST follow the contextual-ranking requirement without
reordering underlying contact evidence. Actions MUST have no summary.
Submitted/cancelled answers MUST omit renderer-added suffixes. Basic and
colour-disabled terminals MUST retain the same meaningful text. Literal labels
containing action text, parentheses, or icons MUST remain unchanged candidates,
without shorthand reinterpretation.

The renderer MUST preserve native scrolling and wrapping without truncation,
extra detail rows, or expansion input. Theme state MUST reset between fields and
before format selection. Unrelated prompts MUST remain unchanged.

#### Scenario: Source summaries stay fixed while focus moves

- **WHEN** focus moves among names supported by different source families
- **THEN** every visible candidate keeps its same compact parenthesised summary
- **AND** only the radio marker and name styling change, without rewrapping rows
- **AND** actions remain plain

#### Scenario: Repeated settings collapse without losing evidence

- **WHEN** the same name comes from multiple Git settings, GitHub profile and local-account sources
- **THEN** its summary is `Git, GitHub, local account`
- **AND** all distinct detailed hints, ordering and eligibility remain unchanged

#### Scenario: Project files share one family

- **WHEN** three supported project files declare the same author
- **THEN** the picker shows one `project metadata` summary family

#### Scenario: Organisation and Enterprise context remain distinct

- **WHEN** profile and membership evidence support one name on an Enterprise host
- **THEN** the summary retains separate GitHub and GitHub organisation families with the host
- **AND** those same source distinctions remain visible without focusing the name
- **AND** unsafe login/host components remain rejected

#### Scenario: Project metadata does not establish entity type

- **WHEN** only project declarations support a company-like or person-like name
- **THEN** its summary says `project metadata`, not an inferred entity type

#### Scenario: Colour-disabled and basic terminals preserve text

- **WHEN** NO_COLOR is set or TERM is dumb
- **THEN** summaries stay readable without emoji, added icon slots or category separators
- **AND** the same source text remains visible regardless of focus or colour settings

#### Scenario: Names and actions remain aligned and literal

- **WHEN** a name contains Skip, parentheses, emoji or a category-like suffix
- **THEN** its complete raw name remains aligned with the plain actions
- **AND** accepting it stores only that unchanged name

#### Scenario: Long rows wrap and clear naturally

- **WHEN** a 40-, 60- or 80-column terminal displays a long name or Enterprise host
- **THEN** all summary text wraps naturally without truncation or extra detail rows
- **AND** moving focus within the same visible choices preserves all row text and wrapping
- **AND** submission and cancellation clear the picker summaries from completed feedback

#### Scenario: Completion and other selectors remain unchanged

- **WHEN** Author is accepted, skipped or cancelled, or the format selector opens
- **THEN** completed feedback has no renderer-added categories, hints or icons
- **AND** format labels, layout, input and cancellation retain their existing behaviour

#### Scenario: Contact summaries use only actual field sources

- **WHEN** multiple project files and Git settings supply the same contact
- **THEN** its summary is `project metadata, Git` while full field-level evidence remains internal
- **AND** name-only or differently valued contact sources do not appear in that summary
- **AND** distinct Enterprise hosts and profile/organisation sources remain separate

#### Scenario: Stable contact rows and native scrolling

- **WHEN** email or URL focus moves among candidates or actions at 40, 60, or 80 columns
- **THEN** every visible candidate retains identical summary wording and wrapping on and off focus, including without colour or in basic terminals
- **AND** long lists scroll natively to their final candidates and plain actions without dropping values
- **AND** submission or Escape/Ctrl-C cancellation clears source summaries from completed feedback

#### Scenario: Contact punctuation remains literal and themes reset

- **WHEN** a contact value contains action words or parentheses and is accepted or followed by custom entry
- **THEN** its typed candidate identity remains distinct and accepting it preserves its exact value
- **AND** completed answers show accepted values, original explicit shorthand, Skipped, or cancellation without added suffixes
- **AND** later contact and format selectors retain their own labels, layout, and native input

#### Scenario: Repository context is visible only as Author evidence

- **WHEN** an organisation group is corroborated by the configured `origin` remote
- **THEN** its Author summary includes `GitHub remote` after its existing source families, with an Enterprise-host suffix when applicable
- **AND** this marker stays fixed on and off focus, including without colour or on basic terminals
- **AND** its contact summaries contain only actual contact sources, and completed metadata contains no repository marker or hint

### Requirement: Discover guided author names

Guided init MUST start best-effort author discovery once in the background after
successful target preflight, schema readiness, and directory-name default
validation, before Name and without waiting for discovery to complete. It MUST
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

## ADDED Requirements

### Requirement: Rank author suggestions by explicit attribution and repository context

Guided Author suggestions MUST prefer directly declared project attribution over
corroborated repository context, repository context over developer-wide identities,
and identities over unrelated membership suggestions. This MUST change ordering
and initial eligibility only, not remove candidates, override explicit answers,
claim verified authorship, or redefine author as repository owner or publisher.
An individual explicitly credited by the project MUST remain ahead of a different
repository organisation, as MUST a project-declared organisation. All project
authors MUST retain their established relative order.

Repository corroboration MUST require an init directory confirmed as the root of
a Git working tree, including supported linked worktrees. Global
remote settings alone outside a repository MUST NOT establish this context. The
collector MUST inspect effective `origin` fetch URLs read-only through Git and
require a single unambiguous repository identity. Equivalent conventional HTTPS,
SSH and SCP-style forms MUST be recognized without executing a transport. Different
repository identities MUST NOT be resolved by choosing the first URL. Other remote
names and push-only URLs MUST NOT provide ranking evidence.

The remote host MUST match the already selected GitHub host. The owner login MUST
match a previously accepted organisation record on that host. Host/login matching
MUST be case-insensitive for identity comparison only, without changing display
names, exact-name grouping or metadata values. A usable match MUST promote the
group containing that exact organisation identity, not another group with a
similar display name. An owner path without a matching accepted organisation MUST
NOT create a candidate, infer account type, or establish authorship.

Unsupported, unsafe, ambiguous, unavailable or unmatched context MUST leave the
baseline ordering/eligibility intact. The collector MUST NOT expand shell/home
syntax, execute remote text, resolve SSH aliases, invent host/port mappings, accept
embedded HTTPS credentials, query/fragment suffixes, traversal or encoded path
separators, or contact a host selected by a remote. It MUST NOT request different
credentials/permissions, fetch repository details, enumerate additional
organisations, fetch Git refs, open a transport, or mutate Git/project files.

Corroboration MUST be typed evidence separate from contact-bearing source records.
Ranking groups MUST preserve existing contact alternatives, contact-source order,
field-specific hints, and exact values. It MUST NOT add a contact, turn a repository
URL into an author website, or move remote evidence into email/URL summaries.
Custom entry, Skip, shorthand, field omission, and safe-write behaviour MUST remain
unchanged. Only explicitly accepted metadata MUST be written.

All context work MUST remain within existing preparation lifetime, Author-wait,
Git subprocess, capture and cleanup bounds. It MUST NOT delay Name, restart work,
reset a budget, or add waiting at a contact step. The collector MUST freeze names,
contacts and context together before Author; late context MUST NOT change visible
order or initial selection. Context failures MUST be silent and preserve useful
identity/project/membership results.

#### Scenario: Declared individual outranks the repository organisation

- **WHEN** package.json declares an individual author and `origin` corroborates a different discovered organisation
- **THEN** the declared individual remains first and initially selected, with the organisation ahead of general identities
- **AND** all other project-declared authors keep their source/declaration order before the organisation

#### Scenario: Declared team remains first without entity-type guessing

- **WHEN** a supported project author declaration names a team or organisation
- **THEN** it remains in the explicit project tier regardless of whether its name resembles a person or matches the repository owner
- **AND** a corroborated equal-name organisation group appears once, retaining all real source/contact records

#### Scenario: Repository organisation precedes general operator identity

- **WHEN** there is no usable project author, `origin` identifies an already discovered organisation on the selected host, and Git/account names are available
- **THEN** that organisation is first and initially selected, with identity and other organisation choices retained in their established relative order
- **AND** accepting it opens contacts from its selected group, rather than inheriting an unrelated operator's email

#### Scenario: Only the repository organisation is an eligible suggestion

- **WHEN** a matching organisation and unrelated membership names exist but no project or identity name is usable
- **THEN** the matching organisation is initially selected, while all other names, Enter another author and Skip remain available

#### Scenario: Membership alone remains insufficient for a default

- **WHEN** only membership names exist and no usable repository context corroborates one
- **THEN** their established ordering remains and Enter another author is initially selected
- **AND** no extra ownership request is started to manufacture an eligible default

#### Scenario: Origin distinguishes a personal fork from organisational upstream

- **WHEN** `origin` points to a personal fork and `upstream` points to a known organisation
- **THEN** upstream does not promote that organisation and existing project/identity precedence remains

#### Scenario: Missing or ambiguous primary remote is neutral

- **WHEN** origin is missing, its fetch URLs identify different repositories, or its URL form is unsupported
- **THEN** no repository boost occurs and other remotes are not substituted
- **AND** existing suggestions remain without warning

#### Scenario: Equivalent remote forms identify one repository

- **WHEN** effective origin fetch URLs use accepted HTTPS and SSH forms for the same selected-host owner/repository, differing only in accepted syntax or GitHub identity case
- **THEN** they provide one corroboration rather than duplicated choices or conflicting defaults
- **AND** accepted author/contact values remain unchanged

#### Scenario: Host and login identity determine the match

- **WHEN** the remote owner matches one accepted organisation's host/login but display names collide with or resemble another candidate
- **THEN** only the group containing the matched organisation identity gains context evidence
- **AND** a remote on another host does not switch hosts or reuse a same-login organisation from the selected host

#### Scenario: Non-member or unavailable organisation evidence stays neutral

- **WHEN** the remote appears to identify an organisation but no matching accepted membership record was collected
- **THEN** no candidate or account-type claim is invented and no extra request or permission prompt occurs
- **AND** baseline names and custom entry remain available without implying that the owner is not an organisation

#### Scenario: A directory without a repository does not inherit remote context

- **WHEN** init runs outside a Git working tree but global configuration includes an origin URL
- **THEN** that URL cannot promote an organisation, while ordinary global identity suggestions still work

#### Scenario: Linked worktree context uses Git's repository interpretation

- **WHEN** init is allowed at a linked worktree root with a .git indirection file
- **THEN** supported repository context can be read through Git without assuming .git is a directory or modifying its files

#### Scenario: Unsafe remote text cannot cause execution or disclosure

- **WHEN** remote text contains credentials, terminal controls, traversal, encoded separators, query/fragment suffixes, shell syntax or an unsupported transport
- **THEN** it provides no repository promotion, is not executed, and is absent from display, diagnostics and layer manifest metadata
- **AND** independently valid names and contacts remain usable

#### Scenario: Optional context respects identity and cleanup budgets

- **WHEN** remote context is slow, fails, or exhausts the remaining shared Git allowance
- **THEN** useful identity results and local-account fallback remain available without extra wait or restarted budgets
- **AND** owned children are stopped and reaped under existing cleanup bounds

#### Scenario: Context and contacts freeze together

- **WHEN** corroboration arrives before the frozen Author snapshot
- **THEN** it affects the initial frozen ranking and eligibility
- **AND** corroboration arriving after the selector opens cannot reorder rows, change focus, alter contacts, or start contact-step waiting

#### Scenario: Promoting an author does not reorder its contacts

- **WHEN** the repository-corroborated name group has several distinct emails and URLs from existing records
- **THEN** author promotion leaves each contact pool's established order, exact values and actual source hints unchanged
- **AND** choosing email Skip/custom entry does not filter URL choices, while custom author entry gains no inferred contacts
