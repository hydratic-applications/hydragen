## Context

Hydragen declares version `0.1.0` in `Cargo.toml`. Before this change, the maintained
layer manifest schema required a name but accepted uninterpreted extra properties.
`src/layer_manifest/schema.rs` validated the complete document and immediately
compiled source questions; `src/layer_manifest.rs` extracted identifying metadata
after that. Consequently, acceptance is not evidence that an older executable
understands a newer layer's behaviour.

Init and add share canonical encoding and schema validation. Add verifies the
current layer, existing direct local dependencies, and requested local sources;
it does not resolve the complete dependency graph. Existing diagnostics have a
shared typed composition and explicit no-write/reporting rules.

The repository has test and coverage workflows, but intentionally has no release
workflow. This change supplies safeguards and an integration contract, not a
publishing design. Completed but unarchived changes such as
`pretty-layer-manifest-updates` and `collect-direct-layer-answers` describe current
behaviour newer than parts of the main specs; preserve that behaviour rather than
revive old source-preserving writes or prompt-free-only add.

This design supports the foundations' reuse-beyond-setup, DX, performance, and
traceability values. A declaration is a support commitment, not proof that a layer,
its dependencies, and the executable are bug-free.

## Goals / Non-Goals

**Goals:**

- Make support explicit in every layer manifest, with a helpful automatic default.
- Refuse unsupported processing early, consistently, offline, and without bypass.
- Preserve complete decoded values and existing safe-write and interaction rules.
- Keep development free of historical compatibility obligations.
- Build stable enforcement now, test it now, and activate it by version rather
  than a future manual switch.
- Make agent assessments, behavioural evidence, and future release obligations
  reinforce one another without claiming complete automated proof.

**Non-Goals:**

- Preserve or migrate any pre-1.0 layer contract, or promise prerelease stability.
- Add a release workflow, registry, download mechanism, version manager, new CLI
  subcommand, lockfile, transitive add traversal, or automatic requirement editor.
- Infer a layer's true oldest usable CLI, certify layer-to-layer compatibility,
  execute source-authored checks, or guarantee identical incidental output forever.
- Establish an indefinite support period for old major releases or require a new
  major to implement every earlier major's semantics.

## Decisions

### Require one support declaration rather than several kinds of version

Every layer manifest requires a root string `hydragen`. Its only meaning is
the Hydragen versions the layer declares support for; it is not a layer release
version, editor-schema version, toolchain pin for generated code, or dependency
selector. `$schema` retains its existing editor/validator purpose and never
selects a validator or triggers retrieval.

Omission, null, a wrong type, malformed syntax, or an unmet valid requirement
refuses processing. No legacy omission default, automatic repair, force flag,
ignore environment variable, or confirmation prompt is introduced. Unknown extra
fields remain accepted as data, not evidence that their behaviour is implemented.

Alternatives rejected: optional metadata would leave the safety boundary absent
on some layers; `version` is ambiguous with the layer's own version;
`requiresHydragen` repeats context already supplied by the layer manifest.

The user selected `hydragen` instead of the initially implemented `compatibility`
key to distinguish supported CLI versions from compatibility between layers.
Keep the key short and describe its value as “supported Hydragen versions” in
user-facing explanations. This naming decision does not change the requirement
syntax, defaults, enforcement or field-order position. There is no alias or
automatic migration: a document containing only the former key fails for missing
`hydragen`. Existing unknown-property rules still apply; with valid `hydragen`,
an additional `compatibility` property is uninterpreted data, not a second
declaration. Nested literal keys are not renamed.

### Use a small explicit requirement language

The initial language has exactly two forms:

- `=VERSION`: one complete strict SemVer 2.0.0 version, including optional
  prerelease/build identifiers.
- `>=LOWER <UPPER`: an inclusive lower and exclusive upper bound. Both endpoints
  are complete release versions without prerelease/build identifiers; lower must
  precede upper. One or more ASCII spaces separates the clauses.

There is no leading/trailing whitespace, newline, bare version, implicit operator,
partial version, `v` prefix, wildcard, tag, caret, tilde, comma, union, or arbitrary
expression language. Init writes one separating space. Authors can use a bounded
range across multiple stable majors after review; for example
`>=1.4.2 <3.0.0`. A manually declared range spanning development releases is the
author's assertion, not a Hydragen preservation promise or the generated default.

