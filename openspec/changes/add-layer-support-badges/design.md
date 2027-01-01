## Local installation core: implementation boundary

The next local increment shares one aggregate planner and executor between
existing-layer installation and consented init. Its interface separates
`prepare_existing`, `prepare_init`, `execute_existing`, and `execute_after_init`.
Prepared plans have private fields and expose only disclosure getters.
Preparation retains discovery evidence independently of success or failure.
Existing layers use bounded snapshots and operational parsing, not the
reporting-only service. Prospective init uses the existing metadata validator and
encoder without writing or accepting a caller-supplied compatibility declaration.

After init, badge execution checks the actual creation result, exact expected
path, format and bytes, successful duplicate observation, and fresh governing
selection. The creation result has public fields and is not a proof of provenance;
independent checks remain necessary. A lower-priority duplicate is allowed when
selection remains unchanged. A higher-priority selection or failed observation
refuses badge writes while preserving the fact that the layer was already created.
This does not repeat init's initial all-format refusal or change its writer.

Delivery inputs describe caller-established dynamic source/format or stored-text
reason and lexical release parameters. They do not authenticate provider evidence
or establish publication. Reject inconsistent formats, dynamic JSONC, and dynamic
delivery with requested enforcement before writes. Production availability stays
absent until the separate distribution prerequisites are met.

Reconcile all plausible README files before choosing a display-preferred target.
Known duplicate badges or source/mode conflicts are hard refusals; an unsupported
file, incomplete recognition, ambiguous filename, or conflicting missing-README
title evidence can require manual handoff. An ordinary manual need must not hide
a known conflict elsewhere. Explicit typed manual authority permits only the
disclosed managed caller setup and human editing, never best-effort insertion or
a conflict/safety bypass. Unattended automatic-only preparation refuses before
writes when a manual decision is needed.

Prepare the complete README/caller content and bounded directory footprint before
writes. A projected caller under missing workflow directories is not an ordinary
prepared creation. Bind it only to a private receipt from the scoped directory
executor, including its resulting parent identity and plan association. This
mechanical binding must not introduce new content decisions or adopt a replacement
parent. Keep these filesystem mechanisms in the shared file module.

Account for distinct permanent additions and transient staging entries within the
existing 512-entry ceiling, including prospective init. Rechecks distinguish
already-completed owned additions from external changes without accepting a later
occupant of an expected-absent target. Recheck governing selection, source bytes,
README inventory and snapshots, caller state, and footprint before dependent
writes. These observations do not create a transaction or reservation.

Execute directories, caller, then README, stopping at the first failure without
rollback. Outcomes accumulate created directories, current/created/replaced/
partial/pending files and whether init already created the layer manifest.
Preserve original lower-level failures and cleanup evidence. Manual verification
is separate and read-only: only an already-current globally unambiguous expected
badge is verified; a candidate refresh remains stale. A matching README alone
does not establish a complete stored-text setup or any remote execution state.

This increment adds no frontend activation, provider execution, clipboard/UI,
best-effort insertion, or remote executor. Its historical impact record was
retired with the top-level assessment ledger; implementation evidence remains
in `verification.md`.

## Context

### Frontend sequencing decisions

Guided init starts consented repository-metadata lookup after the format
selector, rather than overlapping it. Overlap remains permitted by the
specification, but this first integration keeps helper ownership closed during
native questions and avoids introducing a second input or signal owner. It
preserves the independent lookup lifetime and five-second foreground wait
budget. Declining consent starts no badge provider work.

Only a fully ready guided badge route establishes invocation interrupt ownership,
after initial init safety/schema checks but before author workers. A safely
unsupported startup baseline disables only optional badge integration; ordinary
init continues. A registration failure that may have installed actions retains
its terminal failure and cannot be retried as an optional discovery miss.

The optional required-check offer uses actual execution evidence: interaction is
enabled, stored-text mode is selected, a managed caller was genuinely created,
and fresh local managed-readiness checks pass. A plan to create a caller is not
enough. Retained callers, complete repeats and routine stale-badge repairs do not
re-offer enforcement. Explicit requested enforcement remains separate and may
require remote work after a local no-op.

Before any authorised enforcement API call, including Actions app metadata, the
runtime obtains fresh cancellable origin evidence and matches it to the
originally disclosed working-tree root and repository identity. A changed target
is a refusal, not permission to rebind earlier consent. Enforcement has its own
exclusive mutation-capable invocation phase; its origin-only read capability
cannot enrol metadata or API work. Semantic API outcomes and opaque helper-stop
evidence remain independent, including after a possibly dispatched mutation.

Hydragen's existing README badges describe Hydragen itself. This change adds an
optional support badge for downstream layers, showing the layer manifest's
`hydragen` declaration. It must work for public and private repositories without
giving Shields access to private source.

The design was reconciled with the completed design-tree interview on 2026-12-30.
The final model is **README URLs, local refresh, read-only CI, and optional
explicit GitHub enforcement**. It replaces earlier drafts proposing committed
SVGs, local rendering, automatic README/image commits, `--refresh-only`, and a
mandatory successful-run bootstrap. Those are not alternative implementation paths.

This fits the foundations' DX, granular reuse, performance, and traceability
values. Reporting a declaration is not processing a layer's dependencies or
certifying compatibility. No foundational value or general operational support
policy needs changing. Keep implementation details here rather than adding them
to FOUNDATIONS.md or turning the glossary into a design-status log.

## Goals / Non-Goals

**Goals:**

- Show the complete declared support with recognisable, approved branding.
- Offer easy guided and later installation through one shared installer.
- Keep copied README requirement text consistent before merging a PR.
- Make task boundaries, flag authority, repeated runs, and failures predictable.
- Preserve unrelated files and existing protections; make remote mutation opt-in.

**Non-Goals:**

- A badge server/proxy, private-source publishing, local image renderer, generated
  badge SVG, bot writer, or automatic Git commit/push.
- Non-GitHub or Enterprise automatic installation, generic provider frameworks,
  dependency application, or changes to existing add/ordinary init.
- Dependabot setup, latest-version checks, upgrade offers, automatic workflow-pin
  upgrades, removal/upgrade commands, extra aliases, or a force route.
- Automatically enabling Actions, granting permissions, changing visibility,
  introducing unrelated branch restrictions, or publishing tooling in this work.

## Decisions

### Name the element a support badge

Keep `badge`, not `shield`, in commands and user-facing language. It names the
README element and follows Shields' own terminology without suggesting protection.
Its value is declared support, not a release version, dependency version, CLI
version, CI result, tested compatibility, or certification.

Use the exact supplied molecule SVG preserved in [icon-source.md](icon-source.md):
original geometry, transparent cut-throughs, and `#15C8EB` fill. Add a maintained
copy outside OpenSpec during application; never load this planning input at runtime.
Use standard Shields typography, label `Hydragen`, a link to the Hydragen
repository, and descriptive alt text without a manually duplicated requirement.

### Approve one palette and all five native styles

Default to `flat`; also support `flat-square`, `plastic`, `for-the-badge`, and
`social`. Use white text and `#20262e` for label and value backgrounds where the
native style honours them. Supply both `color` and `labelColor`; `color` alone
does not set the label background.

Keep native social's light split layout and the original cyan icon. Its lower
icon contrast is an accepted, documented limitation, not permission to recolour
the icon. No monochrome variant or colour gallery is required.

Native `for-the-badge` uppercases both label and value. For example,
`=1.0.0-rc.1+build.7` appears as `=1.0.0-RC.1+BUILD.7`. Prerelease case can affect
meaning. Warn beside style guidance and recommend case-preserving styles when
letters occur; do not claim a casing override or introduce a custom renderer.

### Record the author's narrow badge-artwork permission

Leyton Blackler confirmed that he created the icon himself and controls its use.
He approved the following scope for the brand guidance:

> Leyton Blackler permits copying, displaying, and redistributing the Hydragen
> icon as part of a Hydragen support badge in public or private projects,
> regardless of the project's licence. No attribution notice is required. The
> badge must not imply endorsement, certification, or tested compatibility.
> This permission does not relicense Hydragen's software or grant rights to use
> the icon for unrelated branding.

Retain the unchanged-icon requirements above. Keep software/third-party licensing
separate; do not describe this as blanket relicensing of the project or all SVG
content. Application must check the notices for consistency without reopening the
approved permission as an unanswered product question.

### Choose delivery by positive visibility evidence and format

- **Public YAML/YML, TOML, JSON:** use the corresponding dynamic Shields route,
  an explicit public raw layer manifest URL/ref, and `$.hydragen`.
- **Non-public repositories and public JSONC:** use a **stored-text badge**:
  `https://img.shields.io/static/v1` with the full decoded declaration in `message`.
  The README image URL, not a local SVG, carries the copied requirement.

Correctly encode operators, accepted spacing, prerelease/build spelling, literal
`+` as `%2B`, embedded logo data, and Markdown/HTML query separators. Preserve the
whole decoded declaration before native style transformations. Do not add another
SemVer grammar, truncate long values, normalise source text, or treat delivery
limits as layer manifest validity rules.

