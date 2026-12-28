## ADDED Requirements

### Requirement: Directory work waits for a final release

Maintainers SHALL defer submission to TrustOpenSourceAlternative and any
associated README seal until Hydragen has a publicly released final v1.0.0 or
later. They SHALL record the qualifying version and release URL before proceeding.
This gate SHALL NOT introduce automatic submission or a release blocker.

#### Scenario: Only a development or prerelease version exists

- **WHEN** no qualifying public final release exists, including when v1.0.0 is
  only planned, declared in source, or available as a prerelease
- **THEN** submission and seal work remain deferred with their tasks unchecked
- **AND** no directory approval is required to release Hydragen

#### Scenario: A qualifying release has been published

- **WHEN** a maintainer records a public final v1.0.0 or later release and its URL
- **THEN** the maintainer can begin the suitability review
- **AND** submission is not performed automatically

### Requirement: Submission describes released capabilities

Before submitting, maintainers SHALL recheck the directory's current terms,
assessment criteria, and suitability, confirm public repository access, and
record their decision. A submission SHALL describe released capabilities,
limitations, licensing, and installation accurately. It SHALL NOT invent a paid
replacement, require a perfect rubric score, or change repository visibility.

#### Scenario: Directory remains suitable

- **WHEN** the release gate is satisfied and the current directory review supports
  submission of the publicly accessible repository
- **THEN** a maintainer submits it with evidence-backed released-product details
- **AND** records the submission date and available reference

#### Scenario: Terms or public access are unsuitable

- **WHEN** current terms, editorial fit, or public repository access prevent a
  suitable submission
- **THEN** the maintainer records a dated reason for deferral
- **AND** does not change visibility or submit misleading information to proceed

### Requirement: An approved listing precedes any optional seal

Maintainers SHALL consider a README seal only after reviewing an approved,
published listing for the correct repository and accurate claims. A selected
seal SHALL use verified public HTTPS image and listing URLs, descriptive
alternative text, and readable wrapping. It SHALL NOT imply security
certification, correctness, comprehensive testing, or production readiness.
The README badge specification and relevant local checks SHALL be reconciled in
a reviewed follow-up before embedding the seal. Badge access SHALL NOT become a
requirement for ordinary builds, tests, or CLI use.

#### Scenario: Submission is pending or listing is inaccurate

- **WHEN** approval is pending or the published listing contains inaccurate claims
- **THEN** no seal is added
- **AND** inaccuracies are raised for correction before reconsidering it

#### Scenario: An accurate listing is published

- **WHEN** an accurate approved listing is available
- **THEN** the maintainer records whether the seal adds enough reader value
- **AND** either records a reason to omit it or prepares the reviewed README,
  specification, and check updates using verified URLs and bounded claims
