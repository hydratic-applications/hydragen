## MODIFIED Requirements

### Requirement: Every layer has identifying metadata

Every layer MUST have a layer manifest declaring its name and `hydragen`.
The name MUST satisfy the shared layer-name requirements. Compatibility MUST
satisfy the layer-compatibility specification. Author and description MUST be
optional independently of each other. Description, when supplied, MUST be a string
containing at least one non-whitespace character. Author MUST be a non-blank
string or an object with a required non-blank `name` and independently optional
`email` and `url`, according to the author representation requirement. Accepted
values MUST be preserved without normalisation. These rules MUST apply to both
root and dependent layers, whether intended primarily for reuse, as working
projects, or both.

#### Scenario: Root layer metadata

- **WHEN** a root layer is defined
- **THEN** its layer manifest declares a valid layer name and compatibility requirement
- **AND** author and description can each be omitted

#### Scenario: Dependent layer metadata

- **WHEN** a dependent layer is defined
- **THEN** its layer manifest declares a valid layer name and compatibility requirement
- **AND** author and description can each be omitted

### Requirement: A schema describes metadata requirements

The layer manifest format MUST have a maintained JSON Schema at
`schemas/layer-manifest.schema.json`, using JSON Schema Draft 2020-12. The schema
MUST require an object with a valid layer name and compatibility string, permit
optional author in its string/object forms and optional description with its
non-blank string rule, and define the optional ordered dependency array and
source-reference syntax. Optional metadata MUST be independently omittable, not
represented by blank strings or `null`.

Shared definitions in that schema MUST determine name, author, nested author
fields, reference content validity including exact published versions, and
compatibility expression lexical validity. Field checks, parsed-content checks,
every format loader, init input/defaults, and complete candidates before writing
MUST use those definitions rather than duplicate constraints in independent
predicates or separate field schemas. Compatibility interpretation MUST evaluate
ordered bounds and running-version support separately, using schema-validated
components rather than a second version acceptance grammar.

The same content rules MUST apply after parsing every supported format. The CLI
MUST NOT require an external runtime validator or add a `$schema` property to
generated layer manifests. The schema MUST permit an optional `$schema` property
containing a non-blank string and MUST permit unknown properties without
interpreting them. A supplied `$schema` MUST NOT select another validator or cause
retrieval. Unknown-field acceptance MUST NOT make an invalid known compatibility,
dependency, or author field acceptable.

Schema validation MUST NOT perform filesystem or network access, establish
cross-layer name uniqueness, choose registry versions, define how layers combine,
or replace filename, repository-location, safe-write, or operational compatibility
checks.

#### Scenario: Missing name

- **WHEN** a layer manifest omits name
- **THEN** it fails validation against the schema in every supported format

#### Scenario: Missing compatibility

- **WHEN** a layer manifest has a valid name but omits compatibility
- **THEN** it fails validation in every supported format without a legacy default

#### Scenario: Optional metadata is omitted

- **WHEN** a layer manifest contains a valid name and compatibility and omits author and description
- **THEN** it passes content validation in every supported format when its other known fields are valid

#### Scenario: Optional metadata is supplied independently

- **WHEN** a layer manifest contains a valid name and compatibility and supplies a valid string/object author, a non-blank description, or both
- **THEN** those metadata values pass validation in every supported format
- **AND** their accepted content and author representation are retained unchanged

#### Scenario: Supplied metadata is invalid

- **WHEN** name or a supplied description is blank, whitespace-only, or not a string, including null, author violates its definition, or compatibility violates its required definition
- **THEN** it fails validation in every format that can represent the value
- **AND** the loader does not coerce invalid data or treat explicit null as omission

#### Scenario: Name violates the new naming policy

- **WHEN** a layer manifest uses an uppercase, overlength, or otherwise invalid layer name
- **THEN** field and complete-content validation reject it through the maintained schema
- **AND** no path silently normalises it into a valid name

#### Scenario: Content is not an object

- **WHEN** layer manifest content is a JSON string, number, boolean, array, or null
- **THEN** it fails validation against the schema

