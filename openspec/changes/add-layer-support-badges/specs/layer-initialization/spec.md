## MODIFIED Requirements

### Requirement: Preserve existing layer manifests and project files

At its initial target check, init MUST reject an occupied path at any supported
layer manifest filename, regardless of the requested output format or content validity.
This includes regular files, directories, and symlinks, including dangling
symlinks. The command MUST NOT read, validate, repair, merge, rename, or replace an
existing layer manifest. An initial duplicate discovery MUST be reported according to
the layer manifest warning policy before refusal.

Creation MUST remain exclusive for the exact chosen output path, including if an
entry appears after the initial check. The initial check MUST NOT reserve the
directory or create a lock. A different supported filename appearing after that
check MUST NOT by itself prevent creation or turn a successful write into an
error. Init MUST NOT repeat an all-format refusal check at the final write.
A successful invocation without accepted eligible badge installation MUST create
only its selected layer manifest and MUST leave all pre-existing project files
unchanged. Explicit eligible guided badge consent MUST permit only the scoped
README creation/edit and consistency-check caller in the verified installation
plan. It MUST NOT permit Git metadata/history/index/configuration changes,
commits, pushes, or replacement of unrelated files. A separately accepted
required-check offer MUST permit only the additive GitHub enforcement phase
specified by badge-check-enforcement, after successful local setup.

When an entry occupies the layer manifest path, the CLI diagnostic MUST name its
actual filename and identify the current directory as its location, without
repeating the absolute directory path. Its headline MUST read `This directory
already has a layer manifest (layer.<extension>).`, substituting the occupied
filename even when another format was requested. One supporting line MUST read
`Initialisation creates a new layer manifest; it won’t overwrite an existing one.`
The refusal MUST contain only these two lines, without separate generic inspection,
different-directory, or no-files-changed advice. Initialisation MUST still leave
existing entries unchanged. Naming the entry's layer manifest role MUST NOT imply
that its contents were read or validated; the same refusal applies to malformed
files, directories, and symlinks. It MUST NOT recommend blind deletion, offer
force/overwrite confirmation, or suggest an unimplemented command. Other errors
and the library's diagnostic path context MUST remain unchanged.

#### Scenario: A layer manifest already exists

- **WHEN** any supported layer manifest path is occupied when init performs its initial check, whether its contents are valid or not
- **THEN** initialisation fails with a two-line refusal identifying the existing layer manifest and its filename and explaining that init creates rather than overwrites a layer manifest, even if another format was requested
- **AND** the existing entry and bytes remain unchanged

#### Scenario: A directory or symlink occupies a layer manifest path

- **WHEN** a directory or symlink, including a dangling symlink, occupies any supported layer manifest path at the initial check
- **THEN** initialisation fails without replacing the entry or changing a symlink target
- **AND** its diagnostic names the occupied filename and current directory with guidance accurate for an arbitrary entry, without assuming valid layer manifest contents

#### Scenario: Repeat initialisation

- **WHEN** initialisation is run again in a directory where it previously succeeded
- **THEN** the second invocation fails without changing the layer manifest or other files, even if it requests a different format
- **AND** it explains that initialisation creates rather than overwrites a layer manifest, without offering replacement or appending generic recovery advice

#### Scenario: Preserve an existing project

- **WHEN** initialisation succeeds in a directory containing source files, configuration, and Git metadata without accepted eligible badge installation
- **THEN** all pre-existing files remain unchanged
- **AND** no workspace, contribution files, Git metadata, lock files, or other project files are created

#### Scenario: Another process creates the exact target first

- **WHEN** another process creates an entry at the chosen layer manifest path before init opens its output
- **THEN** initialisation fails rather than overwriting that entry
- **AND** it does not retry with another format
- **AND** it gives the same two-line refusal without claiming that the other process made no changes

#### Scenario: Another format appears after the initial check

- **WHEN** init's initial check finds no occupied supported layer manifest paths
- **AND** a different supported layer manifest filename appears before the final write
- **AND** exclusive creation and writing of the chosen target otherwise succeed
- **THEN** initialisation succeeds without deleting or modifying either layer manifest
- **AND** its final observation reports duplicates if both paths are then observed

#### Scenario: Badge installation is accepted

- **WHEN** an eligible guided user accepts a verified badge plan
- **THEN** the layer manifest is created exclusively before the scoped badge edits
- **AND** README/checker edits follow the installation safety requirements
- **AND** unrelated project files and Git state remain unchanged

