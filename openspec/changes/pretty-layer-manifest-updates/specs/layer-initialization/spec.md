## MODIFIED Requirements

### Requirement: Write a minimal readable layer manifest in the selected format

Init MUST use the same canonical whole-file encoder as add. It MUST emit only
name and supplied author/description fields, keeping optional omissions and
accepted strings unchanged. It MUST NOT invent `$schema`, dependencies, questions,
answers or extra metadata.

YAML/YML MUST use native readable block output, JSON/JSONC two-space pretty JSON,
and TOML the standard native document pretty serializer. TOML object author
MAY use an author table after root value assignments; description MUST remain a
root field. Known root/author ordering and native syntax-group exceptions MUST
follow the canonical output policy, independent of input flag order.

Output MUST use LF and a final newline, and roundtrip through the established
decoder with exactly the accepted values. Schema-invalid, lossy or unrepresentable
input MUST fail before exclusive target creation. Existing init occupied-path
checks, exact-target creation, duplicate warnings, cancellation, and truthful
created-file reporting remain unchanged.

#### Scenario: Native init output

- **WHEN** init completes with a name and supplied author/description
- **THEN** only those values are emitted in the selected format using canonical output
- **AND** each format decodes to exactly the supplied configuration

#### Scenario: TOML author does not capture description

- **WHEN** author is an object and description is supplied
- **THEN** native pretty serialization places description at the root and author contacts within author
- **AND** a repeat encoding of the decoded result produces identical bytes