Range matching excludes every prerelease, even one numerically between the
bounds. Prerelease support requires an exact declaration. Comparison uses SemVer
precedence, including numeric prerelease identifiers; build metadata does not
change precedence. Thus `=1.4.2+build.7` also matches `1.4.2+build.8` and is not a
binary fingerprint. Exact prereleases match only equal precedence, not the final
release or another prerelease. Distinct incompatible development distributions
must not reuse the same precedence version; build metadata alone is insufficient.

The maintained layer manifest schema owns accepted forms, embedded version syntax,
and shared field validation, reusing its exact-version definitions. A small shared
interpreter extracts already schema-validated components and compares their
precedence; it must not install a second acceptance grammar or inherit a package
manager's range defaults. Ordered bounds are a separate semantic check over valid
versions. Keep runtime-version comparison separate from content validity.

Core and numeric prerelease components use unbounded validated digit strings:
compare length then lexically, rather than narrowing to machine integers. Compute
next-major by decimal-string increment. The repository evaluator uses an explicit
isolated `jsonschema==4.25.1` environment to validate maintained schema definitions,
not a fallback regex or a package manager's SemVer grammar. Dependency installation
is a documented setup/CI step, never part of offline evaluator execution.

This intentionally supports less syntax than npm. Explicit forms are readable,
make exact development requirements unambiguous, and avoid a dependency solver.
Broader syntax can be added deliberately if actual usage warrants it.

### Derive init output from the executable, without another decision

Use one build-supplied package version shared by matching, generation, and
diagnostics; no user-configurable runtime version override is permitted.

- A release with major zero generates `=VERSION`.
- Any prerelease generates `=VERSION`, including a future-major prerelease.
- A non-prerelease release with major at least one generates
  `>=MAJOR.MINOR.PATCH <NEXT_MAJOR.0.0`. Discard build metadata only from these
  generated range endpoints.

For example `0.4.2` generates `=0.4.2`; `1.0.0-rc.1` generates
`=1.0.0-rc.1`; `1.4.2` generates `>=1.4.2 <2.0.0`. Use checked version-component
handling, not a hardcoded current release or an unchecked next-major increment.
Failure to interpret the executable's own version is an internal setup failure,
not invalid developer input.

This value is a conservative support baseline, not a discovered minimum. Generate
it identically for guided, flag-only, and library init. Keep the current prompts,
input-flag set, success message, exclusive creation, and optional metadata omission.
There is no new init question, flag, lookup, or routine explanatory status line.
Library creation must also produce the generated field and validate a complete
candidate; typed metadata changes must not accidentally make caller-supplied
omission acceptable or silently repair loaded documents.

Keep `Metadata` as the descriptive name/author/description input/view rather than
making init callers supply compatibility. Generate a complete init document around
that input. `LoadedLayerManifest` retains the actual declaration in its complete
document and an explicit compatibility field; content-only validation never fills
it. Guarded init and verified add planning/execution are the operational write
boundaries. The raw `replacement::replace_layer_manifest` helper remains an I/O
primitive for already prepared bytes; document that its callers own policy checks
rather than claiming every filesystem utility validates layer support.

Canonical logical root order becomes `$schema`, `name`, `author`, `description`,
`hydragen`, `dependencies`, `questions`, `answers`, then lexical extras.
Keep identifying metadata together as the readable introduction; compatibility
belongs immediately before dependencies rather than between name and author.
TOML native value/table grouping still governs physical placement. Any otherwise
valid input order remains valid.

Later compatible CLI use never rewrites the requirement, including during
formatting-only updates. An author raises its minimum only when adopting newer
capabilities or deliberately changing support. Broader support is an explicit
layer manifest edit followed by testing, not something the tool certifies.

### Gate interpretation before compiling source questions

Preserve these boundaries:

1. Parse arguments; help/version/usage exits happen before operational work.
2. Prepare bundled validation and executable-version machinery; failures are fatal.
3. Discover and decode only the selected layer manifest with existing format and
   filesystem checks.
4. Validate the root container and required compatibility value using definitions
   from the maintained schema; interpret valid bounds and check the running CLI.
5. Only for supported content, complete the remaining maintained-schema validation,
   metadata extraction, and independent source-question compilation.
6. Verify relationships and answers, collect eligible missing answers, then prepare
   and validate the complete canonical candidate before any write.

The early check must not require a document to pass unrelated newer constraints
or compile its questions before it can explain an unsupported version. Missing or
invalid names need not prevent a path-attributed compatibility failure; use a layer
name only when independently valid. Decoder/type errors still precede matching,
and internal bundled setup errors must not be hidden by an unsupported layer.

