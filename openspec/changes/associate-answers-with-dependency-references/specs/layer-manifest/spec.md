## MODIFIED Requirements

### Requirement: Consumer answers preserve arbitrary supported JSON values

The maintained schema MUST define optional `answers` as an object whose keys
use a maintained answer-key definition referencing the existing `localReference`
or `layerName` definitions. Each group MUST be an object keyed by non-blank
question identifiers; each value MUST be any supported JSON value. Outer and group
objects MUST permit empty maps. Omission MUST remain valid; explicit root/group
nulls and wrong shapes MUST fail. A null answer value MUST be distinct from a
null group and from omission.

Standalone inline and file-supplied answer maps MUST use the same root definitions.
Structural checks MUST NOT require dependency context, guess questions, or assert
completeness. A separate shared document-local association check MUST require
saved groups to match declaration-derived keys and reject derived-key collisions,
without reading sources. Local keys MUST equal stored paths; published keys MUST
equal classified versionless names. Explicit requested-source value/presence
checks MUST use retained compiled question schemas and shared required-answer
policy. Extra saved question IDs MUST remain preservable; extra supplied keys
MUST fail requested-source checks.

All formats MUST preserve exact decoded values without coercion, stringification,
trimming, or annotation/default insertion. Unrepresentable values MUST cause a
specific refusal before staging rather than conversion. Content locations MUST
escape JSON Pointer components correctly. Answers MUST remain inputs for supported
variation, not contributions or proof of rendering.

#### Scenario: JSON values remain answers rather than metadata strings

- **WHEN** associated groups contain strings, empty strings, booleans, numbers, objects, arrays, or null in representable formats
- **THEN** shared structural validation preserves exact types and values
- **AND** source schemas and required-answer policy separately determine value acceptance when requested

#### Scenario: Group shape and value shape are distinct

- **WHEN** answers is non-object, a key matches neither allowed schema definition, a group is null/non-object, or a question key is blank
- **THEN** structural validation rejects that location without coercion
- **AND** null in a correctly shaped answer slot remains permitted content

#### Scenario: Paths and scoped names retain useful locations

- **WHEN** groups use `../ui` or `@team/buttons` and question IDs contain `/` or `~`
- **THEN** shared definitions validate key syntax without another grammar
- **AND** diagnostics correctly escape JSON Pointer components

#### Scenario: Stored groups cannot precede their declaration

- **WHEN** a structurally valid saved group has no declaration-derived match
- **THEN** complete-document association fails without source lookup or deletion
- **AND** structural validation alone does not claim the relationship is valid

#### Scenario: Extra saved question IDs do not become orphan groups

- **WHEN** a group is associated but contains question IDs no longer declared by its source
- **THEN** loading preserves those values without inferring or deleting answers

#### Scenario: Format limitations do not change accepted values

- **WHEN** a valid null answer would be inserted into TOML
- **THEN** persistence refuses before staging without stringifying, dropping it, or changing format