#### Scenario: Editor schema reference is supplied

- **WHEN** otherwise valid content includes a `$schema` property
- **THEN** content validation accepts a non-blank string and rejects blank or non-string values
- **AND** validation does not retrieve the referenced address/path or replace the bundled schema

#### Scenario: Content includes an additional property

- **WHEN** otherwise valid content includes a property outside the schema's defined properties
- **THEN** content validation accepts it without interpreting its value
- **AND** that acceptance does not establish that its behaviour is supported

#### Scenario: Schema document is checked

- **WHEN** the maintained schema is validated against the Draft 2020-12 meta-schema
- **THEN** it is a valid JSON Schema document for that draft

### Requirement: Field order is a presentation convention rather than a validity rule

Hydragen MUST accept otherwise valid layer manifests regardless of root or nested
member order, without order-specific warnings or schema checks. Duplicate-key,
format, content, and compatibility rules MUST remain unchanged by field order.

Tool-written destination output and maintained general-usage examples MUST follow
canonical logical root order `$schema`, `name`, `author`, `description`,
`hydragen`, `dependencies`, `questions`, `answers`, then lexical extra keys,
skipping absent fields. Only the root author object receives name/email/url
preferred ordering; other object members use lexical order and arrays retain their
exact order. TOML native value/table syntax groups MUST govern physical placement
at every object/table level; preferred or lexical order MUST apply within each
group. Successful add MUST canonicalize its destination while preserving all
decoded values, including compatibility. Loading alone MUST remain read-only.
Examples specifically demonstrating accepted alternative layouts MUST remain
permitted. This convention MUST NOT require optional fields or retrieve `$schema`.

#### Scenario: Nonpreferred input order is valid

- **WHEN** fields arrive in a valid alternative order, including dependencies or compatibility before name
- **THEN** loading accepts them without an ordering warning
- **AND** a successful destination write uses canonical output rather than preserving physical order

#### Scenario: Optional and additional properties use another order

- **WHEN** an otherwise valid layer manifest interleaves optional or additional properties
- **THEN** loading preserves decoded values without order-specific diagnostics or rewriting

#### Scenario: Preferred layout is shown to developers

- **WHEN** a maintained general-usage example shows the defined root fields
- **THEN** it groups name, author, and description before compatibility, immediately followed by dependencies in the logical preferred order
- **AND** field placement remains a convention rather than a validity condition

#### Scenario: Ordering flexibility does not bypass content or syntax rules

- **WHEN** a layer manifest has repeated keys, invalid known-field content, or invalid format syntax
- **THEN** existing checks still reject it regardless of field order
- **AND** a TOML assignment within a named table is not interpreted as a root key

#### Scenario: TOML table syntax governs placement

- **WHEN** canonical TOML contains root scalar metadata including compatibility and an object author
- **THEN** native root assignments precede table sections without changing decoded values
- **AND** output remains deterministic across equivalent input layouts

## ADDED Requirements

### Requirement: Early compatibility checks do not depend on full source interpretation

Shared operational loading MUST decode the selected document, validate its root
and compatibility through maintained definitions, and enforce the running-version
requirement before source-question compilation and other version-sensitive
interpretation. Remaining whole-document validation and metadata extraction MUST
still occur before exposing an operationally loaded layer. A content-only
validator MUST remain distinct and MUST NOT establish operational support.
Internal setup failures MUST remain distinguishable and fatal. Existing parsing,
duplicate discovery/warnings, symlink rules, and no-fallback policy MUST remain.

#### Scenario: Unsupported source would fail newer schema interpretation

- **WHEN** a decoded source excludes the running CLI and includes unfamiliar question behaviour
- **THEN** loading reports its compatibility requirement before compiling questions
- **AND** it does not fall back, rewrite the source, or claim whole-document validity

#### Scenario: Content validation is used by an authoring tool

- **WHEN** a caller validates a well-formed declaration for a different CLI version without processing the layer
- **THEN** content validity can be reported independently of matching
- **AND** operational loading or writing still requires the running-version guard
