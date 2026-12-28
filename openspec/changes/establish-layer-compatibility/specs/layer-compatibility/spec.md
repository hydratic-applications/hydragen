## ADDED Requirements

### Requirement: Every layer explicitly declares supported Hydragen versions

Every root and dependent layer MUST declare a root `hydragen` string in its
layer manifest. The declaration MUST identify supported Hydragen versions, not
the layer's release version, editor schema, generated project's toolchain, or
compatibility with another layer. Missing, null, non-string, malformed, or
semantically empty requirements MUST fail without an inferred default or repair.
The rule MUST apply consistently to all five formats and shared library paths.

#### Scenario: Required declaration is absent

- **WHEN** an otherwise valid existing layer manifest omits `hydragen`
- **THEN** operational loading fails with the selected file and missing field identified
- **AND** no declaration is inserted, no questions open, and no files change

#### Scenario: Former key is not an alias

- **WHEN** a layer manifest supplies `compatibility` but omits `hydragen`
- **THEN** it fails for missing `hydragen` before questions or writes, without migration
- **AND** a valid former-key value does not make an invalid `hydragen` acceptable

#### Scenario: Former key remains an uninterpreted extra

- **WHEN** a valid layer manifest includes both `hydragen` and an additional `compatibility` property
- **THEN** only `hydragen` determines supported CLI versions
- **AND** successful updates preserve the extra property's value and all nested literal keys unchanged, using the existing canonical extra-field ordering

#### Scenario: All layer roles and formats

- **WHEN** project or reusable root/dependent layers are loaded as YAML, YML, TOML, JSON, or JSONC
- **THEN** each requires its own valid compatibility declaration
- **AND** no role or format receives a legacy omission default

### Requirement: Compatibility uses explicit exact or bounded comparisons

The initial requirement language MUST accept only `=VERSION` or
`>=LOWER <UPPER`, with one or more ASCII spaces between the two range clauses.
Versions MUST be complete strict SemVer 2.0.0. Exact requirements MUST allow
prerelease/build identifiers. Range endpoints MUST have neither, and lower MUST
precede upper. Surrounding whitespace, line breaks, bare/partial versions,
`v` prefixes, implicit equality, wildcards, tags, caret/tilde shorthand, commas,
unions, and other operators MUST be rejected without normalization.

The maintained layer manifest schema MUST own shape and lexical acceptance using
shared exact-version definitions. A shared interpreter MUST evaluate ordered
bounds and version matching without a second acceptance grammar. Requirement
strings MUST retain their accepted decoded spelling on load and update.

#### Scenario: Exact development and prerelease requirements

- **WHEN** declarations are `=0.4.2` or `=1.0.0-rc.1+build.7`
- **THEN** syntax validation accepts them through the maintained schema
- **AND** evaluation uses exact SemVer precedence

#### Scenario: A bounded range

- **WHEN** the declaration is `>=1.4.2 <2.0.0`
- **THEN** it includes release 1.4.2 and later releases below 2.0.0
- **AND** it excludes 1.4.1 and 2.0.0

#### Scenario: Bounds are ordered

- **WHEN** a requirement has equal or reversed bounds such as `>=2.0.0 <1.0.0`
- **THEN** semantic validation rejects the empty interval rather than treating every CLI as merely unsupported

#### Scenario: Familiar shorthand is not silently reinterpreted

- **WHEN** a declaration is `0.4.2`, `^1.4.2`, `>=1.4`, `*`, `latest`, or includes surrounding whitespace
- **THEN** validation rejects it with useful syntax guidance
- **AND** it does not inherit Cargo or npm's interpretation

### Requirement: Prerelease and build matching have explicit meanings

Bounded ranges MUST exclude prerelease CLI versions. An exact declaration MUST
match only equal SemVer precedence, including the same prerelease identifiers.
Build metadata MUST be ignored for precedence and MUST NOT act as a binary
fingerprint. Numeric components and prerelease identifiers MUST follow SemVer
comparison rather than lexical whole-string comparison.

#### Scenario: A prerelease lies numerically inside a range

- **WHEN** Hydragen 1.5.0-beta.1 processes a layer declaring `>=1.4.2 <2.0.0`
- **THEN** matching fails because the range does not declare prerelease support
- **AND** there is no warning-and-continue route

#### Scenario: Exact prerelease support

- **WHEN** a layer declares `=1.0.0-rc.1`
- **THEN** 1.0.0-rc.1 matches, while 1.0.0-rc.2 and final 1.0.0 do not

#### Scenario: Build metadata is not identity

- **WHEN** a layer declares `=0.4.2+build.7` and the CLI is 0.4.2+build.8
- **THEN** the requirement matches their equal precedence
- **AND** documentation explains that incompatible distributed builds need distinct precedence versions

### Requirement: Init generates a conservative declaration without asking