Both methods depend on Shields for images. Stored-text setup explicitly permits
the requirement, icon, and style reaching Shields when requested. Never include
private source bytes, private source URLs, credentials, or signed access tokens.
No viewer authentication can be assumed to flow from GitHub to Shields.

Dynamic badges only extract data; they do not apply Hydragen schema checks,
multi-file discovery priority, or the current README branch. Explain the chosen
source/ref and cache delay. General JSONC comments/trailing commas are not supported
by native strict-JSON extraction, even if some `.jsonc` bytes happen to be JSON.

When public visibility and the target ref are established, a missing newly created
remote layer manifest does not block inserting its future dynamic URL. Explain
that it becomes live after the author commits/pushes that file. Do not invent a
default branch. A justified public-to-stored-text fallback beyond the normal JSONC
case needs disclosure and consent to its additional CI footprint; unknown
visibility must not be hidden by choosing a fallback.

### Use commands for tasks and an additive flag for enforcement

The agreed surface is:

| Invocation | Responsibility | Mutation boundary |
| --- | --- | --- |
| `hydragen repo install badge` | Install or safely reconcile the setup | Planned README and applicable check-caller files |
| `hydragen repo refresh badge` | Refresh an existing stored-text badge | Only recognised declaration-bearing README URL spans |
| `hydragen repo check badge` | Check declaration consistency | Read-only |
| `hydragen repo install badge --require-check` | Install/reconcile, then ensure the check is required | Local setup, then explicitly authorised GitHub rule |

`repo`, `repo install`, `repo refresh`, and `repo check` are non-executable groups
requiring children. Missing-child and invalid-option errors precede directory
resolution, schema preparation, Git/HTTP access, and prompts. Use clap and the
shared recursive command/help/diagnostic machinery; disable automatic help
commands throughout. All `-h`/`--help` paths succeed without operational work.

`--require-check` is installation-only. It does not mean force, approve unrelated
changes, suppress necessary local questions, or select noninteractive execution.
`refresh badge --require-check` and `check badge --require-check` are usage errors.
`--refresh-only` is not implemented or retained as an alias. No naming migration
is needed because none of these badge commands exists yet.

Only `--non-interactive`, CI, and redirected streams disable questions. Global
`--non-interactive` works before or after nested command paths. Unambiguous explicit
installation may run unattended, including its permitted discovery and explicitly
requested enforcement. Unresolved required local choices fail before managed
writes. Refresh/check are prompt-free even in a terminal.

### Separate local installation state from remote enforcement state

Track local missing/partial/stale/current setup independently from remote
uninspected/satisfied/changed/failed/uncertain enforcement.

- Plain installation can add missing matching pieces and refresh an existing
  recognised requirement URL without duplicating badges or replacing a workflow.
- Preserve the badge's chosen style, surrounding content, and existing workflow
  pin. Equivalent URL/HTML encoding is not a source conflict.
- Do not silently migrate materially different sources/modes, merge modified
  workflows, or upgrade pins. These remain conflicts/manual work.
- A complete repeat without an explicit enforcement request is quiet: no optional
  enforcement re-offer and no enforcement inspection, mutation, or health claim.
  If the immutable prepared actions are all current and no question/session was
  needed, omit verbose installation disclosure and keep the compact informational
  completion. Necessary duplicate warnings remain. Still invoke the common
  executor once to recheck the original snapshots; a changed file fails rather
  than causing undisclosed replanning or writes. Every write-capable or explicitly
  enforcement-requested path retains its full successful disclosure/flush barrier.
- An explicit enforcement request is still processed when local files need no
  changes. A repeated satisfied request reuses the applicable rule without
  duplication.
- Omission of `--require-check` never disables/removes enforcement or CI. Removal
  and workflow-upgrade tooling are outside scope; document manual pin updates.

### Share the installer and keep reporting local

Guided init and explicit installation use the same typed origin/visibility
pipeline, mode/URL planner, README logic, safety checks, and file executor.
Callers choose optional omission/skip versus explicit error and own their normal
completion. Do not classify rendered English to select policy.

Initial installation requires a valid operationally compatible existing layer
at the repository root for the explicit command, or init's complete validated
candidate. This is a location requirement, not a restriction to dependency-free
root layers. It does not
search ancestors, format an existing layer manifest, or initialise another layer.
Nested invocation gives root recovery. Linked worktrees are supported.

Refresh/check operate on the current repository-root layer using shared format discovery,
priority, duplicate warnings, decoding, maintained schema, and declaration-bound
semantics. They require neither usable origin/visibility nor network access.
Reporting can succeed for a valid declaration excluding the reporter's version:
updating `>=1.5.0 <2.0.0` must not require the pinned reporter to match it.
Unknown content/schema features may still fail. Factor content-only APIs rather
than reusing operational loading unchanged or weakening init/add gates.

Share URL recognition, escaping interpretation, and declaration comparison between
install, refresh, and check. Check expects one recognised stored-text badge with
the same decoded declaration, not merely a substring in a comment or example.
Refresh only patches that recognised requirement; missing/ambiguous targets fail
unchanged. Neither operation creates infrastructure, traverses dependencies,
collects answers, fetches Shields, or evaluates project code.

### Bound GitHub installation discovery and preserve init routes

Automatic installation is GitHub.com-only, at a confirmed ordinary/linked Git
working-tree root with one safe, unambiguous `origin` fetch repository. Accept
standard HTTPS, SSH URL, and scp-like forms. Reject unsafe credentials, controls,
traversal, ambiguous raw/rewrite evidence, or other hosts. Do not substitute another
remote, infer Enterprise, open a transport, execute project tools, or trust
inherited repository-routing environment.

Preserve init's input routes: any existing input flag or unavailable interaction
means no badge offer, discovery, or installation. No init badge flag is added.
After initial safety/schema checks, eligible guided init can inspect local context
without delaying Name/Author/Description or altering author suggestions.

Ask `Install the Hydragen badge in your README?` after Description and before the
final format selector, initially No. Explain possible README/check-workflow edits.
Declining starts no badge network work. Consent only covers local setup.

After consent, metadata preparation may overlap format input. Use existing
host/account-scoped authenticated `gh` first and bounded anonymous metadata
fallback when needed. Do not initiate login, switch accounts, request scopes,
install packages, print credentials, or upload local source. Positive metadata
establishes public/non-public/unknown; 403/404, expired auth, timeout, malformed
responses, and absent remote files do not establish privacy.

Give badge work a finite lifetime independent of author discovery and target
at most five seconds of visible discovery waiting when the result is needed.
Define concrete process/request/byte/time/redirect/cleanup bounds before coding
network operations. Use native cliclack loading indicators on stderr only during
actual waiting, clear them before input/diagnostics, preserve cancellation, and
never render behind another prompt. Ready results incur no artificial wait.

Ineligible contexts omit init's offer. Unknown visibility and safe preflight
refusals after consent skip the optional badge while normal layer creation
continues; explicit installation reports actionable nonzero errors instead.
Internal setup failures are not silently reclassified as missing suggestions.

### Respect the README's location and existing presentation

Discover README candidates in GitHub's `.github/`, root, then `docs/` precedence,
preserving spelling. Define the exact supported Markdown/embedded-HTML subset and
filename recognition during implementation; do not claim support merely because
GitHub can render an extension. Never follow unsafe symlinks or scan unrelated
repository trees.

Inspect the introduction as structure, excluding front matter, code, comments,
examples, and later-section badges. Join an existing linked Markdown/HTML badge
group, preserving alignment/line breaks. Reuse an unambiguous nearby native style,
otherwise `flat`; do not copy other colours, data sources, or credentials.
Otherwise insert after an understood Markdown/HTML project title. For title-less
content use a safe introductory position after front matter without inventing
or moving a title. If no README exists, create root `README.md`, one sensible H1,
and the badge. Title evidence is explicit project metadata read as data, then
corroborating repository name, then accepted layer name; never infer authorship
as a project title or invent marketing prose.

If filenames, markup, or title evidence are ambiguous, prefer manual handoff to
selection menus or arbitrary precedence. Do not create a competing README to
avoid an existing unsupported format. Offer an explicit `Try adding it anyway`
for a best-effort automatic insertion when content recognition is uncertain,
warning that an undetected existing badge may be duplicated. This authorises
one content-level attempt, not overwriting another badge or bypassing filesystem,
stale-plan, or conflicting-workflow protections.

### Make manual insertion a post-write, non-blocking handoff

Plan exact snippets and intended paths first. Complete managed file setup before
asking the developer to edit; during init the layer manifest is still Hydragen's
first write. Show the snippet and explain the intent to add it to the README.
Offer clipboard copying explicitly, never automatically. Missing desktop/session
access or helpers is ordinary best-effort failure; retain selectable text and
never claim copying succeeded on an attempted operation alone. No implicit OSC 52
fallback is selected. Bound helper processes and keep clipboard ownership alive
when the platform requires it.

