## Context

`FOUNDATIONS.md` contains the maintained comparison of existing approaches. Its
entries explain a useful case, the core tradeoff, dated maintenance evidence where
applicable, and Hydragen's intended improvement. There is no existing bitx entry
or comparison capability in the maintained specifications.

The current bit.dev documentation presents bitx as the next generation of Bit:
software units with identities, APIs, versions, and dependents, alongside existing
component-development workflows. This overlaps with Hydragen's reuse goals but
does not establish the same contract as Hydragen's intended file inheritance,
workspace rendering, and contribution capture.

This design makes editorial decisions explicit because an oversimplified comparison
could misrepresent both products. The audience is developers who have not read the
preceding conversation.

## Goals / Non-Goals

**Goals:**

- Extend the existing comparison in place with a useful, balanced bitx entry.
- Explain the practical distinction between composing software units through APIs
  and composing inherited project content with explicit local contributions.
- Preserve the foundations' distinction between goals and demonstrated behaviour.
- Make factual claims traceable to primary sources.

**Non-Goals:**

- Implement or select Bit integration, a registry, rendering, contribution capture,
  conflict resolution, or agent interfaces.
- Benchmark either tool, recommend migrating Hydragen to Bit, or rank one reuse
  mechanism above another for every project.
- Add an exhaustive product matrix, rewrite unrelated comparisons, change the
  glossary, or duplicate the comparison in the README.
- Implement the pending maintenance-snapshot automation.

## Decisions

### Add one entry near shared packages and monorepo workflows

Place a bitx-focused entry after Shared packages and configuration and before
Monorepos and workspaces. Use the existing Good for, Core tradeoff, Maintenance,
and Hydragen's goal fields. Mention classic Bit and Bit Cloud only as needed to
explain lineage and capability boundaries.

This puts the comparison beside related reuse mechanisms without adding a parallel
comparison document. Separate long entries for classic Bit, bitx, and Bit Cloud
would repeat context and make the foundations harder to scan.

### Compare reuse contracts, not file extensions

Explain bitx's software units and dependency/API graph, including independent
versioning and reuse across repositories. Acknowledge source editing and forks
where necessary to avoid presenting it as immutable package consumption.

Contrast that with Hydragen's intended ability to render inherited project files
and capture additions, modifications, and deletions separately from unchanged
inherited content. Use a short configuration or coding-agent Markdown example to
make the practical consequence clear. Reuse the existing scenarios rather than
adding a duplicate scenario unless research reveals a genuinely distinct need.

Do not infer that bitx cannot contain arbitrary files or support custom integration.
A recorded fork origin alone does not demonstrate Hydragen's contribution-storage
contract; conversely, lack of documentation is not proof that a workflow is
impossible. Keep unverified claims out of the final comparison.

### Use current primary sources and bounded claims

Start implementation research with:

- [bitx introduction](https://bit.dev/docs/intro)
- [Units](https://bit.dev/docs/units)
- [Contracts and verdicts](https://bit.dev/docs/contracts)
- [Develop and run](https://bit.dev/docs/develop)
- [Fork reference](https://bit.dev/cli/fork)
- [Classic Bit introduction](https://bit.dev/docs/classic/intro)
- [bitx migration guide](https://github.com/Cocycles/bitx/blob/main/docs/migration-guide.md)
- [bitx repository](https://github.com/Cocycles/bitx)

Recheck the sources during implementation rather than treating this conversation
as evidence. Link material claims from the foundations using its reference-link
style. Distinguish local functionality from Bit Cloud capabilities and language
support from alpha or unavailable export support when making those claims.
If official pages disagree about maturity, report the attributed, dated evidence
or omit the unnecessary label instead of choosing the most favourable claim.

Keep detailed evidence and caveats in source links or a short verification record
in this change, not a feature catalogue in the foundations. Do not repeat vendor
benchmarks as measured Hydragen comparisons.

### Keep maintenance observations separate from product judgement

At implementation time, inspect the official bitx repository's default-branch
commit, GitHub release, and archival state. Record the actual check date and
primary-source links alongside the entry. Report unavailable evidence honestly;
do not infer abandonment from age or conflate a GitHub release with all publishing.

The pending `automate-maintenance-snapshots` proposal assumes fourteen repositories.
Note any resulting future-inventory discrepancy in this change's verification
record, without implementing automation or silently promising that bitx is covered
by an existing scheduled process.

### Preserve unresolved product decisions

The comparison touches design questions 3 (workspace and tool dependency),
4 (local changes), 5 (partially shared files), 6 (updates), 7 (product boundaries),
and 9 (agent interfaces). It resolves none of their outstanding mechanics.
Describe existing agreed goals without selecting new behaviour.

No design-question or glossary update is required solely to add an alternative.
If implementation identifies a genuine new product decision, surface it rather
than settling it through comparison wording.

### Describe potential coexistence without promising integration

The agreed comparison stance is that the tools are potentially complementary,
with overlapping reuse responsibilities and unverified workspace integration.
One useful division is packages or Bit units owning shared libraries with APIs,
while Hydragen layers supply shared configuration, agent instructions, and other
project content. This is an example, not a restriction on what layers can contain.

Explain the practical risk of giving both tools authority over the same shared
implementation. Hydragen's content dependencies and bitx's software dependencies
describe different relationships; their graphs and versions need not match.
bitx tracking/configuration state and commands that change files would need an
explicit ownership and preservation policy in a future integration design.

Read-only bitx analysis of a rendered workspace is a plausible lower-coupling
starting point, not a tested workflow. Keep the foundations' wording concise:
potential complementarity and the ownership caveat are essential; detailed
integration mechanics belong in future work.

This records an editorial conclusion, not a new interoperability requirement or
resolution of the open workspace, capture, and update questions.

## Risks / Trade-offs

- **Rapidly changing bitx documentation** → Recheck during implementation, date
  time-sensitive claims, and prefer stable conceptual distinctions.
- **An unfair “code versus files” distinction** → Acknowledge packaging, source
  editing, and fork workflows; explain the actual contribution-model difference.
- **Planned Hydragen features read as available** → Use explicit goal language
  and retain the prototype limitation established in the README.
- **Comparison grows into a feature catalogue** → Keep one scannable entry,
  supporting links, and a concrete example rather than exhaustive capabilities.
- **New repository omitted from future automation** → Record the handoff explicitly;
  keep automation implementation in its separate change.

## Migration Plan

This is a documentation-only update. Review and merge the focused foundations diff;
no installation, migration, version bump, or runtime test changes are needed.
If correction is necessary, revise or revert only the newly authored comparison
and its references.

## Open Questions

No blocking product decisions are needed. Implementation must verify current
product facts and maintenance evidence before choosing final wording. Hydragen's
existing unresolved composition and update questions remain open.
