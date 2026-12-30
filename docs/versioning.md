# Hydragen versioning policy

Hydragen uses [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html).

## Before final 1.0.0

Breaking changes are allowed. There is no obligation to preserve or migrate
historical development formats, stored data, or CLI behaviour. This includes
prereleases before final 1.0.0, such as `1.0.0-rc.1`.

Changes do not need per-increment compatibility assessments, release-impact
records, or version bumps. Tests should establish current correctness and safety,
not freeze abandoned development behaviour.

This freedom does not permit accidental data loss or unsafe operations. Keep
tests for intended behaviour, filesystem safety, and preservation of unrelated
data during edits.

## From final 1.0.0

Stable releases must preserve supported public contracts within a major version:

- **Patch:** fixes that preserve supported behaviour.
- **Minor:** additions that preserve existing supported behaviour.
- **Major:** deliberate, reviewed incompatible changes.

Public contracts include documented layer manifest interpretation, persisted
data, implemented question/answer and contribution/rendering behaviour, and CLI
automation such as arguments, output streams, exit statuses, and file changes.
Unimplemented goals and incidental terminal decoration are not stable promises.

Establish appropriate compatibility tests and release safeguards **before
publishing final 1.0.0**. Their design remains
[pending](../openspec/design-questions.md#stable-release-safeguards);
current CI is not a stable-release readiness gate.

## Runtime layer-version checks are separate

A layer's required [`hydragen` declaration](layer-compatibility.md) states which
CLI versions its author supports. Those runtime checks remain enforced during
development: unsupported processing stops before version-sensitive interpretation
or writes. Init still generates the declaration from the running CLI version.

Keeping this guard does not require Hydragen to preserve old development formats
or migrate layers when development behaviour changes.

## Retired versioning ledger

The top-level `changes/` directory, per-change JSON assessments, and historical
release evaluator have been removed. Do not restore them when merging older
branches. OpenSpec proposals and design decisions still belong in
`openspec/changes/`; that directory is unrelated to the retired ledger.

When bringing an older branch up to date, merge or rebase onto the cleanup and
remove obsolete assessment files before merging the branch. Review the resulting
diff for reintroduced ledger files or evaluator setup. There is no permanent CI
guard for this transition, so deletion alone does not automatically prevent a
stale branch from adding a new assessment file.