After Enter, re-read plausible README candidates and detect a real linked image
with the expected image target and Hydragen destination. Accept equivalent
inline/reference Markdown and supported HTML/escaping; respect the developer's
placement anywhere, excluding code/comments. Never overwrite manual edits.

If not detected, briefly warn, offer copy/edit/check again, or allow continuation.
This does not block otherwise successful managed setup, including the explicit
installer; report README insertion unverified rather than complete. The installed
CI check will fail until corrected. Ctrl-C cancels the operation and accurately
reports post-write state; it does not silently mean skip.

### Install only a pinned read-only consistency workflow

Stored-text setup adds a thin dedicated caller at
`.github/workflows/hydragen-badge.yml`, of a public Hydragen reusable workflow
at a full SHA corresponding to a version-tagged recipe release. The recipe picks
an exact published Hydragen Cargo version and uses `cargo install ... --locked`.
Cargo compilation on the runner is acceptable; a Hydragen source checkout,
committed binary, separate renderer, or new helper package is not needed.
Published distribution and recipe availability are shipping gates, not permission
to publish during this task.

The maintained recipe path is `.github/workflows/hydragen-badge-check.yml`.
Caller job name `Hydragen badge` and reusable job name `Check declaration`
produce the stable required context `Hydragen badge / Check declaration`.
These are selected implementation contracts, not assertions that a published
tagged recipe/tool reference is already available.

CI calls `hydragen repo check badge` and does not fix drift. Developers run
`hydragen repo refresh badge` and include README and layer manifest changes in
the same PR. Public dynamic setup gets no checker or writer.

Run PR checks without path filters, default-branch push checks, manual dispatch,
and `merge_group` checks. Keep the relevant validator unconditional; a skipped
job reporting success is not validation. Avoid hardcoded default-branch drift
and do not assume event branch filters accept live expressions.

Use ordinary `pull_request`, not `pull_request_target`, explicit `contents: read`,
no inherited secrets, and no persisted checkout credentials. Install only trusted,
fixed published tooling in a trusted toolchain/environment outside PR-controlled
execution context; do not run repository actions/scripts or derive executable
selection from PR data. Treat source/configuration as bounded untrusted data,
not shell or workflow expressions. Existing fork approvals/Actions policies still
apply and are never changed by the installer.

Do not overclaim reproducibility from `--locked`; verify packaged lockfile/Cargo
behaviour for the selected toolchain. Pin nested executable actions as well as
the outer workflow. Keep fixes and dependency pin changes inside reviewed recipe
releases; consumers adopt a newer SHA manually. No updater configuration, latest
checks, upgrade prompt, or silent installed-pin replacement is included.

### Make GitHub enforcement an explicit additive phase

Stored-text interactive initial setup offers
`Make this badge check required on GitHub?`, initially No, with the actual remote
effect explained. Explicit `--require-check` supplies that intent without a generic
opt-in question but does not grant unrelated authority. Public dynamic mode has
no checker; the flag errors rather than silently switching modes.

Complete local setup before remote mutation. With existing authorised `gh` access,
attempt a narrow active repository ruleset for the default-branch role:

- One maintained badge-check context, bound to independently resolved GitHub
  Actions app identity; obtain the expected name from the stable caller/reusable
  job-name contract, not a guessed workflow title or required prior run.
- Default-branch role targeting rather than a hardcoded branch name.
- No added bypass actors, review/PR requirements, merge queue, stricter
  up-to-date requirement, force-push/deletion policy, or edits to existing rules.
- Enable the narrow `do_not_enforce_on_create` exception so initial branch creation
  is possible; subsequent updates must satisfy the check.

Inspect applicable state; reuse an exact satisfied requirement and avoid duplicate
rules. A same-name ruleset is not proof of ownership. Never overwrite conflicting
or organisation policy, drop app binding on failure, broaden access, change
visibility, or enable Actions. Plan/permission limitations are errors, not proof
the rule is unnecessary. Disclose that checks also constrain direct pushes.

Do not require a successful prior run, a workflow already merged to default, or
two PRs. The onboarding PR can introduce the workflow and matching source/README.
Use the maintained check contract and app metadata to attempt immediate setup.
GitHub documentation leaves uncertainty about never-observed checks: respect an
actual API refusal instead of adding an unrequested bootstrap gate or claiming
guaranteed acceptance. Read back configuration and distinguish
`required check configured` from `workflow execution verified`. App binding
identifies GitHub Actions, not one particular workflow; preserve distinctive
stable job names and document that limit.

### Preserve files and report cross-system partial outcomes

Badge-local resource policy is separate from layer manifest content validity.
The first implementation increments use 64 KiB encoded URL input/output and
32 query pairs, refusing duplicate identity/message/source keys. README and
badge-reporting file reads are bounded at 1 MiB before whole-file allocation,
including a bounded overflow sentinel for files that grow during reading.
README discovery inspects only the three approved locations, at most 512
immediate entries per location and 32 candidates. The structural parser limits
HTML nesting to 64 and tokens to 100,000. Supported automatic Markdown suffixes
are `md`, `markdown`, `mdown`, `mkd`, `mkdn`, and `mdwn`, case-insensitively;
unsupported existing README candidates are preserved, not replaced.
Provider/clipboard limits remain phase-entry obligations before those operations
are implemented.

Pure README placement preparation distinguishes a missing file from an existing
empty file. It reconciles recognised Hydragen badges across the whole document
before choosing an introductory position: a badge in a later section prevents
duplication but does not supply the introductory style or insertion location.
Preparation returns current, creation/edit candidate, typed manual-placement need,
or a distinct conflict/validation/resource/proof failure; it grants no write
authority. Candidate proof checks both unchanged bytes outside the authorised
edit and coherent interpretation of existing Markdown/HTML.

The initial introductory subset covers structurally recognised front matter and
trivia, an opening Markdown H1 or balanced HTML h1, immediate linked-image groups
and safe title-less boundaries. Unsupported or ambiguous placement needs manual
handling rather than broader heuristic searches. Reference definitions are not
image-use positions. Caller-resolved title evidence and an accepted layer-name
fallback apply only to missing-file candidates; this pure increment discovers no
title metadata. Additional placement work is bounded at 16 MiB of aggregate
source visits/copies, 100,000 structural events and four placement-owned full
passes, separately from the shared recogniser's established ceilings.

Offline command root confirmation uses at most 500 ms of aggregate Git execution
and captures at most 64 KiB of stdout and stderr combined, enforcing the byte
ceiling while reading. Commands use fixed read-only arguments and isolate inherited
repository-routing environment variables. They do not inspect origin, authenticate,
open a transport or execute project tools. Child termination, reaping and pipe
draining are bounded; timeout, output overflow, malformed output and unsafe Git
markers refuse the operation. Confirm the invocation directory itself as an
ordinary or linked working-tree root rather than redirecting a nested invocation.

Local badge-origin inspection extends that same inspection context to at most
three fixed queries: root confirmation, NUL-framed raw origin/rewrite evidence,
then all effective origin fetch URLs. The 500 ms execution deadline and 64 KiB
capture ceiling are shared across queries; the final 100 ms cleanup
acknowledgement is not multiplied by query count. No later query starts after a
failed observation or incomplete cleanup.

The shared pure repository parser retains its existing strict acceptance and
full host/owner/repository identity. Badge inspection independently requires
GitHub.com; author discovery keeps its existing host/account, process and ranking
policies. A safe origin identity establishes neither visibility, permissions,
branch/ref nor source accessibility. Raw unsafe evidence is refused before Git
rewrites or URL normalization can conceal it, and is not retained in diagnostics.

Provider preparation admits at most 256 KiB of response body, 32 KiB of headers
and 16 KiB of stderr per request, with 1 MiB aggregate capture. It uses at most
one fixed `gh` GraphQL request followed by one anonymous REST fallback, with no
retries or metadata pagination. Preparation lives at most 15 seconds; actual
foreground waiting is at most five seconds including cleanup, and each child
gets at most three seconds within remaining budgets. Cancellation/freeze stops
unneeded work; incomplete cleanup forbids fallback.

This policy trusts stock `gh` as an existing authenticated helper. Its internal
response buffering is not bounded by Hydragen's capture ceiling, and its stock
redirect-chain policy is not zero redirects. Do not claim a hard helper heap or
network-body bound. Anonymous curl is distinct: HTTPS-only fixed endpoint,
curlrc disabled, no redirects, retries, cookies/netrc/authentication or compression,
with its own connect/total/body controls plus independent capture/deadline limits.
Neither transport exposes raw stderr or follows response-supplied API URLs.

Keep matching identity, positive visibility and ref evidence separate. A nullable
GraphQL branch ref does not invent a branch. A positively observed REST configured
default branch can identify a future public target without claiming that it
exists; explain pending publication. A failed request never proves privacy.