Init MUST derive compatibility from the executable's build-supplied version on
guided, flag-only, and library routes. Major-zero or prerelease builds MUST emit
an exact `=VERSION`. Final releases with major at least one MUST emit
`>=MAJOR.MINOR.PATCH <NEXT_MAJOR.0.0`, with one space and no endpoint build data.
The generator MUST use checked component handling and validate its complete
candidate. An invalid internal version MUST cause a setup error before prompts
or writes, not ask the developer to supply a requirement.

Init MUST NOT add a compatibility prompt, input flag, lookup, or extra routine
status message. This generated value MUST be documented as a conservative
support baseline, not a discovered oldest compatible version.

#### Scenario: Development initialisation

- **WHEN** init runs on 0.4.2 or 1.0.0-rc.1
- **THEN** it writes `=0.4.2` or `=1.0.0-rc.1` respectively
- **AND** it asks no additional question in any format or input route

#### Scenario: Stable initialisation

- **WHEN** init runs on 1.4.2 or 2.1.0
- **THEN** it writes `>=1.4.2 <2.0.0` or `>=2.1.0 <3.0.0` respectively
- **AND** it does not automatically claim support for earlier releases

#### Scenario: Package version contains build metadata

- **WHEN** init runs on final 1.4.2+build.7
- **THEN** it writes `>=1.4.2 <2.0.0`
- **AND** an exact declaration generated for a development/prerelease build retains its complete version text

### Requirement: Unsupported processing is refused before interpretation or mutation

Operational loading MUST schema-check the root container and compatibility field,
interpret valid bounds, and match the running executable before complete
version-sensitive interpretation, source-question compilation, answer collection,
or mutation. Internal bundled-validator setup failures MUST remain fatal.
Content-only validation MAY report well-formed declarations independently of the
running version, but MUST NOT be used to bypass operational enforcement.

There MUST be no force flag, ignore environment/configuration setting, automatic
requirement widening, or confirmation override. Matching MUST be offline and
read-only, with no tool download or version switching. Help/version/usage failures
MUST precede discovery and matching. A selected-file failure MUST NOT cause
lower-priority or ancestor fallback.

#### Scenario: A newer layer has unfamiliar questions

- **WHEN** its declaration excludes the running CLI and its questions use newer behaviour
- **THEN** the CLI reports the unmet requirement before compiling those questions
- **AND** opens no prompts and creates no staging or destination files

#### Scenario: Attempted bypass

- **WHEN** an unsupported layer is processed in a terminal, CI, or non-interactive execution
- **THEN** the operation fails with the same support boundary
- **AND** no option, environment setting, or follow-up confirmation permits it to continue

#### Scenario: Unrelated early exit

- **WHEN** help, version, or argument-usage handling runs beside an unsupported or missing-declaration layer
- **THEN** the result retains its normal exit status and streams without layer discovery or compatibility checks

### Requirement: Compatibility failures use truthful shared diagnostics

The CLI MUST distinguish missing declarations, malformed or empty requirements,
unmet valid requirements, and internal setup failures. It MUST identify the
selected file, relevant field, and independently valid layer name when available.
A mismatch MUST retain the declared requirement and running version, describe
missing declared support rather than proven breakage, and suggest using a supported
release or reviewing the layer before editing its declaration.

Diagnostics MUST use existing typed composition, escaping, stderr/nonzero status,
terminal/plain styling, ordered batch grouping, duplicate-warning policy, and
accurate no-change state. They MUST NOT suggest blind widening, overwriting with
init, an unimplemented installer, or a bypass. Required failures MUST NOT be
downgraded to warnings; a matching layer MUST NOT produce routine warning noise.

#### Scenario: One mismatching layer

- **WHEN** one selected layer excludes the running version
- **THEN** one direct diagnostic gives the file, declaration, current version, useful recovery, and known no-write result
- **AND** it does not claim that a matching declaration guarantees successful composition

#### Scenario: Malformed requirement is not a mismatch

- **WHEN** `hydragen` is a number or an unsupported expression
- **THEN** the error explains the actual type or syntax problem
- **AND** it does not fabricate a supported range

### Requirement: Ordinary compatible use does not revise support commitments

Loading or successfully adding dependencies MUST preserve accepted compatibility
values. Formatting MUST NOT become requirement normalization. Documentation MUST
explain that compatible CLI updates need no declaration edit, newer used
capabilities can require a raised minimum, and broader support requires deliberate
review/testing. It MUST distinguish declaration, test evidence, and Hydragen's
stable policy, and disclose that older binaries cannot retroactively enforce it.

#### Scenario: Add with a later compatible CLI

- **WHEN** 1.7.0 updates a layer declaring `>=1.4.2 <2.0.0`
- **THEN** that exact declaration remains unchanged, including a formatting-only update
- **AND** use of the newer CLI alone is not treated as a new minimum
