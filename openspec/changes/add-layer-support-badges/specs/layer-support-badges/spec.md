## ADDED Requirements

### Requirement: Badge identity and declared support

The support badge SHALL use the supplied molecule icon with unchanged geometry,
transparent cut-throughs, and `#15C8EB` fill, standard Shields typography, label
`Hydragen`, and the layer manifest's complete decoded `hydragen` declaration.
It SHALL NOT substitute a layer release, dependency version, executing CLI
version, or generic `layer` value. URL encoding SHALL preserve accepted spelling,
bounds, operators, prerelease/build identifiers, and spacing before native style
transformations; badge limitations SHALL NOT create another acceptance grammar.

The badge SHALL link to Hydragen and use descriptive alternative text without a
manually duplicated version. Guidance SHALL distinguish declared support from
tests, certification, endorsement, and proof of operational eligibility.

#### Scenario: Display a bounded declaration

- **WHEN** a layer declares `>=1.4.2 <2.0.0`
- **THEN** the badge value retains both bounds
- **AND** it neither changes the layer manifest nor makes a test-pass claim

#### Scenario: Preserve build metadata and accepted spaces

- **WHEN** the declaration contains `+build.7` or repeated accepted spaces
- **THEN** the URL carries those characters unambiguously, including `%2B` for plus
- **AND** no shortening or normalisation silently changes the declaration

### Requirement: Approved palette and native styles

Both delivery methods SHALL support `flat` (default), `flat-square`, `plastic`,
`for-the-badge`, and `social`. The branded default SHALL use the cyan icon,
white text, and `#20262e` label/value backgrounds where supported, supplying both
background parameters. Native social's light split layout and lower cyan-icon
contrast SHALL be retained and explained, not silently fixed by recolouring.

Documentation SHALL explain native `for-the-badge` uppercasing of label/value,
including case-sensitive prerelease identifiers, and recommend case-preserving
styles when letters occur. There SHALL be no unsupported casing override claim,
custom renderer, mandatory full wordmark, or colour gallery.

#### Scenario: Choose a style for an exact prerelease

- **WHEN** an author considers `for-the-badge` for `=1.0.0-rc.1+build.7`
- **THEN** guidance explains the uppercase display and possible prerelease ambiguity
- **AND** a case-preserving native alternative is available

#### Scenario: Use native social

- **WHEN** social is selected
- **THEN** the exact cyan icon remains within the native light layout
- **AND** guidance does not promise dark backgrounds or equal icon contrast

### Requirement: Public dynamic delivery

Public YAML/YML, TOML, and JSON badges SHALL use the verified format-specific
Shields dynamic route, explicit anonymously accessible raw source/ref, and
`$.hydragen`. Snippets SHALL include the encoded original icon and presentation.
They SHALL NOT imply README-branch detection, Hydragen multi-file discovery,
schema validation, or immediate cache refresh by Shields.

Positive public/ref evidence SHALL permit the expected URL before the new layer
manifest is pushed, with pending-publication guidance. A missing remote file SHALL
NOT establish privacy or justify inventing a branch. Unavailable/error states
SHALL NOT be replaced by a fabricated requirement.

#### Scenario: Public declaration changes

- **WHEN** an author changes the referenced public layer manifest
- **THEN** the dynamic badge can reflect it after source publication/cache refresh
- **AND** no copied requirement or consistency workflow is needed in the README

#### Scenario: New public layer is not pushed yet

- **WHEN** public visibility and the correct ref are established but the file is absent
- **THEN** installation may insert the known future URL
- **AND** it explains the necessary user commit/push without claiming a live image

### Requirement: Stored-text Shields delivery

Private/non-public repositories and public JSONC SHALL use a stored-text Shields
image URL with the validated declaration encoded in `message`. General JSONC
SHALL NOT be advertised as supported by strict JSON extraction. Shared local
decoding/validation SHALL support all five layer manifest formats.

The privacy contract SHALL explicitly permit requirement, icon, and style data
reaching Shields, but SHALL exclude private source bytes/URLs, credentials, and
signed access tokens. The URL need not identify the private repository.
It SHALL NOT rely on viewer cookies being forwarded to Shields.

This method SHALL use local refresh and read-only consistency CI as specified
separately. It SHALL NOT generate/commit a badge SVG, require a local renderer,
or install automatic README/image writers.

#### Scenario: Private README image

- **WHEN** an authorised reader requests a private README's stored-text badge
- **THEN** Shields can draw the image from its parameters without repository access
- **AND** the declaration may reach Shields but private source/credentials do not

#### Scenario: Public JSONC layer

- **WHEN** a public layer uses JSONC
- **THEN** installation uses a stored-text URL and consistency checker
- **AND** it does not scrape comments with regex or publish a metadata proxy

### Requirement: Approved narrow badge-artwork permission

Maintained brand guidance SHALL record Leyton Blackler's permission to copy,
display, and redistribute the icon as part of a Hydragen support badge in public
or private projects regardless of project licence, without mandatory attribution.
It SHALL retain unchanged-icon and no-endorsement/certification requirements,
exclude unrelated branding, and distinguish this permission from software and
third-party licensing. No blanket project relicensing SHALL be implied.

#### Scenario: Differently licensed layer adopts a badge

- **WHEN** an author checks the permitted badge use
- **THEN** guidance explains the approved narrow display/redistribution permission
- **AND** does not claim badge adoption changes the project's software licence

### Requirement: Optional adoption and maintained assets

Badge adoption SHALL NOT change add, ordinary non-opted-in init, compatibility
syntax, or ordinary local operations' service requirements. Runtime assets,
templates, schemas, and fixtures SHALL live outside `openspec/`; executable
code/tests SHALL NOT load these planning artifacts.

#### Scenario: Use Hydragen without Shields access

- **WHEN** a developer runs ordinary init/add or local badge refresh/check offline
- **THEN** those operations do not fetch badge images
- **AND** image-service availability is not a prerequisite
