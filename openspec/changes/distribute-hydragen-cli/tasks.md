## 1. Prepare the package and workflow

- [ ] 1.1 Confirm parent CI for the release candidate's exact head and check crates.io package-name/version access. Resolve concrete blockers within this work; do not create a separate audit.
- [x] 1.2 Fix Cargo metadata and package contents so the archive includes its lockfile and all runtime assets. Add package/install smoke coverage that runs independently of the source checkout.
- [x] 1.3 Under resource admission, install from the prepared archive using the recipe's toolchain/locked policy; verify version output and matching, stale, missing, and ambiguous badge checks.
- [x] 1.4 Materialise the reusable workflow at `.github/workflows/hydragen-badge-check.yml` from the existing template with the intended exact tool/recipe versions. Test the rendered workflow and preserve its trusted-install and read-only boundaries.
- [x] 1.5 Implement one manually triggered, approval-gated release workflow for first and later releases, with exact-source/version/package checks, least-privilege credentials, registry-install verification, and safe partial-failure handling. Test its policy without publication or repository-settings changes.

## 2. Publish and verify

- [ ] 2.1 Present the exact development version, package and recipe source commits, registry/tag targets, and scoped hosted-test writes for explicit approval. Stop before external writes if approval or access is missing.
- [ ] 2.2 Publish the approved Cargo package, install that exact version from crates.io in a clean environment, and repeat the installed-checker smoke cases. Record archive/source identity and actual locked-install behavior.
- [ ] 2.3 Publish the approved recipe version tag at its reviewed commit, resolve and inspect the full SHA, and use that SHA in a thin caller in the authorised test repository.
- [ ] 2.4 Run hosted matching, stale, missing, ambiguous, and unrelated-file PR cases. Record caller/recipe identities and run URLs; leave unobserved cases incomplete rather than substituting fixtures.

## 3. Finish the distribution path

- [ ] 3.1 Document the working exact-version install command and automated release workflow's setup, approval, and retry procedure; update the parent readiness record with actual published identities/results and only complete prerequisites whose evidence is satisfied.
- [x] 3.2 Run relevant package/workflow regressions, including the new automated publisher policy, and strict OpenSpec validation. Confirm no badge activation, release framework, ruleset changes, or retired assessment machinery was introduced. Earlier package/CI verification remains recorded alongside the publisher's local evidence.
