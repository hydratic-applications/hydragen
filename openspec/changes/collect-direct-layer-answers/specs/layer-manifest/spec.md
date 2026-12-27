## ADDED Requirements

### Requirement: Layer manifests define standard per-answer question schemas

The maintained schema MUST define optional `questions` as an object with
non-blank string identifiers and object or boolean schema values. Omission or an
empty object MUST define no questions. The maintained shared validation path
MUST normalize only `prompt`→`title` and `choices`→`enum` at actual schema
positions, meta-validate and compile each question as Draft 2020-12 through the
existing library, and reject malformed definitions without external retrieval.
This MUST apply consistently to reusable library validation, every supported
format loader, field structures, and complete candidates, not only CLI prompting.

For each object question, the maintained schema MUST define a root `optional`
property accepting only booleans. Omission or false MUST mean required; true
MUST permit omission of that question's answer. Boolean question schemas MUST
remain required by default. This is Hydragen presence metadata, not a third
alias, a question-wrapper format, or JSON Schema's object-property `required`
keyword. Nested schemas and literal values named `optional` MUST NOT acquire
presence semantics or be rewritten.

Question identifiers MUST use the maintained non-blank definition without
trimming or rewriting. Standard schema keyword constraints MUST come from the
standard meta-validator and compiler, not a custom choice schema. Title and type
MUST NOT be required merely to support prompts. Boolean schemas, non-string
enums, object constraints, composition, and local references within a question
MUST remain valid standard forms. Prompt specialization MUST NOT determine
schema validity. Duplicate decoded keys MUST remain decoder failures.

Normalization MUST preserve original source and decoded authored schemas,
property dictionary names, and instance/annotation payloads. Equal alias and
canonical values MUST be accepted and conflicting values MUST fail with useful
authored locations. All accepted source strings and data MUST be retained
without normalization during loading or editing.

#### Scenario: Minimal and plain standard definitions load in every format

- **WHEN** supported layer manifests express a minimal `choices` enum, a canonical `title`/`enum` definition, or another object/boolean answer schema
- **THEN** shared loading validates definitions through the same standard compiler in YAML, YML, TOML, JSON, and JSONC where representable
- **AND** loading does not prompt, rewrite aliases, or apply content

#### Scenario: Questions remain optional without generating placeholders

- **WHEN** a layer manifest omits questions or supplies an empty object
- **THEN** it defines no questions and remains valid
- **AND** init does not generate questions or answers placeholders

#### Scenario: Required by default with explicit root optional metadata

- **WHEN** question entries omit `optional`, use root `optional: false`, use root `optional: true`, or are boolean schemas
- **THEN** only the object entry with root true permits an absent answer
- **AND** all other entries retain required presence without generating stored defaults

#### Scenario: Optional marker has one maintained boolean shape

- **WHEN** an object question supplies root `optional` as a string, number, null, array, or object
- **THEN** maintained schema validation rejects that authored location in every supported format
- **AND** bundled-validator setup errors remain distinct from this content failure

#### Scenario: Nested optional data has no presence meaning

- **WHEN** a question defines an object property named `optional`, includes `optional` in a nested schema, or contains it inside enum/const/default/example/extension data
- **THEN** none makes the containing question optional or changes the payload
- **AND** existing alias normalization and source-preserving edits retain that data unchanged

#### Scenario: Invalid known shapes or schema definitions fail

- **WHEN** questions is non-object, an ID is blank, an entry is neither object nor boolean, a standard keyword has invalid shape, or alias/canonical values conflict
- **THEN** shared validation rejects the relevant authored path rather than treating it as arbitrary unknown data

#### Scenario: Normalization cannot rewrite instance data or property names

- **WHEN** a schema defines properties named `prompt` and `choices`, and enum/default/examples/const data contains those keys
- **THEN** dictionary keys and data remain literal while actual subschemas receive alias normalization
- **AND** read-only loading and later add retain the original authored source

#### Scenario: Duplicate nested schema keys fail decoding

- **WHEN** any supported layer manifest repeats a decoded question key or nested schema key
- **THEN** decoding fails before map construction discards either definition

### Requirement: Consumer answers preserve arbitrary supported JSON values

The maintained schema MUST define optional `answers` as an object keyed by valid
layer names through the shared layer-name definition. Each group MUST be an
object keyed by non-blank question identifiers; each value MUST be any supported
JSON value. Outer and group objects MUST permit empty maps. Omission MUST remain
valid; explicit root/group nulls and wrong shapes MUST fail. A null answer value
MUST be distinct from a null group and from omission.

