# Verification

## Scope

This increment changes removal completion labels, not dependency selection or
answer cleanup. It is being verified together with the uncommitted
`clarify-and-wrap-diagnostics` changes already present on this branch.

## Source review

Independent review approved the implementation boundary: enrichment runs after
successful candidate preparation, uses separate display metadata, reuses known
names/cache entries, and reads only selected valid local sources. Display-only
discovery observations and failures are discarded. Application and preservation
proof do not use display names. Labels preserve and escape each stored reference
and optional local name independently.

New focused tests cover equivalent selectors, silent missing/malformed/nonregular
source fallback, invalid names, duplicate discovery, source symlinks, full
published versions, batch ordering/deduplication, escaping, known-name/cache reuse
and application after a source disappears.

## Execution status

All test targets compiled in the first combined gate. Clippy then stopped on two
unused methods from the diagnostic-renderer increment; the methods received
narrow test-only/explicit API dispositions, with no runtime behaviour change.
The final combined gate passed compilation, all-target Clippy with warnings
denied, formatting, and both full test suites:

- Stable: **1,128 passed, 0 failed, 1 existing ignored**, 45 targets.
- Rust 1.89.0: **1,128 passed, 0 failed, 1 existing ignored**, 45 targets.

Evidence: `readable-diagnostics-gates-5hgq0g9s` under the approved temporary
directory. All five focused reference-result process tests passed, as did
removal core, CLI and terminal coverage.

The first standalone smoke run stopped at a width assertion for a hanging
quoted path in 40-column plain output. Review confirmed intentional indivisible
literal overflow: the 31-cell path, attached quotes/period and seven-cell hanging
indent total 41 cells. The harness was corrected to recognize only known
indivisible atoms and enumerated punctuation at established indentation, with
negative self-checks rejecting extra prose, changed atoms and invented columns.

The final fresh gate, `readable-diagnostics-gates-e_n_h6g3`, passed compilation,
Clippy, formatting, both 1,128-test suites and **all 72 standalone smoke cases**.
The smoke boundary self-check also passed. Raw/plain terminal transcripts and
fixture evidence are in `readable-diagnostic-smoke-1xce9mko`.

The tested worktree executable's SHA-256 is
`8ab2824fafa12c7f409b54dffa8b81f1c9f369c363a14a7cc18696e09efcbb4c`.
These are local build results, not an installed or published release.

The captured and 80-column styled transcripts show both selectors producing
`Removed ../layer-a (layer-a) from layer-b.` Silent fallback, full published
versions, batch order/deduplication and unchanged legacy answer retention passed.
Final output review also removed a stale recovery claim of zero source reads;
the tip now gives the copy-entry action without contradicting optional lookup.

## Limits

Optional lookup reuses synchronous filesystem observation. It adds no hard
wall-clock or initial-read byte bound. A display name is an observation, not a
full source-validity certificate or a replacement-time freshness guarantee.

No local installation, commit, push or archival has been performed. Verification
uses isolated fixtures, not the user's HT001 layer manifest.
