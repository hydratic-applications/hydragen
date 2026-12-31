## MODIFIED Requirements

### Requirement: Compatible operational interpretation

Removal MUST establish current-layer `hydragen` eligibility immediately after
guarded decoding and before dependency interpretation, name projection, answer
association or writes. Required local name lookup MUST establish source
eligibility before projecting identity. Raw observation alone MUST NOT certify
operational eligibility.

#### Scenario: Ineligible current layer
- **WHEN** exact removal is requested from a layer with missing, invalid or unmet support
- **THEN** removal fails without formatting, staging or declaration repair
- **AND** unrelated content is not interpreted to continue the operation

#### Scenario: Ineligible source identity
- **WHEN** a nonexact request requires a local source's identity but that source is ineligible
- **THEN** name lookup fails with attributed source recovery
- **AND** an exact-reference request can still remove that declaration without relying on source identity

#### Scenario: Optional display name unavailable
- **WHEN** an exact-selected source cannot provide eligible display evidence
- **THEN** completion falls back silently to its unchanged stored reference

### Requirement: Compatibility and preservation proofs

Original and candidate eligibility MUST accompany removal's established
operation-specific prerequisites and exact decoded equality proof. A compatible
declaration MUST remain unchanged. Eligibility MUST NOT impose whole-document
validity on unrelated metadata or answer data.

#### Scenario: Compatible targeted repair
- **WHEN** a compatible layer has unrelated invalid metadata and a safe removal plan
- **THEN** removal preserves that metadata and the exact compatibility declaration
- **AND** only the frozen declaration/answer cleanup changes are written