The standalone answer map, whether inline or file-supplied, MUST use the same root definitions. These content
checks MUST NOT require an answer group to match a declared dependency, validate
answer values against guessed questions, or establish completeness. Explicit
requested-source relationship checks MUST use the retained compiled question
schemas and shared required-answer policy below. Extra schema-valid saved keys
MUST remain preservable; extra supplied keys MUST still fail relationship checks.

All formats MUST preserve exact decoded values without coercion, stringification,
trimming, or annotation/default insertion. Values unrepresentable in a selected
output format MUST cause a specific refusal before staging rather than a silent
conversion. Useful content paths MUST correctly escape JSON Pointer components.
Answers MUST remain inputs for supported variation, not contributions or proof
that content was rendered.

#### Scenario: JSON value types are answers rather than metadata strings

- **WHEN** answers include strings, empty strings, booleans, numbers, objects, arrays, or null in formats that can represent them
- **THEN** shared map validation preserves their exact types and decoded values
- **AND** source question schemas and required-answer policy separately determine acceptance when requested

#### Scenario: Group shape and value shape remain distinct

- **WHEN** answers is non-object, a layer key is invalid, a group is null/non-object, or a question key is blank
- **THEN** validation rejects that location without coercion
- **AND** null inside a correctly shaped group's answer slot remains permitted content

#### Scenario: Scoped names and punctuation retain useful locations

- **WHEN** answers use layer name `@team/buttons` and a question ID containing `/` or `~`
- **THEN** shared definitions validate keys without an alternate naming grammar
- **AND** diagnostics encode JSON Pointer components without confusing key characters with path structure

#### Scenario: Stored groups can precede relationships

- **WHEN** a schema-valid saved group does not yet match a declared dependency or has extra question IDs
- **THEN** content validation retains it without asserting relationship validity or deleting data
- **AND** add can reuse valid values when that source is requested later

#### Scenario: Format limitations do not change accepted values

- **WHEN** a valid answer containing null would be inserted into TOML
- **THEN** persistence refuses specifically before staging without turning it into a string, dropping it, or converting the layer manifest format

### Requirement: Maintain required-answer empty-string policy separately from source schemas

The maintained layer manifest schema MUST own a standard schema definition for
rejecting the empty string as a required answer. The shared standard-validator
API MUST enforce this policy alongside the independently compiled source schema
for saved, file, inline, prompted, enum-candidate, and final-plan values. It MUST
NOT duplicate acceptance in an ad hoc Rust predicate or wrap/rebase a source
schema in a way that changes local fragment or anchor resolution. Exact API and
definition names are implementation choices, not a new validation language.

The rule MUST reject only a required answer that is itself `""`; it MUST NOT
trim or normalise strings, forbid nested empty strings, or treat false, zero,
null, or empty containers as omission. Those values MUST remain subject to their
source schema and existing representability/resource limits. Optional provided
empty strings MUST remain eligible for source validation, not be coerced to
absence. Map-shape validation without a known source MUST NOT guess requiredness.
Missing/invalid bundled policy definitions or validator setup MUST remain fatal
typed setup errors, distinct from editable required-answer rejection.

#### Scenario: Required empty strings fail through shared validation

- **WHEN** a required question's source schema accepts an empty string and saved, file, inline, prompted, or final-plan input supplies `""`
- **THEN** the maintained required-answer rule rejects the answer consistently
- **AND** a prompt can request correction but explicit input fails without fallback or writes

#### Scenario: Other values and nested empty strings are not presence sentinels

- **WHEN** provided values are whitespace-only strings, false, zero, null, empty containers, or objects/arrays containing empty strings
- **THEN** source validation decides their acceptance without trimming, coercion, or extra presence exclusions

#### Scenario: Source reference meaning survives presence validation

- **WHEN** a required or optional question uses a supported root identity, local fragment, or anchor
- **THEN** presence validation does not change where the source schema's references resolve
- **AND** malformed source definitions and internal policy setup failures retain their distinct typed attribution

## MODIFIED Requirements

### Requirement: A schema describes metadata requirements

The layer manifest format MUST have a maintained JSON Schema at
`schemas/layer-manifest.schema.json`, using JSON Schema Draft 2020-12. The schema
MUST require an object with a valid layer name, permit optional author in its
string/object forms and optional description with its non-blank string rule,
and define the optional ordered dependency array and source-reference syntax.
It MUST also define optional question/answer map shapes through shared root
definitions. The shared validation path MUST separately meta-validate and compile
per-answer schemas as specified for question collection. Optional metadata MUST
be independently omittable, not represented by blank strings or `null`.