Exclusive badge-file creation uses a private absent-target plan, rechecks safe
ancestors/containment and refuses any later occupant. Candidate bytes are capped
at 1 MiB before creating anything. Errors distinguish no creation, partial file
creation and completed creation; any created directories remain explicit.
Directory preparation is limited to `.github/` and `.github/workflows/`, at most
two directories, and does not delete unknown contents.

Project titles gather direct string declarations from `package.json` `name`,
Cargo `package.name` and Python `project.name` without execution or inheritance,
with 1 MiB safe reads per optional source. Exact-equal usable values corroborate;
different usable values are a conflict, not an ecosystem ranking or silent fallback.
Use the shared literal-title policy, then corroborated repository name or accepted
layer-name fallback only when no usable explicit declaration exists.

Workflow templates remain outside active workflow locations until distribution
is ready. Lexically valid tool/recipe version and full-SHA parameters are not
publication evidence; maintained production availability stays absent. Templates
cover all pushes as a deliberate superset of default-branch pushes, ordinary PR,
manual and merge-group events without skip/path-filter gaps. Trusted installation
precedes checkout and isolates Cargo/tool/target paths and wrappers from PR input.
Recognised existing caller pins are retained; edited/unrelated/ambiguous callers
are conflicts. Fixture rendering does not establish actual GitHub execution.

Pure enforcement planning branches on omitted intent before requiring app or
policy evidence and returns uninspected. Supplied-evidence constructors validate
shapes, scope correlation, bounded enumeration and necessary explicit details;
they do not authenticate responses or replace later transport/permission/freshness
checks. The supported durable-satisfaction subset requires active branch ruleset
coverage of the built-in default-branch role, explicit empty bypass actors,
app-bound maintained context and the creation exemption. Literal classic branch
protection alone is not durable role coverage. Unsupported relevant policy,
same-name altered content, conflicting app binding or incomplete evidence refuses;
unrelated stricter protections are preserved, never rewritten. A Create plan
contains only the narrow additive payload and is not configured-state evidence.

Preflight candidates, symlink ancestors, representability, conflicting targets,
and stale bytes. Preserve unrelated README bytes, existing line endings and
permissions; new README text is UTF-8/LF. Use exclusive creation for new targets
and safe sibling-staged atomic replacement for existing files. No lock, broad
rewrite, automatic merge, multi-file transaction, or unconditional rollback is
promised.

Init completes metadata/format and planned consent before managed writes, creates
the layer manifest exclusively, performs its existing duplicate observation,
then applies the badge plan. Manual editing is the explicit post-write exception,
not a reason to postpone manifest creation or claim cancellation wrote nothing.
Explicit install never rewrites the existing layer manifest.

A preflight optional-init refusal can skip badge work. A failure after writes,
or failure of explicitly requested enforcement, exits nonzero with completed,
unchanged, pending, and uncertain local/remote state. Do not delete the new layer
manifest, roll back manual edits, or recommend rerunning init. A rerun of the
explicit installer can complete a verified partial setup.

If remote creation may have succeeded before a timeout, inspect before another
attempt; never retry creation blindly. If reporting fails after confirmed local
or remote success, say what already changed. Successful unguided operations use
one compact stdout result; guided decisions use one stderr completion. Init keeps
its existing completion, without a duplicate stdout result or product banner.
Use shared diagnostics, styling, opening separation, and escaped data.

### Document adoption and operational boundaries

Add a concise `Show supported Hydragen versions` README section before Development:
meaning/preview, guided and explicit installation, dynamic versus stored-text
privacy, refresh/check, optional enforcement, and focused reference links.
Keep the existing project-status badge header unchanged.

Put full format/style examples, source/ref selection, cache behaviour, manual
handoff, CLI scope/repeats, CI/permission prerequisites, first-run/required-check
limits, private rendering, troubleshooting, and manual recipe-pin updates in
`docs/layer-support-badges.md`. Keep approved artwork terms in `docs/brand.md`.
Explain removing a required rule through normal GitHub administration before
removing its checker; no automatic teardown command is selected.

## Risks / Trade-offs

- Native extraction and caches can differ from local validation. Document scope
  and unavailable states; do not substitute fabricated support.
- Stored-text images disclose the requirement to Shields and require authors to
  refresh before PR checks pass. This consciously replaces local-image privacy
  and post-merge corrective automation.
- Long declarations and social/casing limitations affect presentation. Preserve
  source meaning and fail distinctly on delivery limits, not schema validity.
- CI/tool distribution, private Actions policies, and admin/plan requirements
  can block setup. Installing YAML is not runtime/enforcement verification.
- Immediate required-rule setup can block updates until the first check works.
  Explicit consent, stable identity, creation exception, accurate readback, and
  actionable recovery replace a mandatory two-PR bootstrap.
- Local files plus remote rules are not one transaction. Preserve work and report
  partial/uncertain state; never hide remote failures with local success.
- The feature combines independent responsibilities. Implement in reviewable
  increments using shared helpers rather than a generic provider/renderer framework.

## Compatibility Impact

Affected public contracts include the new command graph/options, command-specific
mutation/network/prompt boundaries, reporting validation, repeat/exit/stream
behaviour, URL/README interpretation, reusable workflow/job identity, guided-init
consent, and separately authorised GitHub settings.

Previously consumers had no downstream badge installer. Afterwards they have
opt-in scoped setup, prompt-free offline refresh/check, optional required-check
configuration, and explicit incomplete/partial outcomes. Existing add and
non-opted-in/flag-only init, existing layer manifest bytes, compatibility syntax,
and ordinary operational gates remain unchanged.

Application must record concrete runtime evidence and uncertainty. Under the
coordinated pre-1.0 policy, it requires neither a per-increment assessment record
nor a version bump; the retired top-level ledger and evaluator must not be
restored. Preserve the separate pending release/publishing integration rather
than treating badge CI as a substitute or publishing authority.

Evidence must cover all formats/declarations/styles, URL escaping/recognition,
offline reporting of declarations excluding the CLI, operation/flag authority,
root targeting, origin/visibility/fallbacks, README locations/markup/manual edits,
quiet repeats, clipboard/waits/cancellation, stale-plan/file safety, actual private
rendering, CI trust/triggers/job identity, immediate ruleset setup/reuse/creation
exception/failures, and unchanged ordinary init/add. Test synthetic API outcomes
and authorised real integration separately; do not claim mocks prove GitHub
accepts an unobserved required context.

## Application Readiness

### Explicit-copy backend boundary

Clipboard preparation is inert. Only an explicit copy choice starts a trusted
platform helper. Send the snippet unchanged as UTF-8 stdin, with no appended
newline, temporary payload file, command interpolation, readback, OSC 52, or
clipboard restoration. Refuse payloads above 128 KiB or containing NUL before
spawning, because some text clipboard APIs cannot represent NUL faithfully.

Use fixed macOS `pbcopy` with a UTF-8 locale, a fixed system Windows PowerShell
invocation with a literal strict-UTF-8 stdin script, or a deterministically selected
foreground Wayland/X11 helper. Do not fall back after a possibly side-effecting
attempt. A plausible display route permits an explicit attempt; SSH presence
alone neither proves nor rules out desktop access.

Bound initial work to two seconds including its cleanup reservation, combined
stdout/stderr to 16 KiB across the whole attempt, and one Linux clipboard-owner
lease to 120 seconds from attempt start. A live helper plus delivered stdin is
only an attempted, unverified copy, not proof of ownership or persistent contents.
Lease expiry may end Linux clipboard availability and must remain observable.

The isolated owner retains the child, stdin writer, capture readers, process
group/job and reaping responsibility. Stop, close and drop share one non-renewing
100 ms cleanup acknowledgement window. If acknowledgement is incomplete, return
bounded uncertainty, retain ownership and prohibit another helper in that
session. These limits do not promise termination of every kernel operation or
containment of deliberately escaping malicious helpers.

Backend fixture tests must not invoke actual desktop clipboard helpers. Native
manual-handoff UI, cancellation wording and production activation are separate
increments. The existing root/provider process helper remains unchanged.

### Enforcement runtime evidence and authority

The private enforcement runtime checks omitted intent before invoking local or
origin suppliers. Fresh managed-readiness checks use private installation
expectations and retained manual authority, not mutable public outcome fields.
An explicitly authorised manual README handoff may remain unverified while
separately requested enforcement proceeds; preserve that warning. Genuine
conflicts, changed layer state, invalid callers and unsafe paths still refuse.

Use API version `2026-03-10` for this runtime, deliberately following the
currently available primary documentation. During planning, GitHub's documentation
displayed that version even for links requesting `2022-11-28`; version-specific
older evidence was not established. Do not change metadata discovery's existing
API version incidentally. Missing permission-sensitive bypass data or creation
exemption evidence remains incomplete regardless of version.

A classic-protection `404` alone is unknown. A fresh fixed branch request may
corroborate absence only with `200`, the exact configured default-branch name
and explicit `protected: false` for the matched repository. `protected: true`,
missing data, contradictions and absent/unborn branches remain incomplete.
This increment therefore does not establish immediate empty-repository
onboarding; it does not introduce a product requirement to create a branch or
complete a prior workflow run.

