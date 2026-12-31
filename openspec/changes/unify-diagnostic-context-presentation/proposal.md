## Why

CLI-owned diagnostic labels currently have inconsistent emphasis and spacing, so
useful context and correction are harder to scan than help. A narrow answer-group
fix exposed a shared presentation problem across errors and warnings; resolve it
once without changing which operations succeed or what files they change.

## What Changes

- Give every CLI-owned diagnostic field, recovery, choice and source-group label
  the same bold-cyan neutral style as help in eligible terminals. Keep escaped
  values and ordinary prose in the normal foreground.
- Compose context and recovery with explicit shared blocks and rows, including
  grouped failures and warnings. Preserve related-row grouping, context before
  recovery, usage/example adjacency and indentation on every continuation line.
- Retain semantic roles through actual error and warning delivery into final
  presentation, rather than flattening `.body()` first, including
  dynamic counts and source headings; never recover roles from English or ANSI.
- Apply the same neutral palette to compact result section headings such as
  Added, Already present, Removed and recorded-answer groups, preserving dim
  counts, item order, plain wording and single-result status emphasis.
- Remove the generic orphan answer-group migration tip, retaining the affected
  group, location and available keys. Keep other cause-specific useful tips.
- Carry the accepted production audit into explicit migration, already-consistent,
  native-layout or opaque-fallback dispositions and verification closure;
  maintain a regression guard and diagnostic-family verification matrix.
- Preserve native help, prompt/control, provenance and result/status layouts,
  escaping, colour gates, streams, exit statuses, opening separation and truthful
  write-state reporting.

## Capabilities

### New Capabilities

None. This extends shared diagnostic presentation rather than adding a command
or parallel presentation capability.

### Modified Capabilities

- `cli-interaction`: Refine shared diagnostic/result heading composition and future-error
  coverage; specify neutral labels, explicit blocks/rows, structured warning
  delivery, display-data construction and durable audit/guard coverage. The
  delta bounds older normal-supporting-text wording to prose and data, allowing
  neutral authored labels without changing severity or native layouts.

## Impact

Implementation will touch the shared diagnostic adapters/composer, help palette
integration and warning delivery, then applicable callers identified by the
accepted production audit. An isolated answer-group fix is insufficient: the
shared composition and actual delivery boundaries must change together.

Implementation also requires captured and bounded actual-terminal regression
coverage and updates to the diagnostic reference/contributor checklist. No new
dependency is planned. The implementation does not change other features'
runtime behavior or rewrite historical verification evidence.

This is presentation-only: no schema/validation-policy change, answer migration,
guided removal, command grammar change, source access, filesystem lifecycle
change or new checking command. Existing operational guarantees remain in force.