Shared definitions in that schema MUST determine name, author, nested author
fields, question/answer map shapes, and reference content validity, including
exact published versions. Field checks, parsed-content checks, every format
loader, init input/defaults, standalone answer-file map checks, and complete
candidates before writing MUST use those definitions rather than duplicate
constraints in independent predicates or separate schemas.

The same content rules MUST apply after parsing every supported format. The CLI
MUST NOT require an external runtime validator or add a schema property to
generated layer manifests. The schema MUST permit an optional `$schema` property
containing a non-blank string and MUST permit unknown properties without
interpreting them. A supplied layer manifest `$schema` MUST NOT select another
validator or cause retrieval. Unknown-field acceptance MUST NOT make an invalid
known `dependencies`, author, `questions`, or `answers` field acceptable.

Schema validation MUST NOT perform filesystem or network access, establish
cross-layer name uniqueness or answer completeness, choose registry versions,
define how layers combine, or replace filename, repository-location, or
safe-write checks.

#### Scenario: Missing name

- **WHEN** a layer manifest omits name
- **THEN** it fails validation against the schema in every supported format

#### Scenario: Optional metadata is omitted

- **WHEN** a layer manifest contains a valid name and omits author and description
- **THEN** it passes content validation in every supported format when its other known fields are valid

#### Scenario: Optional metadata is supplied independently

- **WHEN** a layer manifest contains a valid name and supplies a valid string/object author, a non-blank description, or both
- **THEN** those metadata values pass validation in every supported format
- **AND** their accepted content and author representation are retained unchanged

#### Scenario: Supplied metadata is invalid

- **WHEN** name or a supplied description is blank, whitespace-only, or not a string, including `null`, or author violates its string/object definition
- **THEN** it fails validation against the schema in every format that can represent the supplied value
- **AND** the loader does not coerce invalid data or treat explicit null as omission

#### Scenario: Name violates the new naming policy

- **WHEN** a layer manifest uses an uppercase, overlength, or otherwise invalid layer name
- **THEN** field and complete-content validation reject it through the maintained schema
- **AND** no path silently normalises it into a valid name

#### Scenario: Content is not an object

- **WHEN** layer manifest content is a JSON string, number, boolean, array, or `null`
- **THEN** it fails validation against the schema

#### Scenario: Editor schema reference is supplied

- **WHEN** otherwise valid content includes a `$schema` property
- **THEN** content validation accepts a non-blank string value for that property
- **AND** rejects blank, whitespace-only, or non-string values
- **AND** validation does not retrieve the referenced address or path or use it to replace the bundled schema

#### Scenario: Content includes an additional property

- **WHEN** otherwise valid content includes a property outside the schema's defined properties
- **THEN** content validation accepts it without interpreting that property's value
- **AND** this result does not establish that the unknown property's behaviour is supported

#### Scenario: Schema document is checked

- **WHEN** the maintained schema is validated against the Draft 2020-12 meta-schema
- **THEN** it is a valid JSON Schema document for that draft

#### Scenario: Question and answer fields become known content

- **WHEN** a layer manifest supplies questions or answers in invalid map shapes or malformed question schemas
- **THEN** shared validation rejects them consistently in every supported format
- **AND** previous arbitrary additional-property acceptance does not excuse those known fields

### Requirement: Schema-backed validation preserves useful feedback and metadata semantics

Schema-backed validation MUST enforce the shared name policy and preserve the
non-blank semantics for author strings, author-object names, and description,
including rejection of ASCII- and Unicode-whitespace-only strings. Author-object
contacts MUST use their maintained non-blank and format definitions. Accepted
values MUST remain unchanged. Field-specific errors and guided retries MUST derive
from structured schema failures, not duplicated predicates or matching
human-readable validator text. Non-blank, name, contact-format, reference,
question-definition, and answer failures MUST receive accurate field/content-path
and correction information rather than all being described as blank metadata.
Author union validation MUST retain the useful nested failure rather than only
an opaque union error.

An invalid bundled schema or validator configuration MUST be distinguishable from
invalid user input, including source question schemas. Such internal failures
MUST cause a nonzero exit before prompts or writes, without panic, retry prompts,
success output, or misleading guidance to change valid metadata. Existing
interaction selection, output-stream separation, cancellation, and file-safety
requirements MUST remain unchanged except for the explicitly specified
direct-question add flow. Validation alone MUST NOT enable prompts or introduce
answer-file fallback to guided input.

