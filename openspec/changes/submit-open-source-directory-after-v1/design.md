## Context

Hydragen is currently a prototype. Its foundations distinguish intended reuse
benefits from implemented capabilities; promotion must preserve that distinction.
The maintainer wants to retain this directory opportunity without acting before
v1 is released.

As observed on 2026-12-28, the directory's
[submission page](https://trustopensourcealternative.com/submit) permits free
submission without a backlink and offers an optional seal after approval. Its
[rubric](https://trustopensourcealternative.com/how-we-check) covers licensing,
paywalls, maintenance, repository age, export, and installation. These are dated
observations to recheck, not permanent assumptions or a security assessment.

## Goals / Non-Goals

**Goals:**
- Retain an actionable post-v1 checklist.
- Keep release timing, submission, approval, and badge review distinct.
- Ensure external claims describe the released product accurately.

**Non-Goals:**
- Submit now, publish the repository, or add a seal in this increment.
- Automate submission, schedule reminders, or block a release on directory approval.
- Define what features v1 must contain or require a perfect directory score.
- Change Hydragen's licence, support policy, or core product foundations.

## Decisions

### Use a published final release as the earliest trigger

Wait for a public final v1.0.0 or later release, recording its release URL and
version before proceeding. A `1.0.0-rc.1` build, an unreleased version declaration,
or a planned release is insufficient. This is an earliest eligibility gate, not a
deadline or an automatic submission trigger.

Submitting immediately was considered but rejected to respect the maintainer's
timing decision and avoid promoting unfinished goals as current capabilities.
This does not settle the broader audience, source-discovery, or registry questions
in `openspec/design-questions.md`.

### Recheck suitability and submit manually

After the gate, confirm that the repository is publicly accessible without
changing its visibility as part of this work. Revisit the directory's terms,
rubric, and editorial fit. Record the review and submission outcome here; if
conditions are unsuitable, retain a dated reason for deferral rather than force
submission.

Use the actual released installation method, licence, supported workflows,
limitations, and open file formats. Leave the paid-alternative field blank unless
a specific comparison is justified. A rubric's repository-age check is not a
reason to fabricate history or promise approval.

### Decide on a seal only after reviewing the published listing

Approval alone does not mandate a badge. Confirm that the listing concerns the
correct repository, represents its capabilities and licence accurately, and that
the seal and destination work without credentials. Seek corrections for inaccurate
claims before embedding it.

If worthwhile, prepare a reviewed README update using the directory's actual
issued URLs rather than guessed endpoints. Reconcile the then-current
`readme-badges` specification and local assertions in that follow-up: the current
specification restricts badge types, providers, count, and layout. This proposal
does not silently override those rules or select a future layout.

Keep any seal modest and accessible, with an accurate alternative label and a link
to the listing. Do not call it a security certification or a guarantee of
correctness, comprehensive testing, or production readiness. Preserve useful
introductory content and normal wrapping.

## Risks / Trade-offs

- Directory policy or quality changes → Recheck primary pages at execution time;
  record concerns and defer if necessary.
- A trust seal overstates the assessment → Review listing and label together and
  omit the seal if its meaning cannot be presented accurately.
- External images fail → Keep licensing and capability explanations in text and
  keep badge services outside builds, tests, and runtime requirements.
- Manual follow-up is overlooked → Keep this change open with unchecked release-
  gated tasks; no automatic reminder is implied.

## Compatibility Impact

- **Affected public contracts:** None in this planning-only increment.
- **Old/new consumer experience:** CLI, persisted configuration, installation,
  support policy, and current README remain unchanged. Future readers could gain
  an external listing link if a separately reviewed seal is adopted.
- **Impact:** `none`; no executable assessment is required for planning documents
  that do not change support policy.
- **Evidence and uncertainty:** Current scope is limited to this OpenSpec change.
  Future seal URLs, layout, and any necessary check changes remain unknown and
  must be assessed in the follow-up; build/test assets must remain outside OpenSpec.

## Open Questions

- Does the directory remain useful and suitable after the release gate?
- Does an accurate approved listing provide enough reader value to justify a seal,
  and where would it fit the README at that time?

Neither question prevents recording the deferred work now. No foundations or
glossary update is needed: this is a promotion follow-up, not a new product belief
or term.
