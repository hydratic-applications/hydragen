# Releasing the CLI and badge checker

Use the manually dispatched **Release** workflow for the first crates.io release
and later development releases. It publishes `hydragen`, verifies the installed
badge checker, and then creates a lightweight `vVERSION` tag at the approved
source commit. It does not bump versions, create GitHub Releases, configure
repository settings, or activate badge installation.

The checked-in recipe targets candidate `0.0.1`; this is not evidence that the
package has been published. Final releases with major version 1 or higher are
blocked until the [stable-release safeguards](versioning.md#from-final-100) are
implemented. Prereleases remain eligible under the development policy.

## One-time operator setup

These are required operator actions, not settings applied by this change.

1. Merge the reviewed release workflow onto the repository's default branch.
   GitHub only exposes `workflow_dispatch` workflows present on that branch.
   This workflow accepts only `refs/heads/main` and checks out the dispatch event's
   full commit SHA, never a moving branch or a separately supplied source ref.
2. Pre-create a GitHub environment named **release**, with a required-reviewers
   protection rule containing at least one reviewer. Confirm your repository and
   GitHub plan support that rule. Preparation reads the environment through the
   API and stops if it is absent, unreadable, or has no required reviewers; it
   must not reach a protected job that would auto-create an unprotected environment.
   The protected job rechecks the rule. Required reviewers alone do not prevent
   self-review or administrator bypass: review those separate settings deliberately.
3. Add the environment secret **CARGO_REGISTRY_TOKEN** using an authorised
   crates.io API token. The crates.io account needs a verified email. For the
   first release, the token must permit creating the `hydragen` crate; for later
   releases it must permit publishing its versions. Confirm ownership and the
   token's actual permissions with crates.io. No `cargo login`, repository token
   file, or trusted-publishing/OIDC configuration is used.
4. Confirm GitHub Actions can read workflow runs and environment protection, and
   that its final tagging job may create the release tag. Preparation and
   publication use read-only repository permissions; only the final tag job gets
   `contents: write`. The Cargo token is passed only to the upload step.

## Prepare and approve a release

Keep `Cargo.toml`, `Cargo.lock`, the version comment, and the exact Cargo install
version in `.github/workflows/hydragen-badge-check.yml` consistent. The recipe's
executable body must still match the maintained template.

Merge the reviewed candidate onto `main`. Wait for **Testing** on that exact
commit, including stable, minimum-supported Rust, and Windows jobs. Dispatch the
existing **Coverage** workflow for the same `main` commit and wait for its
required jobs to succeed. Coverage does not currently run automatically on a
`main` push. A green PR run does not establish success for a different merged
commit. The release helper checks the known workflow identities, repository,
event, branch, source SHA, and required jobs; there is no duplicate release Rust
test matrix.

From Actions, dispatch **Release** on `main` with the exact committed version.
The source is the SHA recorded by that dispatch. A repository-wide concurrency
group prevents overlapping release jobs and does not cancel an active release.

Before requesting approval, the read-only preparation job:

- checks metadata, recipe, source identity, existing tag, CI, and environment;
- runs `cargo +1.89.0 package --locked` from the clean checkout, with
  `CARGO_REGISTRY_DEFAULT=crates-io` explicitly selecting the registry default;
- extracts that archive into a disposable directory and installs from it with
  fresh home, Cargo, target, and install directories, explicit compiler paths,
  and no inherited project Cargo configuration or wrappers;
- runs `scripts/check_distribution.py` against the archive and installed binary,
  covering required assets, version, and matching/stale/missing/ambiguous badge
  outcomes; and
- saves the archive and evidence under the unique artifact name
  `release-RUN_ID-RUN_ATTEMPT`, with the version, source SHA, tag, and archive
  SHA-256 digest in the workflow summary.

Review that summary and the source/CI evidence **before approving** the `release`
environment job. Approval authorises that exact candidate, not the current tip
of `main`.

## Publication and tagging

After approval, the publication job downloads only its preparation artifact,
checks out the same full source SHA, and rechecks protection and evidence. It
regenerates the package using Cargo 1.89.0 with the same explicit crates.io
registry default and requires its digest to match the approved archive before
upload.

The registry helper accepts only definite absence or an existing version whose
downloaded archive exactly matches the approved digest. Only definite absence
allows one `cargo publish --locked --registry crates-io --no-verify` attempt.
`--no-verify` prevents Cargo's verification build from inheriting the publication
token: the credential-free packaging step already performed that build.
Cargo still repackages for publication; the workflow does **not** claim to upload
the saved archive bytes directly.

After an upload, including a failed command that might already have uploaded,
bounded read-only confirmation downloads the registry archive and compares it
with the approved digest. Uncertainty or a mismatch stops the workflow. A
matching version is installed from crates.io with Cargo 1.89.0, `--locked`, an
exact version, and fresh isolated directories; the installed checker repeats the
four smoke cases. Only then does the separate tagging job create `vVERSION`.
An existing tag is accepted only as a lightweight tag at that exact commit;
conflicting tags are never moved. A concurrent identical tag creation can succeed
without overwriting it.

## Partial failures and retries

Publication is irreversible from this workflow. A failed upload command may
have published successfully. Do not blindly upload again, yank a version, delete
a tag, or substitute a new source commit.

For a retry, use **Re-run all jobs on the original Release run**. This retains
the original dispatch SHA; a new attempt prepares a new uniquely named artifact
and requires approval again. Do not re-run only failed jobs, and do not dispatch a
newer `main` commit as the same candidate. Existing publication is resumable only
when its downloaded bytes match that attempt's approved archive. A differing or
unknown registry result requires investigation and stops without tagging.

If publication succeeded but installation or tagging failed, the original run
can resume through the same checks without a second upload for a matching
version. If the release itself is wrong, agree a correction separately; yanking
or publishing a replacement needs an explicit decision.

Record actual package, tag, registry-install, and workflow-run results in the
change's verification record and badge readiness record. No documentation or
local test result proves that settings were applied or a release was published.

## Badge adoption remains separate

Distribution success does not activate badge installation. Use the thin caller
pinned to the approved full recipe SHA only in an authorised test repository,
and record matching, stale, missing, ambiguous, and unrelated-file PR outcomes.
Do not change rulesets, enable Actions, broaden permissions, or use private test
repositories without approval. Registry installation and these smoke cases do
not establish private rendering, required-rule API acceptance, or Windows
console/clipboard behaviour.