#### Scenario: Whitespace-only metadata includes Unicode characters

- **WHEN** a supplied metadata string consists only of whitespace, including ASCII whitespace, NBSP, EM SPACE, or U+0085
- **THEN** schema-backed validation rejects it consistently across fields and complete-content checks
- **AND** a non-blank author name or description remains accepted and preserved unchanged, including surrounding whitespace
- **AND** layer names and author contacts additionally satisfy their own schema rules

#### Scenario: A known non-blank constraint fails

- **WHEN** the schema reports that a supplied metadata string violates its non-blank constraint
- **THEN** CLI feedback identifies the field and explains the need for a non-whitespace character
- **AND** guided init allows correction while supplied-input routes fail without a replacement question

#### Scenario: A different schema constraint fails

- **WHEN** a name, dependency reference, author contact, question, answer, or other property violates a schema constraint other than the known non-blank constraint
- **THEN** the diagnostic reflects the failed rule and affected field or content path
- **AND** it does not incorrectly describe every failure as blank metadata

#### Scenario: Bundled schema cannot be prepared

- **WHEN** the bundled schema is invalid or validator configuration fails
- **THEN** init or add reports an internal validation setup failure and exits nonzero before prompts or writes
- **AND** it does not panic, report an unusable directory-name default, or ask the user to retry metadata

### Requirement: Author supports familiar string and object representations

The maintained schema MUST accept author as an existing non-blank string or an
object requiring a non-blank `name`. `email` and `url` MUST be independently
optional non-blank strings. Email MUST satisfy JSON Schema `email` format; URL
MUST satisfy `uri` format as an absolute URI. The runtime validator MUST enable
format assertions offline without checking reachability or ownership. Objects
without a name, explicit nulls, wrong known-field types, blank known fields, and
invalid contact formats MUST fail validation. Unknown author-object properties
MUST be accepted and retained without interpretation, not excuse invalid known
fields. Duplicate keys at any depth MUST remain decoder errors.

String authors MUST retain their existing non-blank validity and exact decoded
content, including name-only values and npm shorthand with optional `<email>`
and `(URL)` parts. Loading MUST NOT tighten their grammar, extract contacts,
rewrite their representation, or require migration. A string not interpreted as
shorthand MUST remain a literal author name. Author metadata MUST NOT imply a
verified identity or restrict authors to individuals rather than organisations.

Shared field validation MUST expose author as a whole and each nested known
field through definitions in `schemas/layer-manifest.schema.json`. Nested
validation MUST NOT require fabricating unrelated values. Unknown selectors,
missing definitions, or invalid schema configuration MUST fail explicitly before
guided interaction. All formats, input routes, discovered fields, library callers,
and complete write candidates MUST use these same definitions.

#### Scenario: Supported npm-style representations

- **WHEN** otherwise valid content supplies `Alex`, `Alex <alex@example.com> (https://alex.example)`, or an author object with name and either or both contacts
- **THEN** the schema accepts the supported representation in all five formats
- **AND** loading preserves that representation and its decoded content without rewriting source

#### Scenario: Name is required on an author object

- **WHEN** author is `{}`, an email-only object, a URL-only object, or an object with a blank/non-string name
- **THEN** validation fails with a useful author/name path and required, type, or non-blank cause
- **AND** the same rule applies to direct library validation and complete init candidates

#### Scenario: Optional contacts are absent or invalid

- **WHEN** an author object has a valid name and omits either contact
- **THEN** omission is valid without creating an empty or null property
- **AND** supplying a blank, null, non-string, malformed email, or relative URL fails its corresponding definition

#### Scenario: Nested validation uses the maintained schema

- **WHEN** a caller validates an author name, email, or URL independently
- **THEN** validation uses its maintained nested definition with an accurate `/author/name`, `/author/email`, or `/author/url` instance path
- **AND** content-policy changes in that schema affect nested and complete validation together

#### Scenario: Add preserves an existing author representation

- **WHEN** add appends dependencies and/or inserts missing answers into a layer manifest with a string or object author, including comments and extra nested author data
- **THEN** the insertions leave author source bytes, representation, decoded values, and associated comments unchanged
- **AND** candidate verification proves only intended dependency appends and missing-answer insertions changed decoded data

#### Scenario: Contact format assertions are effective but offline

- **WHEN** object author email is `not-an-email` or URL is `relative/path`
- **THEN** both field and complete validation reject the corresponding value without network access
- **AND** valid syntactic contacts are not rejected merely because a mailbox or website is unreachable
