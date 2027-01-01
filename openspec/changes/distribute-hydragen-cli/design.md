## Context

The CLI already implements offline `repo check badge`. The reusable workflow is
prepared at `.github/workflows/hydragen-badge-check.yml` from the maintained
`templates/badges/check.yml`. The template installs an exact Cargo
version using Rust 1.89.0 before checking out the caller's files as data.
Production badge installation remains intentionally disabled.

## Goals / Non-Goals

**Goals:** Ship a self-contained crates.io package and a tagged reusable workflow,
using one approval-gated release workflow from the first release, then demonstrate
a pinned caller using that published tool successfully.

**Non-Goals:** Add other package managers, prebuilt binaries, automatic version
bumps, push-triggered publication, badge activation, required-check rulesets, or
the stable compatibility safeguards required before final 1.0.0.

## Decisions

### Use one manually triggered release workflow from the first release

Use the existing Cargo package and versioned workflow template. One
`workflow_dispatch` workflow prepares, waits for publication approval, uploads,
verifies installation, and tags the source. Version preparation remains an
ordinary reviewed change: the workflow never bumps a version or rewrites tests.
It accepts an exact version that must match Cargo metadata and the released
recipe. Candidate 0.0.1 uses this same path; there is no manual bootstrap upload.

Accept dispatch only on `refs/heads/main`, and use its full `github.sha` throughout
instead of checking out a moving branch. GitHub requires the workflow file to
exist on the default branch before dispatch is available. This does not authorise
merging the readiness PR or running the workflow. One repository-wide concurrency
group, without cancellation, prevents overlapping release runs.

Check the parent CI results and registry/package-name access as implementation
prerequisites. Choose the exact development version with the owner before
publication; do not bump it merely because an OpenSpec change exists.

### Bind approval to a checked source and reproducible package

Preparation has read-only repository access and no registry credentials. Require
successful runs of the maintained `tests.yml` and `coverage.yml` workflows,
including their required jobs, for this exact main-branch source SHA in this
repository. Identify workflows and run context, not arbitrary matching check
names. An older PR's green results do not establish a future merged commit's
status. Missing or unfinished checks stop preparation; operators can wait or run
the existing CI workflows rather than a second release test matrix.

Package with Cargo 1.89.0 and locked dependencies from a clean checkout. Record
repository, run ID, preparation attempt, full source SHA, version, `vVERSION` tag,
toolchain, and archive SHA-256 in the preparation artifact and approval summary.
The protected job retrieves that exact artifact and independently regenerates
the package from the same clean source with the same toolchain. Require matching
digests before upload and leave the source unchanged.

Cargo repackages during `cargo publish`; it does not accept a saved archive as
its upload input. These checks establish source and pre-upload reproducibility,
not a guarantee that Cargo uploads saved bytes. Download the registry archive
afterward and compare its digest with the approved package before installation
verification or tagging. A post-upload mismatch is an irreversible publication
failure, not a reason to claim rollback or publish again.

### Require an existing protected environment and scope credentials narrowly

Use the fixed GitHub environment `release`, preconfigured with required reviewers
and an environment secret named `CARGO_REGISTRY_TOKEN`. The same supported Cargo
token mechanism handles initial crate creation and subsequent versions. The
operator must establish registry access, a verified account email, and token
authority for those operations. Do not log in or write credentials in CI.

GitHub automatically creates an absent environment without protection. Therefore
preparation must inspect the existing environment and confirm a required-reviewer
rule with reviewers before scheduling the dependent protected job. Recheck it in
that job before publication. Missing, inaccessible, malformed, or unprotected
environment evidence blocks; never create an environment, skip inspection, or
request broader credentials as a fallback. GitHub enforces the approval itself.
Reviewer presence does not establish prevention of self-review or administrator
bypass; document those separate settings without silently configuring them.

Only the Cargo upload step receives the registry secret. Builds, package
inspection, GitHub API checks, and installation verification do not. A separate
final tagging job alone receives `contents: write`; it performs no Cargo build,
installation, or project setup and receives no registry secret.
Run Cargo's package verification without credentials before approval and again
when reproducing the package. The upload uses `cargo publish --no-verify` so its
verification build cannot inherit the registry token; this does not skip the
earlier package verification or the post-upload digest and installation checks.

### Reconcile partial releases without overwriting external state

Inspect the derived `vVERSION` tag before upload. An existing tag is acceptable
only if it is a lightweight tag directly targeting the approved full commit SHA.
After registry verification, recheck or create that exact ref through GitHub's
refs API. On a concurrent-create conflict, reread and accept only the identical
target. Never force, delete, move, or replace a tag.

Only a definite registry version-not-found response permits upload. Other HTTP,
authentication, rate-limit, decoding, or availability failures block. An existing
version is resumable only when its downloaded archive matches the independently
regenerated approved package; skip upload, but still verify installation and the
checker before tagging.

Cargo can report an index timeout after an upload has succeeded. Following an
ambiguous result, perform bounded read-only reconciliation; never issue a second
upload in the same invocation. If verification cannot establish success, report
the possibly published state and stop without tagging.