Keep a content-only validator available for schema/authoring use: it can establish
that a requirement is well-formed without claiming operational support. Operational
load, direct verification, and creation/replacement boundaries must require the
running-version check explicitly; a content-only API is not an operational bypass.
Use typed distinctions for content, unsupported-version, and internal setup errors.

Add checks the current layer and every direct local layer already within its
verification scope, including existing dependencies and repeats. An independent
source failure participates in existing ordered batch diagnostics. No questions,
staging, formatting, or mutation occur if any required check fails. Do not fetch
published declarations or resolve transitive layers merely for compatibility.
Future operations must check every layer they actually process; their broader
traversal policy remains separate.

### Explain unsupported declarations without claiming proven incompatibility

Missing, malformed, reversed/empty bounds, and well-formed-but-unmet requirements
are distinct failures. Diagnostics identify the actual selected layer manifest,
`hydragen` when relevant, the declaration and running version for a mismatch,
and an actionable next step. Missing declarations need author review; do not imply
that copying today's generated value proves support.

Illustrative plain mismatch using the established body structure:

```text
Error: Layer 'shared-typescript' does not declare support for Hydragen 2.0.0.

  Layer manifest: ../shared-typescript/layer.yaml
  Supported Hydragen versions: >=1.4.2 <2.0.0
  Tip: Use a Hydragen release within this range, or review the layer
  before changing its 'hydragen' declaration.

  No files were changed.
```

Use the shared diagnostic reference rather than a new body renderer; preserve
escaping, direct-single versus ordered-source-group reports, stderr/nonzero exit,
existing terminal eligibility and NO_COLOR behaviour, warning deduplication, and
truthful state. An unsupported requirement is not a warning in any environment.
Do not suggest `init` over an existing layer, an unimplemented installer, a bypass,
or mechanically widening the requirement as a guaranteed fix.

### Separate development freedom from stable promises

Treat every precedence version below `1.0.0` as development, including
`1.0.0-rc.1`. Do not retain compatibility implementations, migration machinery, or
historical preservation tests solely for those releases. Current correctness and
safe handling still require tests.

For final releases from `1.0.0`, supported public contracts include documented
layer manifest semantics, persisted state, implemented question behaviour,
implemented contribution/rendering behaviour as introduced, and documented CLI
automation. Do not promise unimplemented features, private Rust internals, or
byte-identical cosmetic terminal layout. Patch releases fix supported behaviour
compatibly; minor releases add supported behaviour compatibly; breaking supported
behaviour requires an intentional major release. New majors need not break layers.
Calling a change a bug fix does not excuse breaking a documented contract.

Future-major prereleases are not stable preservation commitments. Nevertheless,
release planning for a proposed stable target must evaluate accumulated impact
against the previous stable release; prerelease labels cannot hide a breaking
change destined for a stable patch or minor. The first stable baseline is 1.0.0;
skipping that baseline requires explicit policy review rather than silent bootstrap.

### Require a reviewable assessment outside executable planning artifacts

Add `docs/versioning.md` as the maintained policy, concise obligations in
`AGENTS.md`, and a compatibility-impact section requirement in OpenSpec guidance.
Every implementation increment must explain the affected contract, old/new
consumer experience, impact, and evidence. Agents must surface uncertain/breaking
changes and must not unilaterally choose a major, weaken tests, or narrow layer
declarations to hide a regression.

For automated checks, keep small structured records under
`changes/versioning/<change-id>.json`, validated by a maintained schema outside
OpenSpec. Records contain an identifier, impact (`none`, `patch`, `minor`, `major`,
or `development`), rationale, affected contracts, and test/evidence references.
References are data for review, not arbitrary commands to execute. Development
records do not create preservation obligations. Executable checks never parse
OpenSpec designs/tasks to decide impact.

Normal CI checks record shape and requires a new assessment for changes to
implementation, maintained schemas, compatibility/check machinery, or support
policy relative to the trusted PR base. A `none` classification is permitted with
rationale, not a claim that a filename scan proves semantics. Pure documentation
changes need no new executable assessment unless they alter the support policy itself. A release
check aggregates records added since the previous stable release, so the strongest
impact determines the minimum increment. Reject development-only classifications
for stable-target behaviour changes. Do not require version bumps for every PR.

Release aggregation must inspect committed assessment history since the stable
baseline, not just today's remaining files. Deleting or downgrading an earlier
unreleased record must not erase its stronger accumulated impact. PR validation
can permit edits to unreleased records without counting those edits as a new
assessment; release readiness retains the historical high-water requirement.
There is no automatic suppression/correction bypass in this increment. A genuine
historical assessment correction needs explicit reviewed evidence and a policy
decision rather than silently approving a weaker release.