Bound the phase to 30 seconds, each request to five seconds, and explicit
dispatches to 16. Collections have at most two 100-entry pages and eight relevant
details. Admit at most 512 KiB body, 32 KiB headers and 16 KiB stderr per request,
with an 8 MiB aggregate cap. Cleanup acknowledgement uses 100 ms within the
applicable deadlines. Preserve three dispatches, 15 seconds plus 100 ms, and
1,728 KiB aggregate headroom for final repository recheck, creation and readback.
If complete evidence cannot fit, refuse explicitly rather than drop evidence or
raise limits. These are admitted-byte and explicit-dispatch bounds, not limits
on stock `gh`'s internal memory, redirects or wire requests.

Only private invocation-bound authority can dispatch the maintained additive
payload. Recheck matching repository ID, identity, default branch and admin
evidence, then fresh managed local readiness, before POST. Send exact JSON of at
most 64 KiB through owned stdin, not argv. The writer participates in stop,
termination and cleanup acknowledgement. Existing null-stdin process calls
retain their behaviour. Repository admin and accepted-permissions headers do
not prove all token grants; preserve actual API refusal without auth probes or
expanded permissions.

Consume authority once and treat a mutation as possibly dispatched from possible
helper spawn, not only after stdin delivery. Decode `201` separately and
immediately read back the created numeric ID through a fixed endpoint. Only
matching fresh policy establishes configured creation. Acknowledged creation
without valid readback is unverified; ambiguous dispatch/cancellation/cleanup is
uncertain. Neither permits blind retry. Configuration always leaves workflow
execution unverified, and local write state remains separate.

### Automatic coordinator increment

The private coordinator consumes completed metadata; this increment starts no
lookup, wait, init flow, manual handoff or enforcement work. Select delivery from
matched identity, positive visibility, the actual layer manifest format and
observed/configured branch evidence. Non-public and public JSONC use stored text.
Other public formats use dynamic delivery when a usable ref exists. Missing
public ref evidence requires a separate explicit fallback grant; unknown
visibility never grants permission to expose source or assume stored-text mode.

Keep production unavailable on missing distribution, and explicitly frontend-
incomplete even if distribution later becomes available before interaction is
connected. Guard before current-directory resolution and direct dispatch.
Private fixture functions accept lexical release parameters without converting
them into publication evidence or exposing a flag/environment bypass.

Use a bounded operational preview followed by aggregate preparation. A read-only
prepared-layer snapshot getter permits exact agreement checks on selected path,
format, bytes and declaration before disclosure or execution. A changed
observation refuses; it must not retarget the plan or combine an old source URL
with newly observed content. Retain both discovery observations and existing
execution-time rechecks. This is not a reservation.

Construct public sources at the fixed HTTPS raw GitHub host using
`owner/repository/refs/heads/branch-segments/layer-filename`. Preserve branch slash
separators and encode each original segment's UTF-8 bytes, including literal
percent and delimiters. Do not normalise Unicode, decode the emitted branch,
invent a commit pin or use a response-supplied URL. Separate bounded iterative
escaped-traversal/separator checks from construction. Route-safety refusal is
not a claim that the Git branch syntax is invalid.

