# Hydragen versioning and compatibility policy

Hydragen uses [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html).
Before final 1.0.0, formats and behaviour may change intentionally without
preserving old development contracts. From final 1.0.0, patch and minor releases
preserve supported public contracts; breaking those contracts requires an
intentional, reviewed major release.

A layer's required [`hydragen` declaration](layer-compatibility.md) is a
separate support commitment by its author. It is not the layer's release version,
proof of correctness, or a replacement for this release policy.

## Development and the stable boundary

Every version ordered before final 1.0.0 by SemVer precedence is a development
version, including `1.0.0-rc.1`. Precedence compares versions without their build
metadata. There is no obligation to retain old development
interpretations, migration machinery, or historical preservation tests solely
for those versions. Current correctness, filesystem safety, runtime compatibility
enforcement, and tests of the safeguards still apply.

The stable-contract safeguards are built and tested during development, not left
until the first stable release. Historical preservation activates automatically
at final 1.0.0; there is no switch to remember. That release must establish a
reviewed, nonempty first stable baseline: a collection of contract inputs and
expected semantic outcomes against which future releases can be checked. It does
not need a fabricated previous stable release. Skipping the 1.0.0 baseline
requires explicit policy review.

Future-major prereleases are not themselves stable preservation commitments.
However, a prerelease targeting a final stable release must be assessed against
the previous stable release. A prerelease label cannot hide a breaking change
destined for a stable patch or minor.

## What a stable release promises

Supported public contracts include:

- Documented layer manifest interpretation and persisted data.
- Implemented question and answer behaviour.
- Contribution and rendering behaviour as those capabilities are implemented.
- Documented CLI automation, including relevant argument, stream, exit-status,
  and file-change behaviour.

Unimplemented product goals, private Rust implementation details, and incidental
cosmetic terminal layout are not stable contracts. This distinction does not
excuse breaking documented automation or changing persisted values under the
label of presentation.

Stable release increments:

- **Patch:** fix behaviour while preserving supported contracts.
- **Minor:** add supported behaviour while preserving existing contracts.
- **Major:** permit deliberate, reviewed incompatible changes to supported
  contracts.

Calling a change a bug fix does not excuse breaking a documented contract. A new
major need not break layers, need not implement every older major's semantics,
and does not promise indefinite maintenance of old major releases. Broader
support claims still need evidence for the earlier contracts they include.

## Required compatibility review

Every implementation increment must record:

1. Which public contracts it affects, or why none are affected.
2. The consumer's experience before and after the change, including existing
   persisted data and automation where relevant.
3. The impact: `none`, `patch`, `minor`, `major`, or `development`, with a concrete
   rationale.
4. The tests and other evidence supporting that assessment, including gaps or
   uncertainty.

Relevant OpenSpec designs include a **Compatibility Impact** section.
Executable assessment records live separately in
`changes/versioning/<change-id>.json`, validated by the maintained
[assessment schema](../schemas/versioning-assessment.schema.json) outside
OpenSpec. Each record contains `id`, `impact`, `rationale`, `contracts`, and
`evidence`. See the
[assessment for establishing layer compatibility](../changes/versioning/establish-layer-compatibility.json)
for a complete development example. Evidence references are data for review,
never arbitrary commands for the evaluator to execute.

Normal CI requires a new assessment for changes to implementation, maintained
schemas, compatibility/check machinery, or support policy relative to its trusted
comparison base. A reasoned `none` assessment is allowed; a filename scan cannot
prove semantic compatibility. Pure documentation changes need no executable
assessment unless they change support policy. Development assessments document
impact without creating a historical preservation obligation. A version bump
is not required for every PR and is not a substitute for an assessment.

Normal PR review may edit an unreleased assessment record, but editing an existing
record does not count as the new assessment required for a relevant increment.
This editing allowance does not let a later stable release discard impact already
recorded in committed history.

Agents must surface uncertain or breaking changes and stop for a decision when
they cannot establish an acceptable impact. They must not choose a major
unilaterally, narrow a layer's declared support, weaken tests, delete historical
cases, or replace expectations merely to make a regression pass. A genuinely
incorrect historical test needs explicit reviewed evidence and a baseline
correction decision, not an ignore switch.

