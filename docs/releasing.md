# Releasing the CLI and badge checker

This is the manual development-release procedure. No release from this work has
been published yet. The checked-in recipe targets candidate `0.1.0`; it is not
proof that this version exists on crates.io. Final 1.0.0 additionally requires
the safeguards in the [versioning policy](versioning.md).

## Prepare

1. Choose an exact development version and reviewed source commit. Confirm package
   ownership/access, version availability, and CI results for that commit.
2. Keep `Cargo.toml`, the recipe version comment, and the exact Cargo install version
   in `.github/workflows/hydragen-badge-check.yml` consistent. Its executable body
   must match the maintained template. Keep production badge installation gated.
3. From a clean checkout, test and package with the recipe's toolchain:

   ```sh
   cargo +1.89.0 test --locked
   cargo +1.89.0 package --locked
   ```

4. Extract the resulting `target/package/hydragen-VERSION.crate` into a disposable
   trusted directory. Use fresh Cargo/home/target directories and explicit compiler
   paths, without inherited wrappers or project Cargo configuration. Install from
   that extracted package with Cargo 1.89.0, `--locked`, `--bin hydragen`, and a
   disposable `--root`. Do not use the checkout as the install source.
5. Check the archive and the installed executable:

   ```sh
   python3 scripts/check_distribution.py ARCHIVE INSTALLED_BINARY
   ```

   Replace both arguments with their actual paths. This verifies required assets,
   the installed version, and read-only matching/stale/missing/ambiguous badge cases.
   It is not registry-install or hosted-workflow evidence.

## Publish — explicit approval required

Before any external writes, agree the exact package version/source commit,
recipe version/source commit, registry/tag targets, and test-repository scope.
An approved local build is not publication approval.

1. Publish the approved package from its reviewed clean checkout with
   `cargo +1.89.0 publish --locked`. Use existing authorised registry access; never
   store tokens in the repository.
2. In another clean environment, install that exact published version:

   ```sh
   cargo +1.89.0 install hydragen --version '=VERSION' --locked --bin hydragen
   ```

   Replace `VERSION` with the approved published version. Record the downloaded
   archive identity and repeat the installed-checker smoke cases.
3. Publish the approved version tag at the reviewed commit containing the recipe.
   Resolve its full commit SHA and inspect the recipe at that identity. Never move
   an existing release tag or substitute a moving branch for the caller pin.
4. In the authorised test repository, use the existing thin caller pinned to that
   full SHA. Verify matching, stale, missing, ambiguous, and unrelated-file PR
   cases. Record caller/recipe commits and hosted run URLs. Do not change rulesets,
   enable Actions, broaden permissions, or use private repositories without approval.

## Finish

Record actual package/tag/install/run results in the change's verification record
and update the parent badge readiness record. Advertise an install command only
after registry verification. Missing approval, failed checks, or unavailable access
leave the affected release steps incomplete.

If a release is wrong, report it and agree a correction. Publication is not a
local edit that can simply be rolled back; yanking or publishing a replacement
version needs an explicit decision. Distribution success does not activate badge
installation or establish private rendering, required-rule API acceptance, or
Windows console/clipboard behavior.
