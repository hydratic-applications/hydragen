## ADDED Requirements

### Requirement: Share typed installation planning

Guided init and explicit installation SHALL share eligibility, visibility, URL
mode selection, README discovery/placement, file safety, and execution helpers.
The core SHALL return typed evidence/refusals and actual write state independent
of terminal wording. Callers SHALL NOT duplicate acceptance rules or classify
English diagnostics to choose skip/error handling.

Init SHALL omit its offer in ineligible contexts and may skip optional badge
preflight/discovery refusals while creating the layer normally. Explicit
installation SHALL turn those inability-to-install outcomes into actionable
errors. Reporting refresh/check SHALL reuse declaration/URL/README primitives
without acquiring installation or enforcement authority.

#### Scenario: Same context through two entry points

- **WHEN** init consent and later explicit installation have equivalent inputs
- **THEN** their badge plan, defaults, and file executor agree
- **AND** only caller-specific prerequisites, omission/error, and completion differ

### Requirement: Safe GitHub origin and visibility discovery

Automatic installation SHALL require a confirmed ordinary/linked Git root and
one safe unambiguous GitHub.com `origin` fetch repository. It SHALL support
standard HTTPS, SSH URL, and scp-like forms, isolate inherited repository-routing
environment, inspect raw/rewrite evidence, and bound local reads.

No Git/origin, unsafe/ambiguous URLs, GitLab, Azure DevOps, Enterprise, or other
hosts SHALL omit init's question or error explicitly. No alternative remote,
transport opening, provider probing, project-tool execution, or visibility
inference from SSH/HTTPS is allowed.

After consent/invocation, discovery SHALL try existing authenticated `gh` first,
then bounded anonymous metadata fallback if needed. It SHALL distinguish positive
public/non-public evidence from unknown, and SHALL NOT initiate login, change
accounts, request scopes, install tools, expose credentials, or upload source.

#### Scenario: Missing or unsupported origin

- **WHEN** no safe supported origin can be established
- **THEN** init omits badge setup and the explicit installer gives useful recovery
- **AND** neither probes other providers or changes repository configuration

#### Scenario: Anonymous failure is not privacy evidence

- **WHEN** requests return 403/404, timeout, missing credentials, or unusable metadata
- **THEN** visibility remains unknown without contrary positive evidence
- **AND** optional init skips with recovery while explicit installation fails

### Requirement: Plan only the appropriate file footprint

Before managed writes, the installer SHALL disclose provider, evidenced
visibility, selected dynamic/stored-text method, files, privacy implications,
and known activation steps. Public supported dynamic setup SHALL change only
its README badge; stored-text setup SHALL also install the dedicated thin
read-only consistency-workflow caller.

There SHALL be no local badge image, renderer/configuration, automatic writer,
package installation, commit, or push. A public fallback adding CI beyond the
normal JSONC route SHALL require explained consent. Separate enforcement intent
SHALL be necessary before the later remote phase; badge consent alone is local.

#### Scenario: Public dynamic installation

- **WHEN** public evidence, format, and source/ref support a dynamic badge
- **THEN** only its README entry is planned
- **AND** no CI checker, writer, or required-check rule is installed

#### Scenario: Private or public JSONC installation

- **WHEN** stored-text mode is selected
- **THEN** the plan contains a text-bearing Shields URL and consistency caller
- **AND** it explains local refresh/check rather than claiming automatic correction

### Requirement: Discover the displayed README without noisy selectors

README discovery SHALL respect `.github/`, root, then `docs/` precedence, supported
Markdown/embedded HTML, actual spelling, and bounded safe paths. Unsupported
existing READMEs SHALL NOT be bypassed by creating a competitor. Content or
filename ambiguity SHALL lead to manual handoff or the separately authorised
best-effort insertion attempt, not a menu of filenames, titles, or raw positions.

If no README exists, create root `README.md` with one sensible escaped H1 and
badge, using usable explicit project metadata read as data, then corroborating
repository name, then accepted layer name. Do not execute metadata tools, infer
title from authorship, invent prose, or rewrite the layer name. Conflicting
evidence SHALL not be silently settled by arbitrary ecosystem precedence.

#### Scenario: GitHub displays a .github README

- **WHEN** supported READMEs exist in `.github/` and root
- **THEN** automatic planning respects the `.github/` display precedence
- **AND** it does not assume the root README is displayed

#### Scenario: No README or usable project title

- **WHEN** no README exists and optional project-title evidence is unavailable
- **THEN** creation can use corroborating repository name or accepted layer name
- **AND** it creates no guessed marketing/setup content

### Requirement: Preserve introductory Markdown and HTML presentation