Retry by rerunning all jobs of the original workflow run at its original SHA,
with fresh preparation and approval. Evidence identifies the preparation attempt;
never select a “latest” artifact. A new dispatch at a newer main commit is a new
candidate, even if its version text is unchanged.

Reject every non-prerelease version with major 1 or higher until stable-release
safeguards are implemented. Development prereleases remain subject to the
existing versioning policy. Current checks do not prove stable compatibility.

### Verify the package, not just the checkout

Prepare and inspect the Cargo archive from the reviewed revision, including its
lockfile, maintained schemas, artwork, and licence notices. Build/install from
that archive in a disposable clean environment and run the installed checker
against matching, stale, missing, and ambiguous badge fixtures.

Retain the recipe's Rust/Cargo 1.89.0 and `--locked` initially; verify actual
packaged-lockfile behavior under that toolchain rather than inferring it from the
flag. If the packaged dependencies do not work there, fix the package or explicitly
revise the workflow toolchain with tests before publication. This does not change
the project's MSRV by implication.

After authorised publication, repeat installation from crates.io with the exact
version. Record the source revision, published archive identity, commands, and
results together in the verification record. Local archive success alone is not
published-install success.

### Release the existing trusted workflow and test a real pinned caller

Materialise the maintained template at its public workflow path with the approved
published tool version and recipe release version. Remove template-only wording
from the released file. Preserve read-only permissions, stable job names, trusted
tool preparation before checkout, isolated configuration/caches, no inherited
secrets or persisted credentials, and same-event-commit data checking.

After package publication and installation verification, publicly version-tag the
already reviewed source containing the recipe through the approved workflow.
Resolve its full commit SHA and verify the contents at that identity. Package
and recipe can be released in that order:
the package's offline checker does not need production badge installation enabled.
No self-referential recipe pin or predicted SHA is needed.

In an explicitly authorised test repository, use the existing thin caller pinned
to that full SHA. Run matching, stale, missing, and ambiguous cases, plus an
unrelated-file PR to confirm the check is not path-filtered away. Capture run URLs,
caller/recipe commits, and results; do not substitute local workflow fixtures for
these runs. Do not enable merge queues, change rulesets, or broaden permissions.

### Keep one explicit publication approval boundary

Local preparation and tests happen first, under normal resource admission.
Before publication, present the package version/source revision, recipe version/
source revision, registry and tag targets, and proposed test-repository writes for
approval. Tag publication follows the actual reviewed recipe commit, not an
invented hash. Release-environment approval is the workflow's publication
boundary; setting up that environment, supplying credentials, or dispatching a
real release still needs authority. Use existing access only; secrets go through
the private secret interface if needed.

The operational constraints above follow Cargo's
[publication command](https://doc.rust-lang.org/cargo/commands/cargo-publish.html)
and [first-publication guidance](https://doc.rust-lang.org/cargo/reference/publishing.html),
and GitHub's
[manual-trigger rules](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_dispatch)
and [environment protections](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments).
They were checked on 1 January 2027; neither these documents nor local tests
establish that this repository's release environment or registry access is ready.

If approval or access is missing, stop at the blocked task. Do not call the change
complete: its outcome includes actual publication and hosted verification.
Publication is not reversible like a local edit; do not overwrite tags or
silently replace an artifact. Report a bad release and propose an explicit
correction, including yanking or a replacement version if warranted.

## Risks / Trade-offs

- **Release preparation succeeds but registry installation fails** → Test the
  actual downloaded package and preserve exact failure evidence.
- **A caller runs untrusted project setup** → Reuse and test the existing
  install-before-checkout recipe rather than introducing a new runner design.
- **Release availability is mistaken for badge activation** → Keep
  `production_distribution()` returning `None`; use this change's real identities
  and results in subsequent activation work.

## CI repairs needed for distribution

Retain the existing coverage and read-only checks while correcting their test
environment: use coverage-export-safe fixture filenames, valid native Git config
paths, and a profile-output path outside disposable read-only repositories.
Pin LF checkout for the exact embedded artwork/templates and released recipe;
this is asset determinism, not normalization of arbitrary workflow input.

Windows snapshot checks must distinguish replacement files even when their bytes
and creation timestamps match. Use file identity from the same no-follow handle
as the observed metadata, including native volume/file identifiers; do not fall
back to timestamps if that query fails. Keep native path interpretation and
reparse-point protections. Runtime Windows proof still requires hosted execution,
not just cross-compilation.

## Delivery and verification

Update the parent distribution-readiness record with actual package/tag/run
identities and the working installation command. Only mark parent prerequisites
complete when their own acceptance evidence is satisfied. Hosted private/fork/
merge-queue, rendering, ruleset, and platform cases outside this focused smoke
test remain open, as do the historical unexplained failures.

No data migration, generic audit report, or release ledger is needed. The
readiness branch's eventual PR targets `docs/hydragen-layer-badges`, not `main`.

## Open Questions

The owner must approve the exact development release version, release source
commits, publication access, and test repository before the external steps.
These are concrete execution decisions, not prerequisites for preparing the
package and workflow implementation.