## Contract evidence and trusted history

Maintained contract cases and their versioned index live under
`tests/compatibility/`. They exercise representative semantic behaviour against
the candidate binary, not identical terminal decoration or every historical
binary. Before stable commitment, current cases may evolve without freezing 0.x
behaviour.

Normal CI runs the PR-mode evaluator for assessments and current candidate cases.
It separately runs helper tests with synthetic histories covering development
freedom, exact 1.0 activation, first-stable readiness, same-major preservation,
later feature additions, major transitions, prereleases, missing evidence,
identity mismatches, and altered historical expectations. PR mode does not itself
rerun that helper suite. Development status does not permit skipping broken
safeguard tests.

Stable preservation uses independently supplied historical context identified by
an immutable Git commit. The evaluator reads historical assessment and corpus
bytes from committed Git objects, not a possibly dirty baseline checkout, and
does not execute historical helper code. Candidate-side edits to expected
outcomes are not the historical authority. The candidate's maintained machinery
validates the supplied data.

The **comparison base** and **previous stable baseline** have different jobs:

- PR checks compare assessments against the explicit PR base SHA. Main pushes
  use the event's before SHA; manual runs require an explicit comparison base.
- Historical stable preservation needs a separate, independently supplied
  immutable stable-baseline commit. A comparison base is not automatically the
  previous stable release.

There is no implicit main/latest fallback or evaluator network fetch. Missing,
malformed, empty, or contradictory required evidence fails rather than becoming
a skip.

For a same-major final release, the candidate runs applicable accumulated stable
cases, including capabilities introduced after 1.0.0. Its proposed next baseline
must retain established cases and expectations even if it still passes them
today: deleting an index entry must not silently remove protection for the release
after it. Candidate cases for new capabilities are added independently. Frozen
historical layer declarations are not widened to fit a candidate.

A major transition needs reviewed impact and a nonempty candidate baseline. It
does not automatically carry old-major cases whose declarations exclude the
candidate, but a major bump does not approve unexplained removals or invalidate
applicable broader support claims.

## Checks versus release readiness

The offline repository evaluator, `scripts/check_compatibility.py`, has distinct
assessment and release-readiness responsibilities:

- Ordinary PR checking validates assessment records and runs candidate contract
  cases without demanding a version bump. CI runs synthetic-history helper tests
  separately.
- Development release evaluation requires no historical development baseline.
- First-stable readiness requires a reviewed, nonempty candidate corpus and an
  assessment of the published contract, not a previous stable release.
- For a later stable target, release and impact modes consider every committed
  assessment state reachable since the previous stable release, plus current
  records, not only the records remaining in the candidate tree. The strongest
  recorded impact determines the minimum allowed increment; deleting a record or
  downgrading its impact later cannot silently erase an earlier stronger
  commitment. A committed `development` classification in that interval,
  malformed assessment evidence, or alteration of stable-baseline assessment
  records fails the check and requires a decision rather than silent omission.

A genuinely incorrect impact assessment requires explicit reviewed evidence and
a correction decision. The initial safeguards provide no automatic correction or
ignore bypass: an ordinary record edit alone does not authorise a lower stable
release increment. Surface the conflict for review rather than silently choosing
the smaller bump.

The evaluator checks agreement between candidate package and executable versions.
Assessing a prerelease against its intended final target is **impact planning,
not full final-release readiness**. A release-only range does not match a
prerelease binary. Full readiness requires building and testing the final-version
artifact with matching package identity, not injecting a fake runtime version,
changing historical declarations, or disabling matching.

### Local setup and invocation

The repository evaluator requires Python 3.11 or newer, a Git executable, and an
isolated Python environment with `jsonschema==4.25.1`. The comparison commit and
its required committed objects must be available in the local candidate repository.
Whenever a stable baseline is supplied—including stable PR checks as well as
release/impact checks—the candidate needs complete, non-shallow history: the
stable-baseline commit must be present locally and be an ancestor of candidate
`HEAD`. The separate `--baseline-repo` supplies
the trusted committed assessment and corpus bytes at that same baseline commit;
it does not replace the candidate's ancestry/history requirement. Prepare missing
history externally before running the evaluator; it never fetches history.