### Build the stable-contract harness now, with automatic activation

Use maintained assets under `tests/compatibility/`, not archived schemas or
OpenSpec examples. Provide an executable harness and a versioned corpus index
identifying contract cases, introduction versions, inputs, and expected semantic
outcomes. Current cases can be authored and revised during development; their
presence does not freeze 0.x behaviour. Establish a reviewed nonempty corpus with
the first stable release.

Ordinary CI always tests the harness using synthetic histories and candidates:
development freedom, exact 1.0 activation, first-stable readiness, same-major
preservation, feature additions, major transitions, prereleases, missing evidence,
malformed metadata, and deliberate candidate edits to old expected outcomes.
It also runs the candidate corpus against the candidate binary. No historical
binary matrix or runtime network access is required.

Stable evidence checks use a separate trusted baseline checkout/snapshot supplied
by CI or the release operator, identified by immutable commit. Do not silently use
the candidate branch's edited expectations as the historical oracle, fall back to
main/latest, fetch network resources in the evaluator, or treat an empty baseline
as success.

Trust inputs distinguish the PR comparison base from the previous stable release.
Read historical assessment/corpus bytes from committed Git objects at the supplied
immutable commit, not from a checkout's possibly dirty files; never execute
historical helper code. Validate them using the candidate's maintained machinery.
For same-major advancement, reject removal or alteration of established corpus
cases in the proposed next baseline, even if the candidate still passes the
previous cases today. This keeps a three-release sequence from silently losing
protection after an intermediate index deletion.

PR events use the explicit PR base SHA for assessment comparison; main pushes use
the event's before SHA, and manual runs require an explicit comparison-base input.
These are not automatically previous-stable baselines. Stable preservation takes
a separate immutable stable-baseline input and fails if required context is
absent. CI preserves pinned head checkout/read-only permissions and does no
implicit latest-tag or main fallback.

For same-major final releases, run the accumulated baseline contract cases against
the candidate executable, using the baseline's fixed inputs/semantic expectations;
add new candidate cases independently. Do not mutate historical compatibility
declarations to make a candidate fit. Major transitions require assessment and a
nonempty candidate baseline, but do not automatically carry old-major cases whose
requirements exclude the candidate. Broader support claims retain applicable
earlier contracts; no major bump auto-approves unexplained removals.

A selected historical case may fail due to a genuine error in its test rather than
a product regression. Resolving that requires explicit reviewed evidence and a
baseline correction decision; candidate-side snapshot replacement or an ignore
switch is not a passing result.

### Provide checks now and an explicit future publishing handoff

Implement an offline repository entry point such as
`scripts/check_compatibility.py`, with maintained helper schemas/tests as needed.
It accepts candidate source/binary identity, a stable target version when evaluating
a prerelease, and trusted baseline context. It validates the candidate package/
executable identity, assessment records, corpus presence/results, and appropriate
version movement. Later release checks must establish tag/artifact identity as
well; no tag naming scheme is selected here. Fail closed on missing evidence
required by the selected mode.

Distinguish ordinary PR checking from release readiness. PR checks test machinery
and records without demanding a version bump per commit. Release mode verifies
the intended release increment and cannot report a development skip for a final
stable target. Before 1.0, it requires no actual historical development baseline.
First-stable readiness requires the reviewed candidate corpus and assessment of
the published contract, not a fabricated previous stable release.

A prerelease can be assessed against its intended final target for version-impact
planning, but this must not pretend that a prerelease binary matches historical
release-only declarations. Full final-release readiness requires a candidate
binary built with the final target version and agreement with package identity.
Build/test that final-version artifact before publishing it; do not inject a fake
runtime version, widen frozen declarations, or disable matching in the harness.
Metadata-only prerelease assessment must not be reported as full release readiness.

Document the future release-workflow acceptance criteria and record an explicit
pending item in `openspec/design-questions.md`: use required checks and an
appropriately restricted publishing path, supply independently trusted baseline
context, check the exact candidate/tag/artifact, and fail before publication if
checks fail. Normal CI must exercise stable paths now, while actual tag creation,
baseline publication/distribution, approvals, packaging, and publishing remain
future release work. The check can validate supplied identity and fail on a
mismatch; it cannot itself prove the external operator is trustworthy or prevent
publication through a path that has not yet been protected.

