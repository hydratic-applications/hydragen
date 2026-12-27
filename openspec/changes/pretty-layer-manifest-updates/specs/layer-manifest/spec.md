## MODIFIED Requirements

### Requirement: Field order is a presentation convention rather than a validity rule

Hydragen MUST accept otherwise valid layer manifests regardless of root or nested
member order, without order-specific warnings or schema checks. Duplicate-key,
format and content rules MUST remain unchanged.

Tool-written destination output MUST follow canonical formatting, including
preferred logical root order `$schema`, `name`, `author`, `description`,
`dependencies`, `questions`, `answers`, then lexical extra keys, skipping absent
fields. Only the root author object receives name/email/url preferred ordering;
other object members use lexical order and arrays retain their exact order.
TOML native value/table syntax groups MUST govern physical placement at every
object/table level; preferred or lexical order MUST apply within each group.
Successful add MAY reorder authored root fields to achieve this output; loading
alone MUST remain read-only and preserve decoded values without normalization.

#### Scenario: Nonpreferred input order is valid

- **WHEN** fields arrive in a valid alternative order
- **THEN** loading accepts them without an ordering warning
- **AND** a successful destination write uses canonical output rather than preserving that physical order

#### Scenario: TOML table syntax governs placement

- **WHEN** canonical TOML contains scalar root fields and an object author
- **THEN** native root assignments precede table sections without changing any decoded value
- **AND** output remains deterministic across equivalent input layouts
