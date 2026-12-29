## Decision

Completion identifies the declaration, not the argument used to select it.
For stored `../layer-a`, both selectors `layer-a` and `../layer-a` report:

```text
Removed ../layer-a (layer-a) from layer-b.
```

The first component is the exact stored string, never a canonical path or an
alternative spelling supplied by the caller. Published references keep their
version, for example `@team/rules@1.2.0`, without a parenthesised name.

## Optional presentation evidence

Keep optional display metadata separate from selection and ownership evidence.
Reuse a local name established during required identity lookup. Otherwise, after
successful selection and candidate preparation, attempt guarded name projection
only for selected schema-classified local references. Do not read unselected
sources for display, compile questions, traverse dependencies, contact a registry,
or guess from basenames or answer keys.

Use existing guarded observation, filename priority, decoding and name validation.
This reuses synchronous filesystem reads; it introduces no hard wall-clock or
new byte-limit guarantee.
Discard display-only discovery observations and failures: they cannot introduce
warnings, block removal, or affect cleanup, matching, preservation or write state.
Unusable sources fall back to the stored reference alone. Display names are
best-effort observations, not a promise of source validity or a fresh identity
check at replacement time.

## Superseded constraint

Earlier removal designs and tests required all-exact invocations to perform no
source access whatsoever. Exact selection and cleanup still need no source
identity, but completion may now inspect selected local sources for an optional
name. This is the user-approved exception, not a general tolerant-loading mode.

## Compatibility and scope

This deliberately changes success text, including batch rows and published
version display. Deduplication and first-request order are unchanged. Escape
each external leaf once before composition; parenthesised names retain existing
terminal controls. There is no new manifest field or persistence change.
