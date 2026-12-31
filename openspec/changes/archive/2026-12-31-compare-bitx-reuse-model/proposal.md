## Why

Hydragen's existing comparisons omit bitx, which addresses overlapping needs for
granular reuse, cross-repository dependency visibility, and AI-assisted development.
Including it will help developers understand when its software-unit model fits
their needs and where Hydragen's intended file-inheritance model differs.

## What Changes

- Add a concise bitx entry to `FOUNDATIONS.md` under Existing approaches, using
  the established Good for, Core tradeoff, Maintenance, and Hydragen's goal fields.
- Distinguish bitx, classic Bit, and Bit Cloud where needed to avoid attributing
  one product's capabilities or limitations to another.
- Ground the comparison in primary sources covering software units, source editing
  and forks, API/dependency visibility, and relevant language and cloud boundaries.
- Compare those workflows with Hydragen's intended inherited content and explicit
  contributions without implying its unimplemented rendering or contribution
  capture already works, or claiming packages and components cannot share files.
- Explain potential coexistence: packages or Bit units can own shared libraries
  while Hydragen layers supply project content. Identify overlapping ownership
  and workspace-state concerns without claiming verified integration.
- Record dated maintenance observations for bitx alongside the entry; leave the
  separately proposed maintenance-refresh automation unimplemented.

## Capabilities

### New Capabilities

- `bitx-comparison`: A balanced, source-backed comparison of bitx with Hydragen in
  the foundations, including dated evidence and explicit capability boundaries.

### Modified Capabilities

None.

## Impact

- Documentation changes in `FOUNDATIONS.md`, with supporting source references.
- No CLI, layer manifest, schema, dependency, runtime, or Git-workflow changes.
- No Bit integration, performance benchmark, adoption commitment, or new product
  boundary. Existing unresolved rendering, update, and agent-interface decisions
  remain open.
- Review the pending `automate-maintenance-snapshots` change for its future
  repository inventory; do not expand this documentation change into automation.
