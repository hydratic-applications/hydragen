# Final design tree and decision register

Reconciled on 2026-12-30 after the design interview and whole-CLI review.
This is the final agreed planning state, not a record of implemented capabilities.
The design/specifications are the application contracts; question references below
help explain which later decisions superseded earlier interview branches.

## Dependency tree

```text
Show a layer's declared Hydragen support
├── Identity and permission
│   ├── Exact supplied molecule + native Shields typography
│   ├── Label Hydragen + full support declaration
│   ├── Five native styles; flat default; approved palette
│   ├── Native casing/social limitations remain explicit
│   └── Narrow author-approved badge-artwork permission
├── Delivery from positive repository evidence
│   ├── Public YAML/YML/TOML/JSON
│   │   ├── Dynamic source URL/ref and $.hydragen
│   │   ├── New source can become live after push
│   │   └── No copied-text workflow or required-check rule
│   └── Private/non-public or public JSONC
│       ├── Stored-text Shields URL (requirement is a parameter)
│       ├── Disclosure: requirement/icon/style, not source/credentials
│       ├── Local refresh updates the existing URL
│       └── Read-only CI checks source consistency
│           ├── Same-PR declaration + README changes
│           ├── No automatic writer or bot commits
│           └── Optional server-side required-check enforcement
├── Entry points and authority
│   ├── Guided init: eligible optional setup, default No
│   ├── repo install badge: set up or reconcile local files
│   │   └── --require-check: add explicitly scoped remote phase
│   ├── repo refresh badge: existing URL only, offline/prompt-free
│   └── repo check badge: read-only, offline/prompt-free
├── Installation planning and recovery
│   ├── Confirmed GitHub.com root/origin; shared typed installer
│   ├── Existing gh auth, then bounded anonymous fallback
│   ├── .github/, root, docs/ README precedence
│   ├── Safe introductory group/title insertion or missing README
│   └── Uncertain content
│       ├── Explicit best-effort insertion attempt
│       └── Post-write manual copy/edit/check handoff
│           └── Warn/retry/continue; do not block on non-detection
└── Optional enforcement after local setup
    ├── Consent/flag, not inferred from installation
    ├── Maintained context + independently resolved app identity
    ├── Attempt immediate setup; no mandatory prior run/two PRs
    ├── Additive default-branch check; preserve existing policies
    ├── Branch-creation exemption, no actor bypass/extra restrictions
    └── Readback and honest configured/unverified/partial outcomes
```

The declaration field is `hydragen`; it is a support commitment, not
the layer's own release version. All three task namespaces require a leaf and
inherit the shared help/error policy.

## Decision register

### Identity and delivery

- Original commitments and Q3/Q16/Q32/Q39: supplied icon unchanged, label/value
  meaning, all native styles, approved palette/social exception, narrow
  badge-artwork permission, and the noun `badge` remain.
- Q22 replaces private committed SVGs with a stored-text Shields URL. Requirement,
  icon, and style disclosure is accepted; private source/credentials are not.
- Q23 retains dynamic public formats and selects stored-text delivery for public
  JSONC. Q30 allows a known public URL before its new source file is pushed.
- Renderer/runtime/generation-command branches (including Q12/Q17/Q20) are
  pruned: neither a local renderer nor a generated badge asset is needed.

### Commands, authority, and repetitions

- Q24 initially allowed safe requirement refresh under installation. Q50 resolves
  the final interface into distinct install, refresh, and check task commands.
  Q33's proposed `--refresh-only` is superseded, with no alias.
- Q43 approves `repo check badge`. Q35 retains content-only reporting even when
  the CLI is excluded by the displayed declaration; operational gates stay intact.
- Q46/Q50 keep `--require-check` install-only and offer separate default-No
  enforcement in initial interactive stored-text setup.
- Q51: omission preserves unrequested state; complete repeats are quiet and do
  not inspect/claim enforcement health. An explicit request still ensures remote
  satisfaction when local files are already current.
- Q52: explicit authority is not force or an implicit noninteractive route.
  Invalid option scopes fail before operational work.
- Q53: local setup first; preserve completed work on remote failure, return
  nonzero, and inspect uncertain state before another create attempt.

### README and interaction

- Q4 steers ambiguity away from selection menus toward manual insertion.
- Q7/Q9/Q14/Q15 and subsequent clarification: managed files precede manual editing;
  explain intent, show snippet, offer copy explicitly, verify real linked badges
  semantically, warn/retry/continue on non-detection, and preserve manual edits.
- Q26 expands root-only discovery to GitHub's `.github/`, root, then `docs/`
  precedence. Q28 permits an explicit content-level best-effort insertion retry,
  not a safety/overwrite bypass.
- Q11's note and Q31 select authenticated `gh` first with anonymous fallback,
  short visible waits, cancellation, and native cliclack loading feedback.
- Initial init ordering and automation restrictions remain: badge offer after
  Description/before final format, default No, and no badge work on flag-only or
  unattended init.

### CI, pins, and enforcement

- Q40/Q41 add PR consistency checking only where requirement text is copied.
- Q42 supersedes Q2's direct-commit updater: local refresh plus read-only CI,
  not corrective default-branch writes. Q25's shared-recipe direction now applies
  to this checker, not a generator/writer.
- Q49 settles always-produced PR results without path filters and
  default-push/manual/merge-group coverage.
- Q38 defers the Q34–Q37 upgrade discussion: pins update manually; no updater
  configuration, online latest check, or interactive upgrade offer in this change.
- Q45 approves separate optional remote enforcement. Its note rejects a mandatory
  prior-success/two-PR bootstrap.
- Q47/Q48 require only the additive app-bound default-branch check, no bypass or
  unrelated restrictions, and an explicit branch-creation exemption.
- Configuration/readback is not proof of successful execution. Real API
  refusal, permission/plan limits, and partial/uncertain outcomes remain visible.

## Application boundaries

No unresolved product frontier remains. Application must still produce ordinary
engineering evidence and exact maintained interfaces, including public tagged
recipe/tool availability, resource limits, safe parsing/writes, permissions,
real private/PR rendering, and required-rule behaviour. These are not excuses to
invent another command, weaken a safety rule, or publish tooling incidentally.

The current increment edits planning only. Implementation, authorised remote
tests, and publication require their appropriate later execution/permissions.
