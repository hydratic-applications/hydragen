## Context

The CLI already implements offline `repo check badge`. The reusable workflow is
currently only `templates/badges/check.yml`; its public release path is
`.github/workflows/hydragen-badge-check.yml`. The template installs an exact Cargo
version using Rust 1.89.0 before checking out the caller's files as data.
Production badge installation remains intentionally disabled.

## Goals / Non-Goals

**Goals:** Ship a self-contained crates.io package and a tagged reusable workflow,
then demonstrate a pinned caller using that published tool successfully.

**Non-Goals:** Add other package managers, prebuilt binaries, release automation,
badge activation, required-check rulesets, or final-1.0 release policy.

## Decisions

### Start with Cargo and a short manual release procedure

Use the existing Cargo package and versioned workflow template. Fix package
metadata or included assets where needed, and add repeatable package/install
smoke checks. Document the few preparation, publication, tag, and verification
commands in a focused release guide; keep README installation guidance short.
An automated publisher or multiple distribution channels would add machinery
before this first path works.

Check the parent CI results and registry/package-name access as implementation
prerequisites. Choose the exact development version with the owner before
publication; do not bump it merely because an OpenSpec change exists.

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

After package publication, commit and publicly version-tag the actual recipe
through the approved release procedure. Resolve its full commit SHA and verify
the contents at that identity. Package and recipe can be released in that order:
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
invented hash. Use existing access only; secrets go through the private secret
interface if needed.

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
