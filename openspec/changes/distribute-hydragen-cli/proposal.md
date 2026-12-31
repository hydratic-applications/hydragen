## Why

Hydragen currently works from a checkout, but users cannot yet rely on a verified
published CLI and reusable badge-check workflow. Ship that distribution path,
rather than producing a separate readiness audit.

## What Changes

- Make the Cargo package self-contained and verify installation from its archive.
- Publish an explicitly approved development release to crates.io.
- Release `.github/workflows/hydragen-badge-check.yml`, using the existing trusted
  installation template with an exact published tool version.
- Verify a clean registry installation and a real caller pinned to the workflow's
  full tagged commit SHA, including passing and failing badge checks.
- Document the working install command and a short repeatable release procedure.

Investigation and CI checks are ordinary implementation tasks, not a separate
audit deliverable. Publication and hosted verification require explicit approval
of their versions, source commits, and target repositories before execution.

## Capabilities

### New Capabilities

- `cli-distribution`: A published, installable Cargo CLI and an immutable reusable
  badge-check workflow verified together.

### Modified Capabilities

None. Existing badge behavior and consent rules remain unchanged.

## Impact

Expected implementation touches Cargo package metadata/assets, the maintained
badge workflow template and released workflow, package/workflow tests, and concise
installation/release documentation. Reuse the existing checker and workflow
planner; do not build a new release framework.

This change supplies distribution evidence needed by the parent
`add-layer-support-badges` tasks 1.5 and 6.1 and the relevant portions of 6.4/8.5.
It does not complete private rendering, required-rule API, or platform evidence.

Production badge installation remains gated by `production_distribution() == None`;
connecting verified release identities to that gate is later badge activation
work. Source-built offline `repo check badge` is already available and is the
command this released workflow will run.

## Done Means

A clean environment installs the approved published version, and an authorised
GitHub caller pinned to the released recipe SHA passes for matching declaration/
README data and fails for stale, missing, or ambiguous badge data. Preparing files
or writing a report alone does not complete this change.

## Non-goals

Prebuilt binaries, Homebrew/npm installers, automated release pipelines,
final-1.0 safeguards, badge activation, ruleset changes, and clipboard experiments.