History evaluation is bounded to **2,048 commits** and **8,192 assessment
observations** (record states encountered during evaluation). Exceeding either
limit fails the check rather than truncating history or ignoring stronger impact.

Install pinned Python requirements during setup or CI preparation; evaluator
execution itself is offline and must not install packages. The ordinary Rust CLI
does not require Git, Python, or an external validator.

From the repository root, prepare the environment once:

```sh
python3 -m venv .venv-compatibility
.venv-compatibility/bin/python -m pip install -r scripts/requirements-compatibility.txt
```

Run helper and synthetic-history tests separately from the evaluator with:

```sh
.venv-compatibility/bin/python scripts/run_compatibility_tests.py
```

The candidate corpus is `tests/compatibility/corpus.json`. The evaluator accepts
`--mode pr`, `--mode release`, or `--mode impact`, plus explicit
`--candidate-root`, `--binary`, and `--comparison-base` in every mode.
`--comparison-base` must be the full immutable SHA supplied by the PR event,
push-before context, or manual operator, not a guessed branch name.

For ordinary assessment and candidate checking, after building the candidate:

```sh
.venv-compatibility/bin/python scripts/check_compatibility.py \
  --mode pr --candidate-root . --binary target/debug/hydragen \
  --comparison-base "$COMPARISON_BASE"
```

Set `COMPARISON_BASE` to that independently supplied full SHA. For stable checks
after the first final 1.0.0 release, additionally supply `--baseline-repo` and
`--baseline-commit` for the trusted previous stable history. For example, with
`BASELINE_REPO` naming that local repository and `BASELINE_COMMIT` its full
immutable commit:

```sh
.venv-compatibility/bin/python scripts/check_compatibility.py \
  --mode release --candidate-root . --binary target/debug/hydragen \
  --comparison-base "$COMPARISON_BASE" \
  --baseline-repo "$BASELINE_REPO" --baseline-commit "$BASELINE_COMMIT"
```

For development or first final 1.0.0 readiness, use release mode without inventing
a historical stable baseline. All modes still require a comparison base. Release
mode checks the actual package/binary identity; build the artifact from the
candidate source and version you intend to evaluate. Full stable readiness
requires the final-version artifact, not a prerelease assessed for its intended
final target.

Only prerelease impact planning uses `--target-version`. As a **hypothetical**
example, when the candidate package and binary identify themselves as
`1.1.0-rc.1`, planning for final 1.1.0 uses:

```sh
.venv-compatibility/bin/python scripts/check_compatibility.py \
  --mode impact --candidate-root . --binary target/debug/hydragen \
  --comparison-base "$COMPARISON_BASE" \
  --baseline-repo "$BASELINE_REPO" --baseline-commit "$BASELINE_COMMIT" \
  --target-version 1.1.0
```

This is not release readiness. Rebuild with the final package version and run
release mode on that exact binary before treating the final artifact as ready.
Missing context required by a mode is a failure, not permission to substitute the
candidate's own history.

## Pending release-workflow integration

There is intentionally no tagging or publishing workflow in this increment.
A successful local or CI check is not an unavoidable publication barrier.
The evaluator can reject contradictory supplied identity or evidence; it cannot
authenticate an external operator's trustworthiness or protect a publishing path
that has not been restricted.

Future release automation must:

- Make the compatibility/versioning checks required and restrict the publishing
  path so missing or failed evidence prevents publication.
- Supply independently trusted comparison and stable-baseline context with
  appropriate authority, distribution, and retention.
- Establish agreement between the checked source, release tag, and exact
  final-version artifact; a package/executable version match alone is insufficient.
- Test the final-version artifact without bypassing prerelease matching rules.
- Define approvals, packaging, baseline publication, and permissions, and review
  how the checks could be bypassed.

This remains an explicit pending item in the
[shared design questions](../openspec/design-questions.md), under “Release workflow
and compatibility integration”.
Passing the current checks does not complete that obligation or create a release.