Git evidence operations must disable lazy fetching and executable filesystem
monitor conveniences, isolate inherited routing, and verify the effective
candidate worktree root. A missing local object is an evidence failure, not a
reason to fetch. Bounded subprocess execution must keep its process-group leader
unreaped until final owned group cleanup; never signal the group after reaping.

## Latest-main integration before PR publication

The user requested integration of remote main before opening the PR. The
validated naming checkpoint is `cedf39f1b67befa7306c1e7f2aef8f224e5b11ee`;
freshly fetched main is `0247b19841edc7199ec94b7b2f0aace0f41c8f08`. Use an
ordinary merge, retaining changes from both parents rather than replacing one
side wholesale.

Main's dependency/API updates, standard YAML-tag policy, 512-container JSONC
interpretation and Windows process/job ownership remain authoritative. Add the
new `hydragen` requirement to valid operational fixtures without hiding parser
or question-schema failures behind a missing declaration. Do not add it to
standalone schemas, answer values or opaque I/O samples.

Main's authored help and shared invocation-output state supersede the earlier
always-plain-help and compact-output-no-gap policy. Preserve its help-flag
interface, styling gates, documentation footer, metadata-derived usage and one
eligible opening gap on the first actual output channel. Move the corrected
declaration explanation into the shared init-help block, not an obsolete second
definition.

Keep the approved known-ready author test repair and main's complementary
coverage. Transfer main's bounded fixture diagnostics into the extracted helper;
do not restore the three migrated test bodies. Adapt collector runner/trace
interfaces while preserving production deadlines and the controlled driver's
six-second lifecycle.

Compatibility checks remain steps in the existing Linux `tests` job. Preserve
exactly `tests`, `msrv` and `windows` jobs, three candidate-head checkouts and
one conditional separate stable-evidence checkout, all pinned and
credential-disabled. Keep main's exact-integer 90% coverage policy.

Review resolutions and clean auto-merges against both parents. Fresh integrated
evaluation uses the exact main commit as its comparison base, separately from
previous-stable context. Include `build.rs` in no-OpenSpec source/package checks.
Local Windows-GNU checks establish compilation only; native Windows/Linux and
coverage outcomes must be reported from actual hosted checks after PR creation.
The proposed single-layer answer shorthand remains unimplemented.

## Validation prerequisite: distinguish known-ready selection from best-effort discovery

Final uninstrumented validation exposed intermittent author-selection failures.
The implicated terminal tests submit Name and immediately require specific
optional discovery results. Production deliberately permits unavailable or late
sources and freezes the evidence available within its existing deadlines.
Independent diagnostic runs did not establish the historical failure cause;
one passing trace did demonstrate that the Git deadline can expire while the
overall interaction remains correct.

The user authorised a focused test-reliability repair, not a production policy
change. Prepare an assertion-by-assertion coverage map before implementation and
review it independently; the concrete
[coverage and implementation plan](test-reliability-plan.md) records the review
map. Separate these responsibilities:

- Known-ready selection and UI cases establish their required source records and
  repository evidence through the existing controlled, test-only preparation
  driver before asserting exact ranking, initial focus, source summaries,
  scrolling, actions and selected values.
- Collector cases retain the actual Git/GitHub request, parsing, provenance,
  permission and repository-context checks. Preserve end-to-end production
  dispatch and persisted-author coverage; do not replace the complete integration
  contract with prepared choices.
- Deadline cases deliberately control time and source completion, asserting exact
  fallback, late-publication refusal, frozen choices, cancellation and cleanup.
  Success-path UI tests must not also act as accidental scheduler benchmarks.

Reuse `src/interaction/author_terminal.rs`, the test-only publisher in
`src/author_discovery/mod.rs`, and existing controlled clocks where suitable.
Any necessary extension must remain test-only: no production environment switch,
runtime-version override, new prompt or shipping configuration. A required test
fixture that fails to publish its expected data must fail, not silently choose a
different assertion route.

Do not add warm-ups, sleeps to make sources ready, retry-until-green, ignored
tests, larger production deadlines, or broader accepted outcomes. Review every
removed or relocated assertion against its replacement and keep meaningful
real-process coverage. If the repair exposes a production defect, stop to review
its evidence and proposed fix separately. Historical failures remain in the
verification record, and a test-structure repair must not be described as proof
of their exact scheduling or runtime cause.

## Risks / Trade-offs

- **A declaration is mistaken for certification** → Explain supported range versus
  actual correctness; test supported contracts independently of declarations.