Automatic insertion SHALL inspect the introduction structurally, excluding front
matter, comments, code, examples, and later-section badges. An existing linked
Markdown/HTML badge group SHALL receive the new badge in its format, preserving
alignment, grouping, line breaks, and unrelated bytes. Infer an unambiguous
native style nearby, otherwise `flat`; do not copy unrelated credentials/branding.

Without such a group, insert after an understood opening Markdown/HTML title.
For title-less content, use a safe introductory position after front matter
without inventing a title or moving prose. An existing recognised badge SHALL
not be duplicated; an expected stale stored-text declaration may be refreshed,
but a materially different source/mode SHALL not be silently retargeted.

#### Scenario: Centred HTML introduction

- **WHEN** a header uses centred linked images and line breaks
- **THEN** insertion joins that presentation
- **AND** does not replace it with a new generic Markdown block

#### Scenario: Title-less README

- **WHEN** no title exists but a safe introductory position is known
- **THEN** insertion follows front matter without introducing a new heading

### Requirement: Permit explicit best-effort insertion without a force bypass

The installer SHALL allow an explicit `Try adding it anyway` during eligible
interaction when content recognition cannot reliably place/detect the badge.
This is a best-effort automatic attempt, with a warning about possible duplicates.
It SHALL also support manual handoff. This authorisation SHALL NOT permit
overwriting another badge, conflicting workflows, unsafe symlinks, stale bytes,
or unrelated files. Unattended operation SHALL NOT guess this consent.

#### Scenario: Developer knows no badge exists

- **WHEN** recognition is uncertain and the developer explicitly requests another attempt
- **THEN** the installer may try the disclosed safe insertion
- **AND** the decision does not override non-content safety refusals

### Requirement: Non-blocking post-write manual insertion handoff

For manual fallback, the installer SHALL prepare exact snippets/paths and complete
managed setup before asking for README editing. It SHALL explain insertion intent,
show selectable text, and offer clipboard copying explicitly rather than copying
automatically. Missing session/helper access SHALL remain best-effort with honest
copy feedback, bounded processes, and no implicit terminal clipboard escape route.

On Enter, it SHALL re-read plausible README candidates in the agreed locations
and recognise an actual expected linked badge outside code/comments. Equivalent
inline/reference Markdown and supported HTML/escaping SHALL be accepted; the
developer's placement need not follow automatic header positioning.

Undetected insertion SHALL warn and permit copy/edit/check retry or continuation.
Otherwise successful managed setup MAY finish successfully with an explicit
README-unverified warning, including that consistency CI will fail until fixed.
It SHALL NOT repeatedly block progress or claim complete insertion. Manual edits
SHALL never be overwritten. Ctrl-C SHALL cancel, not silently mean skip.

#### Scenario: Clipboard unavailable over SSH

- **WHEN** copying cannot reach a usable desktop clipboard
- **THEN** the exact selectable snippet and editing intent remain available
- **AND** no successful-copy claim or mandatory clipboard dependency is introduced

#### Scenario: Manual badge is detected in equivalent syntax

- **WHEN** the developer inserts a correct reference-style or supported HTML badge
- **THEN** Enter accepts its meaning without requiring identical snippet bytes
- **AND** the CLI preserves the user's content and chosen position

#### Scenario: Continue despite undetected insertion

- **WHEN** verification fails and the developer chooses to continue
- **THEN** otherwise successful setup can complete with an unverified warning
- **AND** the CI consistency check remains fail-closed until the badge is corrected

### Requirement: Safe managed writes and truthful cancellation

Installation SHALL preflight all candidates, reject unsafe/symlink/stale targets,
preserve unrelated content, permissions, and existing line endings, and never
merge unrelated workflows. New README text SHALL be UTF-8/LF. Existing matching
caller files/pins SHALL be reused; conflicting edited files SHALL not be overwritten.

During init, complete format/metadata/planned consent first, create the selected
layer manifest exclusively, perform existing duplicate observation, then apply
badge writes. Explicit installation SHALL leave its existing layer manifest
read-only. Use safe per-file creation/replacement and recheck planned bytes;
no multi-file transaction or rollback of user work is promised.

Preflight optional-init skips SHALL leave badge files unchanged. Failures after
managed writes or deliberate cancellation during manual handoff SHALL identify
the actual created/changed/pending state. Never say no files changed after
creation, suppress unexpected I/O as cancellation, or recommend rerunning init.
Use explicit installation for safe partial completion.

#### Scenario: README changes after planning

- **WHEN** the current bytes differ from the planned replacement
- **THEN** the stale replacement is refused and new user edits are preserved
- **AND** feedback identifies already completed versus pending work

#### Scenario: Cancellation during manual edit

- **WHEN** managed setup exists and the developer cancels the handoff
- **THEN** cancellation is nonzero and reports existing managed/manual changes
- **AND** it does not delete them or pretend cancellation preceded all writes