GitHub's own
[raw client](https://github.com/github/github-mcp-server/blob/main/pkg/raw/raw.go)
and [mocked tests](https://github.com/github/github-mcp-server/blob/main/pkg/raw/raw_test.go)
provide primary evidence for slash-preserving explicit-ref construction, not
live service proof for Unicode or literal-percent routes. Keep that integration
gap explicit.

Only unambiguous automatic plans execute in this increment. Missing fallback
consent, manual decisions, and requested enforcement that the frontend cannot
yet finish refuse before writes. Require successful structured disclosure
delivery before consuming the aggregate plan. Execution errors preserve actual
state and never become optional badge skips. Internal schema setup failures stay
fatal and distinct from attributed content refusals.

### Narrow best-effort placement projection

Keep `PlacementAuthority::TryAddingAnyway` independent from manual handoff.
Existing `plan` remains automatic-only; `plan_with_authority` shares its internal
pipeline and work budget. The only initial projection is a standalone flat-style
badge paragraph before a successfully parsed root Markdown blockquote whose span
starts at byte zero. Use two native LF or CRLF line endings after the snippet.
Do not insert inside the quotation or infer its presentation style.

Require complete successful recognition across every plausible README, no
existing support badge, an unambiguous supported target, uniform line endings,
and a parsed opening blockquote with no preceding metadata, comment, reference
definition or HTML wrapper. Unsupported candidates or other global manual
reasons prevent this projection. Incomplete recognition, mixed line endings,
unterminated constructs, ambiguous filenames, conflicting title evidence and
other introduction shapes remain manual-only. Known badge/source/mode conflicts
remain hard refusals.

Opaque `ProjectedInsertion` evidence records the fixed `0..0` insertion,
replacement and candidate, snippet/style, native line endings, original reason,
projection policy and structured disclosure. Require the existing target check,
structural/reference preservation and exact outside-edit byte proof. Use the
same 16 MiB work, 100,000-event, four-pass and 1 MiB source/candidate limits;
never reset budgets after ordinary placement declines. Resource/setup/proof
failures remain typed errors rather than successful manual fallback.

Aggregate installation takes a separate placement-authority field, defaulted
mechanically to automatic-only in existing callers. A distinct prepared
best-effort replacement uses the same snapshot/file executor and all existing
governing, inventory, path, caller, receipt and footprint checks. Callers must
deliver its specific projection/duplicate-risk disclosure before execution.
Try authority grants neither another insertion position nor manual authority.

Successful writing records the actual updated README but initially retains a
best-effort, unverified result and private attempt provenance. A separate fresh
read-only verification may establish currentness without rewriting content or
erasing how insertion occurred. Do not extend enforcement's accepted
manual-unverified rule merely because try authority was supplied.

### Native post-write manual handoff

This private increment consumes an actual successful installation, borrows the
existing guided session and owns an inert clipboard session. It adds no command
dispatch, provider work, init sequencing, pre-write consent or remote work.
Only the privately retained actually executed manual branch can supply the
opaque handoff view; granting manual authority to a request that completed
automatically is insufficient. The view exposes original paths, exact snippet,
bound verification expectations and managed checker context. It is not proof
of current filesystem state or workflow execution.

Show insertion intent, exact escaped paths and the complete selectable snippet.
Preserve LF and paired CRLF; refuse bare CR, other control characters, DEL/C1 and
terminal escapes rather than sanitising different copy text. Do not truncate or
insert hard wraps. Native copy confirmation starts at No. Poll before showing
the clipboard-start indicator; show it only for actual pending work under the
backend's existing deadline. Consume ordinary keys actually observed during the
wait, clear the indicator and restore the terminal before another prompt.
Do not promise a universally race-free purge of terminal input.

Enter performs only fresh read-only verification. Missing, stale or ordinary
uncertain results offer Continue unverified, initially selected, Edit/check
again, and explicit copy retry. Omit retry and explain when cleanup prevents a
safe attempt. Show definite stored-text checker consequences for missing/stale
content, qualified consequences for uncertainty, and no checker claim for
dynamic setup. Definite conflicts, unsafe paths, changed governing state, setup
or resource failures remain errors.

Every exit explicitly closes clipboard ownership and retains its final
observation. Copy failure or uncertain cleanup does not make an independently
verified README unverified or invalidate completed local work. Return original
installation/write history, latest verification and copy state separately.
No successful operation outro is emitted in this increment.

Preserve original terminal/input failures together with fixed optional indicator
clear, terminal restore and cancellation-feedback failures. Rich guard
constructors must retain the original entry/write error even when their cleanup
also fails; legacy author adapters retain existing signatures and behaviour.
Keep one raw-mode/input owner, the existing native spinner and exact platform
restoration. Infallible spinner API output is not fully observable.

Native cancellation requires fresh theme observation plus a bare interruption,
or directly observed Escape/Ctrl-C during foreground waiting. Unexpected
interruption remains an error. Stop copying, attempt all terminal cleanup, and
deliver one fallible “Support badge setup cancelled.” with actual managed paths
and “Manual README edits were not undone.” Mark feedback delivered only after
success; restoration failure cannot become clean reported cancellation.
Never reuse pre-write no-change wording or overwrite manual edits.

Validation uses scripted private copy/verification seams, real temporary README
verification, and bounded native PTYs at 88/40 columns with styled/NO_COLOR
output. The intentionally ignored child driver is exercised by parent tests,
not a release route. Real Windows console/clipboard behavior remains separate.

### Explicit-install decision context

The first explicit-frontend slice adds advisory Try evidence, retained aggregate
observations and cached read-only context only. It adds no prompts, waiting,
execution integration or production entry.

`TryOffer` has private fields exposing only the supported projection policy and
original manual reason. Compute it from the already parsed ordinary pipeline
and shared opening-blockquote predicate under the same work budget. It contains
no candidate or authority and does not promise that later projection preparation
will succeed. Propagate it through a read-only manual-handoff getter only when
global recognition is complete, no support badge exists, the target is
unambiguous, and the matching introduction reason is the only manual reason.
Preserve every fenced-block and other projection exclusion.

Aggregate `Preparation` retains an optional read-only existing-layer snapshot
from its actual bounded load, including later `ManualRequired` failure. Share
that snapshot with a successful plan using `Arc`, without duplicating bytes or
performing another read. Prospective init has no existing-layer snapshot.
Before accepting a successful plan or a decision-producing failure, bind the
original context/preview/snapshot roots, selected and snapshot paths, format and
exact bytes. Successful plans additionally bind declaration. Missing evidence
refuses; it never authorises another choice or a silent new preview.

Bundled setup failures keep fatal precedence. An unrelated hard failure remains
its attributed refusal rather than becoming a hint-bearing decision. Retain
discovery independently of success and preserve known hard causes if a changed
observation is also reported.

The private local observation contains root, validated origin, operational
preview and original repository identity. Completing it with finished metadata
starts no lookup or filesystem work. Later preparation reuses those facts and
performs fresh aggregate checks without restarting origin/provider discovery.
Choices borrow their one context and keep public-fallback, manual and Try
authority distinct. Facts or offer hints never manufacture grants. Existing
automatic adapters reuse the shared path with automatic-only choices.

Later explicit controls have two agreed outcomes: declining the separately
disclosed public fallback is an actionable nonzero refusal without writes, not
success or Ctrl-C cancellation; Try becoming unavailable may lead to fresh manual
consent, never silent escalation or a Try loop. Changed bound observations and
hard proof/setup/resource/safety failures stop instead. Both production gate
states remain closed until the full frontend is connected and reviewed.

### 14B freeze draft: interrupt ownership, metadata wait and pre-write choices

**Review status:** The exact freeze has been approved by oracle review and 14B1
implementation separately authorised. Oracle review also approved the minimal
provider cleanup-evidence extension below before code or dependency edits.
This approval is not implementation evidence or authorisation for 14B2.
Keep production dispatch and both installation availability gates unchanged.
This slice returns preparation, not execution. It adds no init integration,
post-write handoff call, enforcement offer/evidence, dependency installation,
publication, or repository mutation. `--require-check` remains the typed
`EnforcementFrontendIncomplete` pre-write refusal, not an executable result.

Split implementation review into **14B1**, interrupt ownership plus cancellable
local inspection and coherent metadata status, then **14B2**, native wait and
pre-write choices. This separates process-wide signal policy from terminal and
consent work. Only 14B1 has separate implementation authorisation; neither
increment completes the umbrella checklist by itself.

#### Private ownership and proposed interfaces

Keep signal policy in binary-private `src/badge_interrupt.rs`, preparation
status in `src/badge_preparation.rs`, and the interview in
`src/interaction/badge_install_flow.rs`. Reuse the accepted
`interaction::foreground_wait` raw-mode, indicator and cause-preserving cleanup
pieces. Do not build a generic process/signal framework or change author lookup.

The following signatures are the proposed contract, not existing code. All
fields and constructors remain private except the listed binary-private entry
points; no release environment protocol or caller-selected deadlines are added:

```rust
enum InterruptBaseline {
    UnixApplicationOwnedDefault,
    WindowsApplicationOwnedStartup,
}

impl InvocationInterruptOwner {
    fn register(baseline: InterruptBaseline)
        -> Result<Self, InterruptSetupFailure>;
    fn begin_read_only_helpers(&self)
        -> Result<ReadOnlyHelperPhase<'_>, InterruptSetupFailure>;
    fn signal_requested(&self) -> bool;
}

impl ReadOnlyHelperPhase<'_> {
    fn cancellation_requested(&self) -> bool;
    fn finish_after_stop(self, stopped: HelperStopObservation)
        -> InterruptDisposition;
}

enum PreparationStatus {
    Pending,
    Complete(badge_provider::MetadataOutcome),
}

impl badge_preparation::Preparation {
    fn status(&self) -> PreparationStatus;
    fn wait_for_change(&self) -> PreparationStatus;
    fn freeze_complete(&self) -> Option<badge_provider::MetadataOutcome>;
    fn begin_foreground_wait(&self);
    fn cancel(&self) -> badge_provider::MetadataOutcome;
}

fn prepare_explicit_input<'inv>(
    root: &Path,
    request: badge_install::ExplicitRequest<'_>,
    owner: &'inv InvocationInterruptOwner,
    interaction: ExplicitInteractionPolicy,
    output: &InvocationOutput,
) -> Result<PreparedExplicitInput<'inv>, ExplicitInputFailure<'inv>>;
```

`InterruptBaseline` is a checked application-startup contract, not a flag that
makes unknown process state safe. `register` verifies what the platform exposes
and refuses missing startup evidence. Failure types distinguish unsupported
baseline/disposition/mask, registration, cancellation, and cleanup uncertainty.
Only one helper phase may be active per owner; nested/overlapping entry refuses.
Platform-inapplicable baseline variants refuse. Startup proof is supplied only
by the private application-owned caller, never CLI/environment/user input.
`HelperStopObservation` is opaque evidence from the owned runner/preparation,
including acknowledged or uncertain cleanup, not a caller-supplied success bool.
Finishing a phase requires every started helper lane to have been stopped;
uncertain acknowledgement remains uncertain and prevents another helper phase.

`PreparedExplicitInput<'inv>` owns `badge_install::PreparedExplicit`, typed
`UsedExplicitDecisions`, and `Option<GuidedSession>`, and borrows the invocation
interrupt owner. The existing prepared value retains
`OriginalRepositoryIdentity`; the wrapper must not reconstruct identity from
later metadata. `ExplicitInputFailure<'inv>` retains the same owner borrow,
discoveries, typed cause, pre-write state, and separate cleanup/reporting failures.
`ExplicitInteractionPolicy` has only `Native` and `Disabled` states, selected by
the shared terminal/CI/noninteractive rules, not by colour or a fixture override.
`UsedExplicitDecisions` stores the final consumed
`ExplicitPublicFallbackAuthority` and `ExplicitReadmeChoice` plus whether a
chosen Try required the one fresh manual confirmation. It is reporting state,
not a grant accepted by a different context.
Used decisions record only actually consumed public fallback and README choices,
not offers, discarded choices, or authority transferable to another context.
There is no self-referential stored `ExplicitChoices`: each preparation borrows
the one cached context locally. These types expose no execution method in 14B.

The invocation retains the owner through shutdown, including error reporting.
If a future caller instead transfers ownership into a result/error, it must
transfer the complete lifetime obligation. Dropping a phase/result must not
unregister actions or free callback-visible state. Every transition before a
question, prepared return, or future execution checks the monotonic signal latch.
Future execution must recheck it even after a successful prepared return.

#### Unix normal-interrupt policy

After separate implementation authorisation, add only a direct Unix dependency
`signal-hook = { version = "=0.3.18", default-features = false }`, reusing the
existing locked version without refreshing dependencies. Use its safe flag APIs,
not a handwritten Unix signal handler, iterator, input thread, or signal thread.

Before the **first helper, including local origin/root Git**, require
application-owned initially default SIGINT, no competing registration, and
established unblocked delivery for invocation-owned threads. Query disposition
with read-only `sigaction(SIGINT, NULL, &old)` and the relevant startup mask.
Ignored, custom, blocked or unprovable state refuses without helper spawn.
An already installed registry handler is not automatically a supported default.
A query of the current thread cannot prove arbitrary other threads' masks;
startup ownership must establish the rest. Do not change a mask/disposition to
manufacture support. Register before invocation workers; later uncoordinated
registration or mask changes are outside the supported contract.

Use `Arc<AtomicBool>` flags `inactive_default`, initially true, and
`signal_requested`, initially false. Register SIGINT actions in this order:

1. `flag::register_conditional_default(SIGINT, inactive_default)`.
2. `flag::register_conditional_default(SIGINT, signal_requested)`.
3. `flag::register(SIGINT, signal_requested)`.

Retain every successfully installed action and its state until shutdown, including
partial registration failure. Never use `unregister` as runtime restoration.
The first installed action provides inactive default emulation while the
remaining actions are registered; a registration error starts no helper.
Activate cooperative ownership only once registration is complete.

An active handler evaluation records a request. A **later handler evaluation
that observes the request already set** emulates default termination. These
ordered actions are not an atomic delivery counter: do not promise termination
on every second physical Ctrl-C or every second delivered signal. Signals may
coalesce and handler evaluations may overlap. `signal_requested` is never reset
and is distinct from expiry, Escape, native Ctrl-C keys and worker-stop tokens.
Never set that latch merely to cancel a worker or simulate a signal.

Keep cooperative ownership active during all read-only owned-helper work and
cleanup. Ordinary control flow observes the latch, cancels owned work, and
retains its bounded stop result before returning. On normal phase exit switch
to inactive default emulation; retain the actions for the invocation lifetime.
Phase changes and separate flag actions are not an atomic signal boundary.
Retained cancellation evidence must survive a boundary race; it cannot become
execution eligibility merely because preparation finished first.

Inactive default emulation and a later forced interruption are **abrupt**:
they do not promise destructors, cleanup, terminal restoration or feedback.
`emulate_default_handler` is async-signal-safe but resets/re-raises with the
documented short competing-handler race and abort fallback. This is not previous
handler restoration or arbitrary custom-handler passthrough. SIGKILL likewise
cannot guarantee owned-child cleanup. Unacknowledged kernel termination remains
typed uncertainty rather than a clean cancellation claim.

Primary contracts:
[unregister warning](https://docs.rs/signal-hook/0.3.18/signal_hook/low_level/fn.unregister.html),
[conditional default](https://docs.rs/signal-hook/0.3.18/signal_hook/flag/fn.register_conditional_default.html),
[flag registration](https://docs.rs/signal-hook/0.3.18/signal_hook/flag/fn.register.html),
[ordered interrupt pattern](https://docs.rs/signal-hook/0.3.18/signal_hook/flag/fn.register_conditional_shutdown.html),
[default-emulation qualification](https://docs.rs/signal-hook/0.3.18/signal_hook/low_level/fn.emulate_default_handler.html),
[coexistence/mask limits](https://docs.rs/signal-hook/0.3.18/signal_hook/index.html#limitations),
and [read-only sigaction](https://pubs.opengroup.org/onlinepubs/9799919799/functions/sigaction.html).

#### Windows console-control policy

Use a separate typed `PHANDLER_ROUTINE` through the existing `windows-sys`
`SetConsoleCtrlHandler` surface, not signal-hook's Windows CRT behaviour.
The supported private baseline is an application-owned startup with the new
process's default-only handler list and no later unknown registration.
Custom handler lists are not inherited from the parent. The inherited ignore
attribute is not queried or altered: registration success is not proof that
Ctrl-C will be delivered. Unknown caller context refuses before any helper.
This logical startup contract is approved; native Windows runtime behaviour
remains unverified.

Register a non-null callback before helpers. Its state remains valid to shutdown,
including partial failure and callbacks in flight. While active, the first
atomic `CTRL_C_EVENT` or `CTRL_BREAK_EVENT` request returns TRUE. Inactive or
subsequent interrupt callbacks return FALSE, delegating to remaining/default
handlers, **not guaranteeing termination**. Return FALSE for other event kinds.
The callback only inspects phase state and atomically latches the request; it
does not render, read input, allocate, lock, stop children or wait for cleanup.
Do not enumerate/replace arbitrary handlers, attach/allocate/free a console,
call the NULL ignore-control form, or claim previous-handler restoration.
Keep registration to shutdown; runtime removal and callback-state reclamation
would require a separate reviewed protocol. Native input modes still belong
solely to the foreground interaction guard.

See Microsoft's [handler registration/ordering and ignore attribute](https://learn.microsoft.com/en-us/windows/console/setconsolectrlhandler)
and [callback threading and return semantics](https://learn.microsoft.com/en-us/windows/console/handlerroutine).

#### Cancellable origin inspection and cached-context sequence

14B1 adds only a narrow cancellation-aware adapter around existing
`badge_repository`/`badge_root` inspection. Proposed signatures:

```rust
badge_repository::inspect_cancellable(
    directory: &Path,
    phase: &ReadOnlyHelperPhase<'_>,
) -> Result<GitHubOrigin, CancellableOriginError>;

badge_root::InspectionContext::query_cancellable(
    &mut self,
    directory: &Path,
    query: Query,
    phase: &ReadOnlyHelperPhase<'_>,
) -> Result<Captured, CancellableInspectionError>;
```

Keep existing non-cancellable callers unchanged. Reuse the same fixed queries,
safe-origin parsing, routing isolation and process ownership. Check cancellation
before each possible spawn and during bounded receive/stop handling; never map
observed cancellation to unavailable/timeout. Preserve the shared 500 ms
execution and 64 KiB capture limits and existing final 100 ms cleanup bound.
Do not renew budgets between queries, add transports, or make a generic runner.
Cancellation closes the lane, attempts cleanup and prevents another query.

14B2 passes the cancellable origin supplier and existing operational layer
preview to `badge_install::inspect_explicit_local_with`. Only after both succeed
may it start one `badge_preparation::Preparation` from the validated origin.
Pass its frozen outcome to `LocalExplicitObservation::complete_metadata`,
which performs no I/O. Prepare with `prepare_explicit(request,
context.automatic_choices())`. Use `ExplicitPreparation::{Ready,
NeedsPublicFallback, NeedsReadmeDecision}` as typed branches; never parse English.
Retain all discoveries even on refusal. No later choice restarts local origin,
preview or provider discovery.

Re-preparation uses the same `ExplicitReadOnlyContext` and context-borrowing
`ExplicitChoices` builders. Preserve 14A's original-root, selected-path, format
and exact-byte binding for successful and decision-producing attempts, including
the snapshot from failed aggregate preparation. Successful plans additionally
bind declaration. Missing/changed evidence refuses rather than silently taking
a new preview. Fatal setup precedence and attributed hard causes remain intact.

#### Coherent metadata completion and deadlines

14B1's approved scope also includes private per-lookup evidence plumbing in
`badge_provider.rs`. Register each of the existing fixed requests before its
owner can spawn. Record acknowledgement at the actual request-owner boundary,
before result delivery, only at the strength of the existing owned runner's
contract. Cleanup failure, disconnect, panic, result publication and worker
completion are not acknowledgement. A definite pre-spawn failure may establish
no owned work. Close dispatch separately; an empty tracker while dispatch is
open is not proof that work cannot start. Metadata outcome selection, including
terminal outcomes overriding cleanup errors, remains unchanged.

Opaque evidence binds lookup/preparation and phase identity, dispatch closure,
every registered request, and acknowledgement by the one existing stop cutoff.
Tracker mutation/constructors are private. Late acknowledgement may update
observed facts, never erase a frozen missed-cutoff uncertainty or permit reuse.
There is no renewed allowance, extra request, provider policy change or claim
of universal process-group absence. Fixtures must cover cancelled/expired
unacknowledged work, result-without-ack, acknowledged cancellation, register/close
races, abandoned/disconnected receivers, sticky late completion and foreign
evidence refusal.

Implement status under the existing shared lock/condition variable. Published or
frozen completion wins over later wall-clock expiry: an already completed usable
result remains usable after a UI delay. Expiry can transition only Pending.
`freeze_complete` returns None for Pending without cancellation or cleanup;
spurious wakes and ordinary polling never manufacture `Cancelled`.

`status` returns frozen outcome, then published completion, then transitions a
still-pending expired operation to Expired, otherwise Pending. Publication also
checks the backend stop boundary before accepting a late result. The result and
freeze ordering is lock-protected. Explicit `cancel` freezes Cancelled if not
already frozen, even if an unfrozen result was published; an earlier completed
freeze remains immutable. The invocation's signal latch is still checked
separately, so a frozen successful metadata result cannot erase cancellation.
Expiry and deliberate cancellation competing for an unfrozen state follow the
same first-freeze rule. Stopping unneeded work after an operational failure
must preserve that failure, not reclassify it as deliberate cancellation.

`wait_for_change` waits on the condition variable for at most a fixed internal
20 ms interval, capped by the backend stop boundary, then re-evaluates status.
It takes no caller timeout or deadline and tolerates spurious wakes. Silent
callers check the signal latch between these bounded waits. Interactive callers
alternate bounded event polling and status observation; they never block on an
unbounded condition-variable wait or join an owner lane.

Preserve metadata's 15-second lifetime and once-only 5-second foreground budget.
Start foreground timing only at actual need, only if still pending. Reserve
the 100 ms cleanup allowance **inside** the minimum of those deadlines, not as
an extra foreground allowance. Reuse one cutoff for expiry/cancel/drop; never
restart it. Retain cleanup uncertainty and start no further provider request
after cleanup failure. Do not alter the separate local-inspection bounds above.
14B1 also exposes
`Preparation::stop_observation(&self) -> Option<HelperStopObservation>`: None
means stopping has not completed its bounded observation, not successful cleanup.
`Preparation::stop_for_failure(&self) -> HelperStopObservation` closes publication
and stops work under the same cutoff without manufacturing a user-cancellation
outcome. Retain these observations after cancel, expiry, completion and failed
terminal setup; they feed phase completion and failure reporting.

#### Native waiting and pre-write consent

Check completion before raw mode and again before indicator creation. Add
`WaitLabel::BadgeMetadata` with `Finding repository metadata…`. Use a narrow
foreground guard with the accepted primary/cleanup failure structure. Show an
indicator only for actual pending work, never for ready results or behind a
prompt. Escape/Ctrl-C observed by the foreground cancels preparation, not the
signal-request latch. Consume only ordinary keys actually observed during the
wait, including Enter; do not flush terminal input or promise race-free handover.
Clear and restore before a question/diagnostic. Unexplained Interrupted remains
an operational failure, not cancellation.

CI, any redirected standard stream, or `--non-interactive` permits only silent
bounded explicit preparation: no questions, raw mode, indicator, event/stdin
reads, piped answers or terminal reopening. A needed choice refuses before
writes. Colour does not affect that policy.

Create one lazy `GuidedSession` only for an actual question and retain it in the
prepared result. A metadata-only wait is not a guided interview or completion.
Before native questions, helpers have completed/stopped and the interrupt
adapter is inactive. Cliclack owns raw-key cancellation with fresh per-control
observation; no second reader/waker is added. External OS interruption during
native prompts follows abrupt Unix default emulation or Windows delegation,
not a promise of native cancellation feedback/restoration.

For a typed public fallback requirement, explain the unavailable dynamic ref,
stored-text Shields disclosure, added read-only workflow, and local refresh/check
responsibility. Ask default No. Decline is an actionable nonzero no-write refusal,
not success, skip or user cancellation. Do not offer fallback for unknown privacy.

For `NeedsReadmeDecision`, borrow `handoff.try_offer()` as advisory evidence only.
With an offer, show Manual insertion initially selected and Try adding it anyway,
explaining the supported standalone placement and duplicate risk. Without an
offer, use default-No manual-handoff confirmation. These are not filename/title/
position menus. Public fallback, Manual and Try authority never imply one another.
Use only context-scoped `with_public_fallback_authority`/`with_readme_choice`
updates and perform fresh aggregate preparation. If the one chosen Try becomes
unavailable for an ordinary manual reason, permit one fresh default-No manual
confirmation, never an implicit manual grant or another Try. Hard stale,
proof, resource, setup and safety failures stop without further offers.

#### Planned evidence and acceptance gates

14B1 fixtures cover status publication/freeze/cancel/expiry ordering, usable
completion after UI delay, spurious wakes, non-renewing deadlines and cleanup.
An isolated `cfg(test)` child driver registers the actual Unix adapter and uses
fake owned helpers only, never Git/provider/network programs. Parent-driven
normal SIGINT cases cover origin-stage and metadata-stage cancellation, stop
before return, inactive default behaviour after return, partial registration
failure, ignored/custom/blocked/unprovable startup refusal before first spawn,
and phase-edge retained cancellation. Later-handler forced interruption and
SIGKILL cases must not assert successful cleanup; signals are not exact counters.
Use bounded parent waits, capture and fixture cleanup so failed tests do not
leave cooperative fake children behind.

Windows coverage is private callback/state-machine testing plus cross-target
compilation: first active TRUE, later/inactive FALSE, other-event delegation,
unknown startup refusal and retained state. It is not real console execution,
proof of Ctrl-C delivery under inherited ignore, or guaranteed forced termination.

14B2 fixtures cover one provider start, one foreground-budget start, no fake ready
wait, expiry distinct from cancellation, no input in disabled interaction, exact
context/snapshot binding, RequireCheck refusal, scoped grants and the one bounded
Try-to-manual transition. Bounded parent-driven native PTYs at 88/40 columns,
styled/NO_COLOR, cover defaults, Enter during wait and handover edges,
Escape/Ctrl-C, exact restoration and primary plus cleanup/output failures.
No test fixture becomes a release selector. Every flow preserves layer manifest,
README, workflow and repository settings. These tests remain planned, not run.

#### Compatibility Impact

This freeze changes planning documents and adds the explicitly requested
assessment only. Current consumers still see the same closed install gates;
init/add/check/refresh, persisted data, automation and dependency files are
unchanged. Impact for this documentation-only record is `none`, not a claim that
future signal/interaction implementation has no compatibility consequences.
The assessment described here was a historical planning action, superseded by
the coordinated retirement below. 14B1/14B2 still require actual implementation
evidence after authorisation: review the direct dependency, platform refusal
baseline, streams, cancellation/exit states, helper lifecycle and consent
boundaries. No version bump or support-policy change is made here. No
code/dependency edits, builds, tests, PTYs, helper/provider runs or signals were
authorised or performed for this draft.

#### 14B2 authored input boundary — review and execution pending

The inactive `interaction::badge_install_flow` now owns explicit read-only
preparation and pre-write consent. Its fixed production suppliers use cancellable
origin inspection once, one operational preview, and one phase-enrolled metadata
preparation. It preserves actual lookup stop evidence, closes the helper phase
before questions, and refuses poisoned or uncertain ownership. RequireCheck
remains an early unfinished refusal with no helper or offer.

`wait_for_metadata` accepts an already-started `Preparation`, interrupt owner,
interaction policy, presentation and invocation output. It returns frozen
metadata plus actual `LookupStopObservation`, or a cause with stop and terminal
cleanup evidence. It neither starts discovery nor owns a session, theme,
introduction, phase completion or outro. Ready results bypass terminal work;
disabled interaction uses only bounded condition-variable waiting. Native wait
uses the accepted foreground guards with `WaitLabel::BadgeMetadata`. Observed
keys, OS requests, expiry and worker stops remain distinct.

Shared `public_fallback_control` and `readme_control` borrow the caller's existing
`GuidedSession` and return choices without constructing context-specific grants.
They contain the badge-specific explanation/default-No confirmation and
Manual-first/Try selector. The explicit caller binds these replies to its cached
`ExplicitReadOnlyContext` and permits only the agreed transitions, at most four
preparations. Try becoming unavailable permits one fresh manual confirmation;
hard failures do not become offers. No init flow is connected. Future guided
init is planned to start badge metadata only after format selection, avoiding
active helper phases behind another prompt; overlap is optional, not required.

`PreparedExplicitInput::into_parts` retains the existing opaque `PreparedExplicit`
carrier, binding its aggregate plan, disclosure and original identity together.
The other parts carry used decisions, discoveries, optional session,
interrupt-owner borrow, original intent and interaction policy. This matches
the separately authored 14C1 consumer's prepared-value/retained-context boundary
without adding an execution call. `PreparedExplicit` adds only corresponding
read-only/consuming accessors, not an executor.
`GitHubOrigin` derives Clone so the validated origin can be retained in the
cached observation and copied to preparation without another lookup. Failure
causes distinguish decline, required interaction, observed cancellation,
preflight/start/terminal failure and cleanup uncertainty. Cancellation reporting
is once-only and cannot claim clean cancellation after failed cleanup.

The prospective-init backend module is registered in `badge_install.rs` at the
orchestrator's request; its separate source ownership and validation remain
independent. Test-only synthetic interrupt-owner seams were handed off before
14C2 took interrupt-module ownership. Production gates, main dispatch, executor,
clipboard and enforcement remain unchanged. Source/fixture authoring and
standalone rustfmt are not compilation, test or Windows runtime evidence.

#### 14B1 implementation status and coordinated workflow update

On 31 December 2026, 14B1 source and fixture authoring reached independent review.
It is not compiled/tested evidence or authorisation for 14B2. The earlier
provider-evidence boundary was resolved by the explicitly approved minimal
extension; metadata outcome selection and provider policy remain unchanged.

The actual evidence API is deliberately two-stage:
`Preparation::stop_observation() -> Option<LookupStopObservation>` and
`stop_for_failure() -> LookupStopObservation` report the one enrolled lookup.
The phase accepts only its registered lookup identities, then
`ReadOnlyHelperPhase::stop_observation() -> HelperStopObservation` covers all
enrolled local/query and lookup work. `finish_after_stop` consumes that
phase-bound evidence; dropping a phase without valid evidence poisons it.
`Preparation::start_in_phase` enrols before worker creation. A read-only
`SignalRequest` token prevents origin code from setting the OS latch.
Lookup acknowledgement retains actual timestamps, separate dispatch closure and
sticky uncertainty, including when the first observation occurs after cutoff.
All attempted signal registrations retain callback state through shutdown.

Coordination with the separately owned `docs/versioning-directory-history`
cleanup supersedes the increment-assessment workflow for this work:
pre-1.0 breaking changes are accepted without per-increment assessment records
or version bumps. Do not add, validate or restore top-level `changes/` ledgers,
retired schemas/evaluators, or associated CI guards. Earlier assessment actions
above are historical evidence, not current gates; orchestrator removal of the
new ledger additions is separate. This is not a runtime `hydragen` support-policy
change. Keep ordinary correctness, filesystem safety and runtime declaration
checks. No cleanup worktree files are owned by 14B1.

All product choices in the completed interview are resolved here and in the
delta specifications. The [decision tree](decision-tree.md) records the final
branches and superseded paths; [research](research.md) preserves facts and limits.
Implementation completion is tracked in the task checklist, not inferred from
planning-artifact completeness.

Before shipping, establish exact maintained asset/workflow paths, tagged SHA/tool
availability, supported README parsing/filename bounds, concrete lookup/clipboard
resource limits, and integration evidence. These are engineering/verification
obligations, not permission to change product behaviour or invent a release.
Surface any evidence that makes an agreed requirement infeasible before weakening it.