- **Exact development requirements become stale quickly** → This is intentional;
  review and update development layers, rather than retain abandoned semantics.
- **Current package versions do not distinguish different checkout commits** →
  Require distinct precedence versions for distributed incompatible builds;
  explicitly document that local unpublished edits and build suffixes are not
  identified by the requirement.
- **Agents edit code and expectations together** → Validate trusted baseline cases
  independently and require reviewed decisions for historical test corrections.
- **A stable path is never exercised until 1.0** → Test synthetic stable histories
  and readiness failures in current CI.
- **Many fixtures currently omit compatibility** → Update maintained current assets
  deliberately, retain missing/invalid negative tests, and leave archives untouched.
- **A large assessment system burdens development** → One small record per relevant
  increment, no version bump per PR, bounded semantic fixtures, no release workflow
  or historical binary matrix.
- **A release bypasses the evaluator** → Record the publication integration
  obligation explicitly; do not claim an end-to-end release barrier exists today.

## Migration Plan

1. Implement policy and shared declaration semantics with synthetic version tests.
2. Add the generated init field and early operational guard together; update
   maintained fixtures/examples in the same increment so valid paths stay usable.
3. Add diagnostic family tests and bounded real-terminal review.
4. Add the assessment/corpus/evaluator machinery and run it in normal CI now.
5. Update maintained guidance/references and record the future publishing handoff.

Existing development layers must be reviewed and edited manually. Do not insert a
declaration on a failed operation, auto-migrate source layers, or promise that
returning to an older binary is safe. Older binaries cannot retroactively enforce
the field and may ignore it as additional data. There is no production rollout,
release, or compatibility-mode rollback in this planning change.

## Compatibility Impact

Requiring compatibility is an intentional development-breaking change to current
layer manifests and potentially typed library construction. There are no stable
contracts to preserve at the current `0.1.0` baseline. The new runtime guard applies
immediately; only historical stable-preservation obligations wait for 1.0.
Release-check and policy changes do not release or bump Hydragen by themselves.

The follow-up key rename is also classified as `development`: previously,
current development layers used the root `compatibility` field; now they must
use `hydragen` and init writes that key. Former-key-only documents fail before
questions or writes, with no fallback or automatic migration. The new assessment
is `changes/versioning/use-hydragen-declaration-key.json`. Regression coverage
must exercise all formats, init/add and helper interpretation, old-key refusal,
and preservation of additional properties and literal data. Prior validation
remains historical evidence until this increment is independently validated.

The latest-main integration is separately assessed as `development` in
`changes/versioning/integrate-main-layer-compatibility.json`. It combines
previously approved public behavior changes with this declaration requirement;
it must not silently restore superseded help/layout policies, legacy YAML aliases
or older dependency APIs. Both-parent resolution review and fresh combined-source
evidence are required. Pre-merge passes do not establish integrated readiness or
native platform execution.

Operational non-object roots also retain the earlier declaration boundary:
after successful decoding they fail as a typed compatibility-envelope root
schema violation, before metadata extraction. Main's deep-JSONC root regression
must assert that stage with the selected filename and empty instance path, while
still distinguishing parser depth failures. This is an intentional attribution
change from `MetadataError::NotObject`, not permission to accept array roots or
wrap them in an object.

## Open Questions

No unresolved product choice blocks implementation of this bounded design.
Implementation review must verify that the chosen comparison representation and
test harness preserve schema-owned acceptance and the existing Rust MSRV.

Release-workflow mechanics, authority/retention of published baseline snapshots,
tag naming, packaging, and permissions remain deliberately open. This change
defines their interface and acceptance criteria, not their implementation. Future
graph traversal, registry checks, layer migrations, automated requirement editing,
and richer range syntax remain separate increments.

## Sources

- [SemVer 2.0.0](https://semver.org/): development/stable distinction, version
  precedence, and build metadata. Requirement syntax here is Hydragen's explicitly
  defined subset, not part of SemVer itself.
- [npm engines](https://docs.npmjs.com/cli/v11/configuring-npm/package-json/#engines)
  and [Cargo rust-version](https://doc.rust-lang.org/cargo/reference/rust-version.html):
  declaration/enforcement precedents; neither supplies this design's defaults.
- [Copier minimum version](https://copier.readthedocs.io/en/stable/configuring/#min_copier_version)
  and [Terraform required_version](https://developer.hashicorp.com/terraform/language/block/terraform#required_version):
  configuration-tool precedents. Hydragen intentionally refuses unsupported use
  without an override rather than copying warning-only behaviour.
