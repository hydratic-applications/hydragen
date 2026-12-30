# Simplify development versioning

## Decision and rationale

Before final 1.0.0, Hydragen may intentionally break historical formats and
behaviour without preserving or migrating them. Requiring an impact ledger for
every implementation increment imposes release-management work before the
project has stable compatibility commitments.

Remove the top-level `changes/` directory and its JSON assessments, the assessment
and compatibility-corpus schemas, the Python historical-release evaluator and
its supporting scripts, and tests specific to that machinery. Remove evaluator
installation, comparison/baseline inputs, and invocation from normal Testing CI.
Do not create one final assessment as a prerequisite for retiring assessments.

Keep tests of current behaviour, filesystem safety, and preservation of unrelated
decoded values. Map the eleven current corpus cases to ordinary Rust tests before
deleting the duplicate corpus; port any missing coverage. Keep the maintained
layer manifest schema and all runtime `hydragen` checks unchanged.

## Handle stale branches without permanent machinery

Parallel branches may add assessment files after the directory is deleted.
Deletion alone does not create a merge conflict for a newly added filename.
The user rejected a permanent CI guard as disproportionate to this temporary
transition. Add no guard script, dedicated tests, or replacement automated
enforcement. Instead, AGENTS explicitly prohibits restoring the ledger or
evaluator and directs authors to remove obsolete assessment files when bringing
older branches up to date. Review merge/rebase results for restored files and
setup. This reduces accidental reintroduction but does not guarantee prevention.
Keep `openspec/changes/`, which still holds proposals and design decisions.

## Guidance and historical records

Update agent instructions, OpenSpec context, the versioning reference, README,
and design questions 15/16. Older OpenSpec designs and verification records remain
historical evidence, not current instructions to restore deleted assets.
This decision supersedes the assessment, automatic stable-harness activation, and
evaluator-integration obligations in `establish-layer-compatibility`; its runtime
declaration decisions remain in force.

The foundations already distinguish development freedom from stable promises.
No product-philosophy revision is needed; the workflow detail belongs here and
in the maintained versioning policy.

## Compatibility Impact

This is an intentional development-workflow change, not a CLI or layer-format
change. Contributors previously needed a JSON impact record and evaluator
baseline context; they now run normal tests without either. Older branches must
drop obsolete files during merge/rebase review; there is no automatic CI block.
Existing runtime support checks, safety behaviour, and ordinary Rust assertions
remain authoritative. Evidence comes from workflow regressions, corpus-to-Rust
mapping, and ordinary Rust tests; executed results
and limitations are recorded in the verification file.

## Deferred until before final 1.0.0

Keep the stable SemVer commitment: patch/minor preserve supported public
contracts; reviewed incompatible changes require a major. Establish appropriate
compatibility tests and release safeguards before publishing final 1.0.0.
Their implementation is open, not a requirement to retain or reconstruct this
ledger, evaluator, or historical-baseline system during development.