#### Scenario: Manual badge handoff follows managed writes

- **WHEN** safe automatic placement is unavailable and the guided author uses manual insertion
- **THEN** managed setup follows exclusive layer manifest creation before the edit/copy/check handoff
- **AND** an undetected badge can be continued with an unverified warning, while cancellation reports actual post-write state
- **AND** the installed consistency checker still fails until the README is correct

### Requirement: Initialisation works without external runtime services

Initialisation MUST NOT require network access, AI services, the Git executable,
or an external schema validator for ordinary layer creation.

Only an eligible guided invocation MAY run optional read-only Git configuration
queries and local repository-context inspection for author suggestions, and
optional read-only GitHub requests through
`gh`'s existing authentication, within the sources, startup checks, deadlines,
cancellation and cleanup rules defined by the CLI interaction specification.
Local Git lookup MUST remain local; remote requests MUST be limited to optional
GitHub author discovery, explicitly accepted badge preparation, and separately
accepted required-check enforcement.
Unavailable tools, credentials, connectivity or usable author-discovery results
MUST NOT prevent initialisation, require authentication, or produce a discovery
warning. Other available names and optional author entry/omission MUST remain
usable. Flag-only execution and early-exit paths defined by the CLI interaction
specification MUST NOT perform author or badge discovery, including Git commands,
`gh` availability/authentication probes, or GitHub requests.

Eligible guided init MAY also inspect local origin context to decide whether to
offer the badge question. Badge visibility/network preparation MUST require
explicit badge consent. Missing/unknown badge evidence MUST skip badge setup with
concise recovery after consent rather than block ordinary layer creation or infer
visibility. GitLab, Azure DevOps, other non-GitHub origins, missing origin, and
non-Git directories MUST omit the badge question and badge provider requests.

Init MUST NOT run Git commands outside these permitted discovery reads, initialise
Git, open a Git transport, or modify a repository's history, configuration, or
staging area. It MUST NOT execute project configuration, package managers or build
tools to discover authors or badge context, initiate authentication, request
additional permissions, or switch GitHub accounts. Optional discovery MUST NOT
become a layer-creation prerequisite. Accepted badge setup MUST NOT install
dependencies or implicitly alter remote repository settings. Only separate
explicit enforcement consent MUST authorise the narrow additive ruleset phase;
it MUST NOT authorise login, broader permissions, Actions enablement, visibility
changes, or other protections.

#### Scenario: Run in an offline non-interactive environment

- **WHEN** valid initialisation is run without terminal input, network access, AI services, or a Git executable
- **AND** all filesystem and location conditions are satisfied
- **THEN** it succeeds using the same command-line interface and layer manifest format
- **AND** it performs no badge preparation or installation

#### Scenario: Guided init can suggest a local Git author while offline

- **WHEN** eligible guided init has a usable local Git author setting but no network access
- **THEN** optional author discovery can offer that name through read-only local Git configuration queries
- **AND** init does not initialise Git, change repository history/configuration/staging, or execute project tools
- **AND** GitHub unavailability does not prevent choosing, entering, or omitting author and completing init

#### Scenario: Guided init works without Git or GitHub access

- **WHEN** eligible guided init runs without Git or usable authenticated GitHub access
- **THEN** author discovery silently retains other available names or opens the shared empty optional Author input when none exist
- **AND** the developer can enter or omit author and complete init without authentication questions, Git initialisation, or project-tool execution
- **AND** ineligible badge setup is omitted or unknown opted-in lookup is reported skipped without blocking layer creation

#### Scenario: Badge consent does not grant remote mutation rights

- **WHEN** an eligible user accepts badge installation
- **THEN** init can perform the scoped read-only GitHub lookup and local file plan
- **AND** without separate enforcement consent it does not change remote settings
- **AND** no consent permits enabling Actions, changing visibility/permissions, committing, or pushing

#### Scenario: Optional enforcement is requested before any prior CI run

- **WHEN** a stored-text setup is installed and the author separately accepts enforcement
- **THEN** init may attempt the narrowly specified rule after local setup without requiring a successful earlier run or a second PR
- **AND** it distinguishes configured enforcement from verified execution

#### Scenario: Enforcement fails after local initialisation

- **WHEN** local layer/badge setup succeeds but explicitly requested enforcement fails
- **THEN** the invocation exits nonzero with actual local and remote state
- **AND** it preserves the layer manifest and manual edits rather than claiming rollback or recommending another init
