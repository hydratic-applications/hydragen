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

CI follow-up: Windows canonical disk paths and ordinary working-directory paths
can differ only by the verbatim disk prefix. For diagnostic display, compare
native components through a bounded projection of ordinary ASCII disk paths.
Do not resolve aliases, change case, reduce navigation components, strip ambiguous
trailing dots/spaces, or reinterpret device names, UNC paths or non-ASCII names.
Those remain unchanged when native comparisons cannot establish context. This
patch corrects layer-relative display and redundant base notes without changing
filesystem operations, stored references, answer keys, streams or exits. Windows
regressions exercise equal/nested roots, siblings, different volumes and
conservative fallback; see `compare-windows-diagnostic-prefixes`.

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

The third specifically reviewed current-corpus adjustment changes only the
incomplete-check required headline fragment's ending from `consumer.` to
`consumer:`. This requires the deliberately adopted action/cause boundary
exactly, rather than dropping the assertion or accepting either form. Refusal,
`./missing`, the no-change report, support, inputs and filesystem assertions
remain unchanged. Evaluator/helper code and historical committed evidence are
not edited.

### Latest base: self-add and new-edge cycles

During resolution, `main` advanced to `0e030262ea849dad1a18b18c26f199b37fa3d863`.
The final integration also preserves its dedicated local self-add error and
bounded cycle check for genuinely new local relationships. Re-adds and
answer-only/formatting-only updates retain direct verification without a graph
audit. Traverse local edges from each declaring layer's directory, terminate
revisited identities normally and keep published edges offline.

New-edge checking must not become removal traversal or a broader removal
validity gate. Keep proven cycles distinct from incomplete checks, preserve
work-budget accounting, and render arrows as cycle syntax rather than an English
inline list. Review the new typed failures through the same diagnostic boundary.

The first merge commit is a local integration checkpoint, explicitly unverified
and not pushed alone. Final execution evidence applies to the combined tree after
the second merge, not to that intermediate snapshot.

### Error payload representation

The merged compatibility payloads made two returned error types exceed the lint
size threshold. Localized indirection keeps the nested error models unchanged:
`RemoveApplicationError::Preparation` holds `Box<EditError>`, and
`InitCreationError.discovery` holds `Option<Box<LayerManifestDiscovery>>`.
This is a development Rust API representation change; direct constructors or
patterns must account for the boxes. CLI output, acceptance, I/O, state facts and
the concrete `Error::source` types are unchanged. Regression coverage checks the
removal preparation source's concrete downcast and pointer identity.
