## Why

Removing a local dependency by name or by its stored path selects the same
declaration but currently produces different result labels. Developers should
see exactly which dependency entry was removed, whichever selector they used.

## What Changes

- Report the unchanged stored reference first in single and batch results.
- Supplement local paths with their declared name in parentheses when available.
- Reuse names already established for selection; otherwise attempt a silent,
  guarded lookup of selected local sources solely for display.
- Missing or unusable sources omit the supplementary name, never block exact
  removal, and produce no display-only warnings.
- Published references retain their full stored spelling, without parentheses.

## Capabilities

### Modified Capabilities

- `layer-dependency-removal`: Reference-first completion and optional name lookup.

## Impact

Removal presentation and optional result metadata change. Selection, answer
ownership, candidate preservation, replacement, streams and write states do not.
This explicitly supersedes the earlier prohibition on source reads solely for
display, not the source-independent prerequisites for exact removal.
