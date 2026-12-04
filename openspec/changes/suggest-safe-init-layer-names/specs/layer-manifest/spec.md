## MODIFIED Requirements

### Requirement: Init content validation uses the maintained schema

The CLI and initialisation library MUST use the maintained schema to determine
metadata-content validity rather than independently reproduce its constraints in
Rust. This MUST apply to supplied flags, resolved guided answers, completed
directory-derived suggestions, and the complete candidate layer manifest before
file creation.

Individual field validation MUST use the corresponding definitions from the same
maintained schema. Validating a field MUST NOT require fabricating valid values
for unrelated fields. An unknown field selector or missing schema definition
MUST produce an explicit failure rather than unconstrained acceptance.

Initialisation MUST validate the complete candidate content before filesystem
access in the library creation operation, including for direct library callers.
The content encoded in the selected format MUST be the content that passed
complete validation. Input interpretation and filesystem checks MUST remain
separate: empty optional prompt answers mean omission, directory-name suggestion
derivation supplies a possible default under the layer-initialization specification,
and exclusive creation protects the output path independently of content validity.
Suggestion usefulness checks MUST NOT become another content-validity grammar or
change acceptance of explicit names.

#### Scenario: Metadata is supplied through flags

- **WHEN** flag-only init receives metadata values and resolves any omitted name from the directory
- **THEN** it validates the resulting content using the maintained schema without opening prompts
- **AND** schema-invalid content produces a nonzero exit and no created files

#### Scenario: A guided answer is checked before completion

- **WHEN** a guided metadata prompt receives a candidate value
- **THEN** it applies the corresponding maintained schema definition to the resolved supplied value
- **AND** schema-invalid user input receives inline feedback and another opportunity to answer
- **AND** no layer manifest is created while guided input is invalid or incomplete

#### Scenario: Optional input is omitted or explicitly supplied empty

- **WHEN** an optional guided answer is empty
- **THEN** the field is omitted from the candidate layer manifest
- **AND** an explicitly empty metadata flag is instead treated as a supplied value and rejected by the schema
- **AND** a non-empty whitespace-only optional answer is rejected rather than omitted

#### Scenario: Name comes from the directory default

- **WHEN** init derives a directory-name suggestion, such as `ht001` from `HT001`, under the conservative suggestion policy
- **THEN** it validates the completed candidate using the maintained name definition
- **AND** unavailable or schema-invalid suggestions leave eligible guided Name required without a default, while flag-only init fails with specific `--name` recovery before writes
- **AND** an explicit name bypasses suggestion derivation and is validated unchanged
- **AND** internal schema setup failures remain fatal before prompts or discovery rather than being treated as unavailable suggestions

#### Scenario: Direct library creation receives invalid metadata

- **WHEN** a caller invokes the library initialisation operation with schema-invalid metadata
- **THEN** it returns the content validation failure before inspecting or creating filesystem entries
- **AND** no file is created

#### Scenario: Complete candidate needs validation beyond field feedback

- **WHEN** initialisation has collected its metadata and is ready to create the layer manifest
- **THEN** it validates the complete candidate against the maintained schema, even if individual fields were already validated
- **AND** it writes only after complete validation succeeds, preserving accepted strings, optional-field omission, the selected format's established output style, and a trailing newline
- **AND** existing target, repository-location, and exclusive-creation checks still apply

#### Scenario: A metadata constraint changes in the maintained schema

- **WHEN** a constraint on an existing metadata property changes in the maintained schema and the application is rebuilt
- **THEN** field checks and complete-content checks enforce that constraint from the updated schema
- **AND** no independently maintained Rust predicate is needed to enforce the same content rule

#### Scenario: Field validation target is unavailable

- **WHEN** field validation is requested for an unknown field or a required property definition cannot be resolved
- **THEN** it fails explicitly instead of treating the value as valid
