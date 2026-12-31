# Layer compatibility

Every layer manifest requires a `hydragen` string declaring which versions
of the Hydragen CLI the layer supports. This applies to root layers and dependent
layers in all five supported formats.

For this development version, a minimal `layer.yaml` is:

```yaml
name: shared-agent-rules
hydragen: =0.1.0
```

The declaration is about **Hydragen**, not the layer's own release version, its
dependency versions, the generated project's toolchain, or compatibility between
layers. An optional `$schema` helps editors and validators; it does not select
Hydragen's behaviour or cause a schema download.

## Accepted requirements

Hydragen supports two explicit forms:

- **Exact:** `=VERSION`, where VERSION is a complete
  [SemVer 2.0.0](https://semver.org/spec/v2.0.0.html) version. Prerelease and build
  identifiers are allowed, for example `=0.1.0` or `=1.0.0-rc.1+build.7`.
- **Bounded:** `>=LOWER <UPPER`, including the lower release and excluding the
  upper release. Both endpoints must be complete versions with no prerelease or
  build identifiers, and the lower must precede the upper. One or more ordinary
  ASCII spaces separate the clauses.

For a **hypothetical stable release**, `>=1.4.2 <2.0.0` supports final releases
from 1.4.2 through the rest of major version 1, but not 1.4.1 or 2.0.0. After
review and testing, an author could instead declare support across majors, such
as `>=1.4.2 <3.0.0`. A manually declared range containing 0.x releases is also an
author's assertion; it does not create a Hydragen preservation promise for them.

Bare or partial versions, `v` prefixes, wildcards, tags, caret/tilde shorthand,
commas, unions, and other operators are not supported. For example, `0.1.0`,
`>=1.4`, `^1.4.2`, `*`, and `latest` are invalid. Surrounding whitespace, tabs
between range clauses, and line breaks are invalid too; Hydragen does not trim
or repair requirements. Equal or reversed bounds are invalid, not merely a
requirement that the current CLI fails to match.

### Prereleases and build metadata

Bounded ranges exclude **every prerelease CLI**, even one numerically between
their endpoints. Prerelease support needs an exact declaration: `=1.0.0-rc.1`
matches that prerelease, not `1.0.0-rc.2` or final `1.0.0`.

Matching follows SemVer precedence, including numeric comparison of numeric
prerelease identifiers. Numeric components are not limited to a fixed-size
machine integer; schema-valid larger components remain eligible. Build metadata
does not affect precedence:
`=0.1.0+build.7` also matches `0.1.0+build.8`. An exact requirement is therefore
not a binary fingerprint or a checkout identifier. Incompatible distributed
development builds need different precedence versions, not just different build
suffixes. Unpublished local edits sharing a package version are not distinguished
by this declaration.

## Init supplies a conservative default

Guided, flag-only, and library init all derive `hydragen` from the executable's
build-supplied package version:

- A 0.x build or **any prerelease** writes `=VERSION`, retaining its complete
  version text. This checkout at 0.1.0 writes `=0.1.0`.
- A final release with major version at least 1 writes an inclusive minimum of
  that release and an exclusive next-major bound, without build metadata.
  **Hypothetically**, 1.4.2 or 1.4.2+build.7 writes `>=1.4.2 <2.0.0`.

There is no compatibility question, input flag, lookup, or extra completion
message. The default is a conservative starting commitment, not a discovered
oldest working version.

Canonical logical field order is `$schema`, `name`, `author`, `description`,
`hydragen`, `dependencies`, `questions`, `answers`, then lexical extra keys,
skipping absent fields. Any otherwise valid input order is accepted. TOML places
value assignments before child tables, so an object author can appear after
`hydragen` without changing the values:

```toml
name = "shared-agent-rules"
description = "Coding-agent instructions shared across our projects."
hydragen = "=0.1.0"

[author]
name = "Example team"
```

## Enforcement and recovery

Hydragen checks the selected layer manifest's root and `hydragen` declaration before
compiling its questions or completing other version-sensitive interpretation.
Parsing and internal validator/version setup errors remain distinct failures.
An independently valid name can identify the layer; otherwise its selected file
still identifies the failure.

Missing, null, non-string, malformed, empty/reversed, and valid-but-unmet
requirements stop processing with a nonzero exit and a diagnostic on standard
error. A mismatch reports the selected file, declaration, and running version.
It means the layer **does not declare support**, not that Hydragen has proved
the layer would malfunction.

There is no warning-and-continue route, force/ignore setting, confirmation
override, automatic download, or version switcher. The check is offline and
read-only. A failure does not open answer prompts, stage an update, format a
file, insert a declaration, or fall back to another format or ancestor layer.
Explicit help, version, and argument-usage handling still finish before layer
discovery.

To recover:

- **Missing declaration:** ask the layer author to review its expected behaviour
  and add a tested support requirement. Copying the current init default alone
  does not establish support; init is not an overwrite or repair command.
- **Invalid declaration:** correct its type, syntax, or bound ordering after
  reviewing the intended support. Do not replace an unknown requirement with a
  fabricated range.
- **Unmet declaration:** use a Hydragen release the layer supports, or review and
  test the layer before deliberately changing its requirement.
- **Internal setup failure:** resolve the CLI/schema setup problem; changing a
  valid layer requirement is not the remedy.

For `add`, checks cover the current layer, all existing direct local dependencies,
and all requested local targets, including repeats, answer-only updates, and
formatting-only updates. One failed check prevents the entire update.
Genuinely new local relationships also check for a path back to the destination,
including compatibility of transitive local layers that must be read for that
check. Re-adds and answer-only/formatting-only updates do not gain a transitive
audit. Published sources are not fetched; offline acceptance of a published
reference establishes neither its existence nor its compatibility.

For `remove`, check the selected current layer before interpreting dependencies
or answers, and preserve its accepted declaration text through the candidate
proof and update. Name-based selection also needs compatibility for every local
source whose identity is required. Exact-reference selection and cleanup do not
depend on source identity or eligibility. An optional selected-source lookup for
the supplementary display name may silently fall back to the reference alone
when that source is ineligible. This does not bypass the current-layer gate or
allow unrelated invalid data to change.
See the [removal integration decision](../openspec/changes/integrate-main-removal/design.md)
for the operation-specific boundary. Future operations must check the layers
they actually process.

## Maintaining the declaration

Do not edit `hydragen` merely because you run a later supported CLI.
In a **hypothetical stable example**, 1.7.0 can update a layer declaring
`>=1.4.2 <2.0.0` without raising its minimum. Even a formatting-only add preserves
the accepted declaration text, including multiple separating spaces.

Raise the minimum when the layer adopts a capability unavailable at its old
minimum, or when its author deliberately changes support. Lowering the minimum
or extending the upper bound requires deliberate review and testing of the
additional versions and relevant behaviours. Hydragen never widens or refreshes
the declaration automatically.

Three things remain distinct:

- **Declared support:** the layer author's commitment expressed by the field.
- **Test evidence:** observed behaviour for the versions and cases actually tested,
  not proof of every possible composition.
- **Hydragen's release policy:** development freedom before final 1.0.0 and
  preservation of supported stable contracts within a major; see
  [versioning](versioning.md).

## Existing development layers and older binaries

Existing development layer manifests without `hydragen` need explicit author
review and manual editing before use with an enforcing CLI. Hydragen does not
preserve or migrate historical pre-1.0 formats solely to keep those layers working.

The former development key `compatibility` is not an alternative spelling.
Supplying only that key still fails for missing `hydragen`; a valid former-key
value cannot override an invalid `hydragen` value. If valid `hydragen` is present,
an additional `compatibility` property remains ordinary uninterpreted data and is
preserved by updates, like other extra properties. Nested literal keys are not
renamed.

Older binaries cannot retroactively gain this guard. Some accepted unknown fields
as data and may ignore `hydragen`, just as string-only author implementations
cannot understand newer object authors. A declaration cannot make those binaries
safe, prove that a matching binary implements every expected feature correctly,
or protect a workflow that never runs an enforcing CLI.

See the [maintained layer manifest schema](../schemas/layer-manifest.schema.json)
for content rules and the [compatibility design](../openspec/changes/establish-layer-compatibility/design.md)
for the enforcement boundaries. Dependency application, full-graph validation,
published dependency upgrades, and migrations remain separate capabilities.
