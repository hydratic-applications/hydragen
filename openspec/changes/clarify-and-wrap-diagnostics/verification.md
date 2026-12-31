# Verification

## Scope and review

The shared renderer and finite caller migration have passed independent source
review. Reviewed boundaries include explicit authored prose/literal runs,
opaque string defaults, unwrapped canonical `.body()`, separate logical headline
roles through delivery, hanging indentation, and native usage/example isolation.
The maintained family matrix records per-boundary adoption and exceptions.

The integration-helper review approved logical-headline severity assertions,
neutral supporting content, byte-preserved literal/opaque values, hanging
continuations and bounded structural guards. A test-only `Option<String>`
annotation corrected a compilation inference error.

## Execution so far

The first complete stable run compiled all targets and reported 1,078 passed,
38 failed and one existing ignored test. New renderer and five process-level
wrapping tests passed. Failures exposed superseded wording/layout expectations,
a fixture path spelling mismatch and a parser help-origin fixture error.
Source and integration owners revised the affected tests without changing
selection, schema acceptance, mutation or write-state behaviour.

A subsequent compile passed with the user-approved `show-removal-references`
increment included. Clippy stopped on two unused renderer methods; narrow
test-only/explicit API dispositions addressed those findings. A fresh combined
gate passed compilation, all-target Clippy with warnings denied, formatting, and
both full suites: **1,128 passed, 0 failed and 1 existing ignored test on each
of stable and Rust 1.89.0**, across 45 targets.

The first standalone smoke run stopped on a 40-column hanging quoted-path width
assertion. Review confirmed intentional indivisible-literal overflow. A bounded
known-atom/punctuation/indentation check corrected the harness; negative checks
reject surrounding prose, changed atoms and invented columns.

The final fresh gate, `readable-diagnostics-gates-e_n_h6g3`, passed compilation,
all-target Clippy with warnings denied, formatting, and both full suites:
**1,128 passed, 0 failed and 1 existing ignored test on each toolchain**.
All **72 standalone smoke cases** and the literal-boundary self-check passed.
Terminal transcripts and isolated fixture evidence are in
`readable-diagnostic-smoke-1xce9mko` under the approved temporary directory.

Representative 40/80-column styled/plain output was reviewed together. Quiet
one-shot success, actionable headlines and locally indented tips preserve the
intended visual hierarchy without new decoration. Literal paths can truthfully
overflow narrow terminals. Native controls/help and result layouts remain
separate. Suite and smoke checks retain opening-gap, cancellation, streams,
completion failure, warning ordering, escaping and filesystem-preservation
contracts; success does not certify unrelated configuration.

## Evidence and remaining boundary

Intermediate gate logs are under the approved temporary directory:

- `readable-diagnostics-gates-1i74mpn8`: first compile and complete stable run.
- `readable-diagnostics-gates-querxidl`: test-helper inference compilation failure.
- `readable-diagnostics-gates-l6c4w3od`: successful combined compilation and lint findings.
- `readable-diagnostics-gates-5hgq0g9s`: final passing compile/lint/format/stable/MSRV gates and initial standalone smoke evidence.
- `readable-diagnostics-gates-e_n_h6g3`: passing final fresh gates and all 72 standalone smoke cases after the truthful recovery correction.

`show-removal-references` separately supersedes the earlier prohibition on
display-only source reads for successful removal completion. Exact selection,
cleanup and failure diagnostics retain their established source-access rules.
The earlier diagnostic changes did not introduce that presentation lookup.

Historical verification records remain unchanged. No installation, commit, push
or archive has been performed.
