## Why

Hydragen already uses `https://hydragen.dev/schemas/…` to identify schemas, but
those identifiers currently resolve only inside its offline compatibility checker.
Now that the maintainer controls the domain, serving the schemas there would let
editors and external validators retrieve authoritative definitions, while leaving
`https://hydragen.dev/` available for the planned landing page.

## Context and Rationale

### Editor assistance is the main benefit

A JSON Schema describes a document's allowed fields, value types, and constraints.
An editor that supports it can provide:

- **Validation:** flag missing required fields, wrong value types, and invalid
  layer names or version declarations while the developer edits.
- **Autocomplete:** suggest supported field names and, where declared, allowed
  values.
- **Inline documentation:** show field descriptions without making the developer
  leave the file to consult a reference.

For example, an editor could flag a missing `hydragen` declaration or suggest
known root fields in a layer manifest. Actual assistance depends on the editor,
its extensions, and their support for JSON Schema and the file format. Hosting
does not guarantee equivalent JSON, JSONC, YAML, or TOML support.

The layer manifest schema serves layer authors. The compatibility-corpus and
versioning-assessment schemas primarily serve contributors editing Hydragen's
repository data; hosting them does not make those files part of an ordinary
layer's configuration.

### Remote hosting is convenient, not technically required

Editors and external validators can also use a local schema file. A public URL
provides a shared, discoverable address without requiring each developer to
obtain and maintain a local copy. It also lets external tools resolve references
between the published schemas.

A schema URI can identify a schema without being a downloadable address. The
existing Python checker uses the `hydragen.dev` URI as a name mapped to a bundled
file and explicitly refuses external retrieval. Hosting adds the ability for
external tools to download a schema at that address; it does not fix a missing
runtime dependency. The maintainer's registration of the domain establishes
control of the namespace, but does not itself configure DNS, HTTPS, or hosting.

### Editors still need a schema association

An editor must know which schema applies to a file. Depending on the editor and
format, this can be supplied through editor settings, a supported in-document
`$schema` declaration, or another supported association mechanism. Making a URL
reachable does not automatically associate every `layer.*` file with it.

The design should document a supported association route and verify a concrete
editor workflow, rather than promise automatic discovery. This proposal does not
choose a universal association mechanism or change init to emit `$schema`.
Schema selection must also account for the intended CLI version: retrieving the
newest schema is not proof that its rules match an older executable.

### Formatting and operational checks remain separate

Editor formatters control presentation such as indentation, spacing, and quoting.
JSON Schema generally does not enforce field order or reproduce Hydragen's
canonical layer manifest output. Hosting is therefore primarily for validation,
completion, and documentation, not a formatting service.

Hydragen continues to validate against bundled schemas offline. Editor feedback
cannot replace checks such as whether a valid `hydragen` declaration supports
the running executable, whether local dependencies can be resolved safely, or
whether a filesystem update can be completed safely. A schema-valid document is
not necessarily eligible for every operation. Neither unavailable hosting nor an
editor's inability to retrieve a schema should prevent CLI work that already
works offline.

## What Changes

This is an initial draft for review, not an approved deployment design.

- Serve maintained JSON Schema files over HTTPS beneath
  `https://hydragen.dev/schemas/`, initially proposing these addresses:
  - `https://hydragen.dev/schemas/layer-manifest.schema.json`
  - `https://hydragen.dev/schemas/compatibility-corpus.schema.json`
  - `https://hydragen.dev/schemas/versioning-assessment.schema.json`
- Keep `/` for the intended Hydragen landing page. Schema requests must return
  schema JSON, not landing-page HTML or a website fallback. Landing-page content,
  visual design, and framework selection are separate work.
- Publish from the maintained files in `schemas/`, without introducing a second
  hand-maintained set or publishing archived OpenSpec schema snapshots.
- Preserve existing offline CLI and compatibility-checker behaviour. Hosted
  schemas are an optional resource for external tools, not a runtime prerequisite
  or a replacement for bundled validation and CLI-version eligibility checks.
- Establish a checked, repeatable publication process with traceable source
  identity, appropriate JSON response headers, and checks for reference resolution
  and coexistence with the landing-page route.
- Document the addresses, intended consumers, and update policy before presenting
  them as available. Decide whether release-specific addresses are also needed;
  do not silently treat an unversioned schema as correct for every CLI version.

## Capabilities

### New Capabilities

- `schema-hosting`: Public HTTPS schema delivery under the project domain,
  maintained-source publication, landing-page route separation, and verification
  without changing offline operational validation.

### Modified Capabilities

None proposed at this stage. Hosting does not change layer manifest acceptance,
init output, CLI behaviour, or the meaning of existing schema definitions.

## Impact

- Likely implementation areas are static-site or hosting configuration, a schema
  publication workflow, deployment verification, and focused usage documentation.
  Provider, repository layout, and deployment tooling remain undecided.
- Existing schema identifiers and references in
  `schemas/compatibility-corpus.schema.json`,
  `schemas/versioning-assessment.schema.json`, and
  `scripts/compatibility_support.py` establish the proposed URL paths. The layer
  manifest schema currently has no `$id`; whether to add one needs a separate
  reference-resolution review rather than an assumption that hosting requires it.
- No DNS changes, hosting purchases, credentials, public deployment, or runtime
  changes are authorised by this draft.

### Compatibility Impact

Today, bundled validation works without the domain being reachable. After
implementation, that remains true, while external tools can optionally retrieve
schemas from the documented addresses. No stored layer manifest needs migration,
and init must not start emitting `$schema` as an incidental hosting change.

The draft proposes an additive distribution capability, not a change to schema
acceptance or CLI support policy. The eventual design must assess the new public
URL/update contract and record implementation impact under the existing
[versioning policy](../../../docs/versioning.md). No release increment or
historical schema-retention promise is selected here.

Implementation evidence should cover served JSON matching the selected maintained
sources, resolvable references, response headers, missing-schema responses that
do not return the landing page, and unchanged offline checks with network access
unavailable. None of these deployment checks has been performed for this draft.

## Open Questions

- Which hosting provider and deployment arrangement should serve the landing page
  and `/schemas/…` on the same domain?
- What reviewed source revision triggers schema publication, and how are failed
  deployments, rollback, and publication permissions handled?
- Do unversioned addresses track a release or the development branch? Are
  immutable release-specific URLs needed, and what retention policy applies?
- Which cache and cross-origin response policies support the intended editors
  and validators without leaving updates unexpectedly stale?
- Should `/schemas/` itself provide a human-readable index, and where should
  documentation explain schema selection and the limits of editor validation?
- Which editor and file-format integrations should be verified initially, and
  which schema association instructions should be documented for each?

These decisions belong in the subsequent design and specifications. Schema
publication does not complete the separately pending CLI release/publishing
integration in design question 16.
