## Decisions

Merge the accepted behaviours from both parents, not one complete side of each
conflict. Keep the PR's reference-based answers, conservative removal and typed
diagnostic layout. Adopt `main`'s required compatibility gate, simplified answer
summaries and grammatical inline lists.

### Eligibility before interpretation

Raw `observe` and `observe_source` remain guarded content-only decoding APIs.
A shared `check_observed_compatibility` wrapper attributes the existing
compatibility checker to a decoded layer manifest. Strict operational loaders,
including identity loading, must not bypass eligibility.

Removal checks its current layer immediately after decoding, before interpreting
dependencies, associations or destination metadata. Required local identity
lookup checks a source before projecting its name. Optional exact-selection
display lookup can silently omit an unavailable or ineligible source name.

Recheck compatibility on the original and reparsed candidate alongside removal's
existing prerequisites and exact expected-value proof. Do not replace that proof
with whole-document validity or normalize the declaration. Unrelated invalid
metadata remains preservable once eligibility is established.

### Presentation

Keep retained-reference-first dependency labels. Guided intent and answer-only
results join those labels using the shared conjunction formatter:

```text
Add ../alpha (alpha) and ../beta (beta) to app
Saved answers for ../alpha (alpha) and ../beta (beta) to app.
```

When references are added, use the dependency result without an additional
answer-saving summary. Answer-only output lists only dependencies receiving new
values, once in request order, with `to` identifying the destination. Counted
dependency outcome groups remain vertical.

Reuse shared separator facts when composing diagnostic text: separators are
authored prose, each escaped argument/reference is literal. Keep native syntax,
priority chains and opaque upstream data outside English-list formatting.

### Regression evidence

Add compatibility declarations to current test fixtures only when they are
intended to reach later behaviour. Preserve explicit missing/invalid/unmet
declaration cases and immutable historical corpus expectations. Test current
ineligibility, required-source ineligibility, silent optional-display fallback
and compatible removal of unrelated invalid values.

## Compatibility Impact

The package remains `0.1.0`; classify this increment as `development`.
Consumers of this PR branch now need explicit supported `hydragen` declarations,
as already required by `main`. Missing or unmet support cannot be treated as an
unrelated metadata defect or bypassed by exact removal. No declaration is
invented, widened, repaired or inserted into an existing user's layer.

Existing valid declarations retain their exact text and unrelated decoded data.
Add/remove identities remain reference-first, while answer-only and inline-list
wording follows the newer accepted `main` contract. Output is therefore
deliberately reconciled rather than promising the previous branch's full bytes.
Input matching, answer ownership, schema authority, streams, exit states and
atomic replacement safety are not relaxed.

The new assessment is
`changes/versioning/integrate-main-removal.json`. Evidence paths identify
maintained regression assets; executed results belong in this change's
verification record. No stable historical expectation, support declaration or
release policy is narrowed to make the integration pass.

Local answer groups intentionally change from declared-name keys to exact
retained-reference keys. The current development corpus's `add-records-answers`
case supplies and expects `./shared` instead of `shared`. Independent policy
review approved this bounded 0.x contract integration: the case ID, support,
inputs, answer value, success and non-mutation assertions remain unchanged.
Historical committed evidence remains unchanged; this does not claim
compatibility with the former development format.
