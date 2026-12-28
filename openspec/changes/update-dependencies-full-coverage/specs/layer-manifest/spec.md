## ADDED Requirements

### Requirement: YAML explicit type tags use standard resolved identities

YAML/YML loaders SHALL use the maintained parser's resolved tag identities to
interpret supported standard scalar types. Standard `!!str` and `!!int`, their
expanded `tag:yaml.org,2002:str` and `tag:yaml.org,2002:int` identities, and tag
handles explicitly mapped to those standard identities SHALL retain their
supported meanings. Existing integer bounds, duplicate checks, string-key rules,
schema validation and parser resource limits SHALL still apply.

Former local type aliases such as `!str`, `!int`, and `!binary`, and legacy
expanded identities such as `tag:yaml.org,2002:!str`, SHALL be rejected, not
reinterpreted as ordinary scalar values or silently converted to standard tags.
Known legacy aliases SHALL receive source-located guidance to the corresponding
supported standard spelling; binary aliases SHALL instead receive guidance to
ordinary strings or `!!str`, since standard binary data remains unsupported.
Other unsupported custom tags SHALL remain rejected.
Where a document redefines a conventional tag handle, correction SHALL use an
unambiguous standard expanded identity rather than recommend a spelling that the
same directive resolves to an unsupported identity.
Loading SHALL remain read-only and SHALL NOT edit legacy input automatically.

This SHALL be an explicit input-compatibility change: developer guidance SHALL
identify the migration from local/legacy aliases to standard tags. Quoted strings
containing tag-like text SHALL remain strings, not be inspected as tag syntax.

#### Scenario: Standard integer and string tags are supplied

- **WHEN** a YAML layer manifest uses `!!int "0x10"` or `!!str 123` in an otherwise valid data position
- **THEN** the decoder retains the supported numeric or string type respectively
- **AND** content validation still determines whether that type is allowed at that position

#### Scenario: An explicit handle names a standard identity

- **WHEN** a `%TAG` directive maps a handle to `tag:yaml.org,2002:` and its scalar uses that handle with `int` or `str`
- **THEN** the supported standard type semantics are accepted based on the resolved identity
- **AND** a handle mapped to a legacy or arbitrary custom URI is not mistaken for a standard type
- **AND** a locally styled spelling rebound to a standard identity is accepted, while a conventionally standard-looking handle rebound to a custom identity is rejected

#### Scenario: A formerly accepted local alias is supplied

- **WHEN** a YAML layer manifest uses `!int`, `!str`, or a legacy expanded type identity
- **THEN** loading rejects the unsupported tag with its source location and useful standard-tag correction
- **AND** no source is rewritten or scalar silently retyped

#### Scenario: Binary data is explicitly tagged

- **WHEN** a scalar or anchor is tagged with a standard or legacy binary identity
- **THEN** loading rejects it and recommends ordinary strings or `!!str` for text
- **AND** adopting the latest YAML crate does not enable binary-to-text coercion

#### Scenario: Tag-like text is ordinary string content

- **WHEN** a quoted or block string contains text such as `!int` or `!!str`
- **THEN** its exact content is retained without a tag migration or rejection

### Requirement: JSONC nesting counts actual containers

The JSONC decoder SHALL adopt the maintained parser's limit of 512 nested
array/object containers, including the root container. Object-property frames
SHALL NOT consume additional depth. This is the explicitly approved 2026-12-28
acceptance expansion relative to the former parser's property-range accounting,
not an unchanged depth policy.

Inputs exceeding this limit SHALL fail decoding with a source-located depth
error. Invalid non-object roots SHALL remain rejected, even where the upgraded
parser rejects excessive depth before schema validation. Existing strict token/
gap checks, decoded duplicate rejection, exact numeric handling, read-only loading
and schema/question validation limits SHALL remain.

#### Scenario: Deep objects fit the container limit

- **WHEN** an otherwise valid object-root JSONC layer manifest has at most 512 nested containers
- **THEN** object-property names do not independently exhaust the decoder's nesting counter
- **AND** its decoded values still undergo the established content validation

#### Scenario: One additional container exceeds the limit

- **WHEN** JSONC input opens a 513th nested array/object container
- **THEN** decoding fails at the excess container without changing a source file
- **AND** mixed containers and empty leaves use the same counting rule
