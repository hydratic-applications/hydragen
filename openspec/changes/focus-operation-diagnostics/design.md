## Context

**Status:** Runtime implementation is complete in the repository. Full stable and
Rust 1.89.0 suites, lint/format checks and the standalone CLI smoke passed; see
[verification evidence and limits](verification.md). A subsequent explicit request
authorized the recorded commit/push, PR update and verified local installation.
The source observations below describe the pre-change code.

`validate-removal-prerequisites` is implemented; its broad post-success findings
were deliberate under the earlier policy. Its verification remains historical
evidence, not evidence for this change.

The baseline is `openspec/specs/cli-interaction/spec.md` plus unarchived
`unify-diagnostic-context-presentation` and `improve-help-presentation` refinements.
Removal's capability exists in unarchived `remove-layer-dependencies`, superseded
for prerequisites/reporting by `validate-removal-prerequisites`.
`guide-dependency-removal` is a separate, unimplemented interaction proposal, not
the runtime baseline. Its artifacts have been reconciled with this reporting
policy; no guided removal is implemented by this change.

Pre-change source observations:

- `src/diagnostics/add_verification.rs`: `selected_path` reconstructs observed
  dependency filenames from references, but otherwise prints resolved paths;
  `diagnostic` conditionally adds an absolute declaring-base sentence.
- `src/diagnostics/removal.rs`: `completed_warning` iterates every retention,
  remaining finding and inspection limitation. It repeats the layer manifest path
  and completed state; `diagnostic` has its own nested-invocation base handling.
- `src/removal.rs`: `plan_answers` preserves values correctly, but its blanket
  opaque/unknown-survivor retention reasons do not establish a selected answer
  member whose cleanup was prevented. Original/remaining destination inspection
  also audits own questions; name projection observes source findings.
- `src/diagnostics.rs`: duplicate and post-init observation warnings carry
  discovery/created paths. These warnings concern actual file selection or the
  creation consequence and remain relevant.
- `src/diagnostics/operations.rs`, `content.rs` and `src/presentation.rs`:
  loading, edit, replacement, reporting and invalid-destination fallback display
  structured paths; opaque child text must not be rewritten.
- `src/main.rs::run_remove_with`: warning delivery currently precedes the fallible
  stdout completion write/flush.

## Goals / Non-Goals

**Goals:** A shared policy for all CLI commands: intelligible layer-context paths,
only relevant warnings, and primary success before post-write consequences.
Keep the foundations' quiet DX, performance, exact preservation and honest state.

**Non-Goals:** No checking command or comprehensive validation implementation;
no changed schema acceptance, selection, answer ownership, canonical formatting,
replacement, interaction, streams or exit codes. No migration, orphan sweeping,
new flags, forced source reads, publication, installation or runtime verification
in this planning pass. Do not rebuild every diagnostic body or re-audit unrelated
wording/style already covered by the maintained diagnostic family matrix.

## Decisions

### 1. Share typed path context, not remove-only shortening

Carry an established layer root, invocation location and path role at CLI
adaptation/delivery boundaries. The root is the selected layer manifest directory
for dependent operations, or the established init target. It is not automatically
the process working directory. Reuse existing observations; display starts no new
filesystem, canonicalization or network work.

Keep three different things distinct:

- A supplied/stored dependency reference or answer key retains its exact spelling,
  even if absolute, aliased or invalid. It is selection/configuration data.
- A diagnostic filesystem path identifies the affected file/directory. In the
  established layer context, prefer `layer.yaml`, `subdir/file`, or an intelligible
  `../layer-a/layer.yaml` instead of repeating an absolute root.
- Metadata such as an author URL, literal answer or schema data is not a path to
  reformat. Opaque I/O/parser/library prose is escaped, never searched for paths.

Use native path components and known base/identity facts, not string-prefix
stripping or English parsing. Within-layer paths are relative to the layer root.
Outside paths may use `..` when that identifies the actual target unambiguously;
retain necessary absolute paths for different native volumes/roots, unknown
base/alias relationships, or actionable real-path recovery (including staging and
symlink failures). Do not lexically cancel symlink-sensitive components to invent
a relationship. A reference label may remain unchanged beside a different
resolved-file path when both are needed.

When invoked in `layer-b/src`, `layer.yaml` still means `layer-b/layer.yaml`;
give one concise layer-root/base context where needed. Do not label a nested
invocation as the same base or repeat the absolute root on every row. Before a
root is established, retain the existing missing-current-layer explanation and
use supplied/known paths with honest base context rather than inventing a layer.

**Alternative rejected:** stripping a prefix in remove or making every path
relative to cwd. Both confuse display with identity and fail nested/alias cases.

### 2. Relevance is about the requested operation, not general validity

A warning must explain an actual limitation or consequence of the requested work.
Pre-existing unrelated invalid fields, unmatched groups or audit incompleteness
are not automatically warnings. Silence is not certification: success names the
completed operation, never declares the whole configuration valid.

Keep maintained validators authoritative and every required guarded-decode,
reference classification, name projection, schema setup, association ownership,
representability and exact expected-value proof. Separate those prerequisites
from optional whole-document auditing. Remove unsolicited own-question compilation
and broad original/remaining/source-content audit collection that exists only to
populate warnings; do not delete shared inspection APIs used by other callers or
weaken resource limits on required work. If a necessary safety check cannot finish,
stop rather than convert it into a warning. A budget for an unrequested audit
creates neither a required audit nor a warning that it was not completed.
Strict add/init and generic full-validity interfaces are unchanged.

This intentionally supersedes the earlier “warn about remaining configuration”
and mandatory advisory own-question inspection policy, not the definition of
validity or earlier verification. Comprehensive diagnosis belongs to future
checking work; no name, interface or implemented command is implied.

**Alternative rejected:** merely hide all warnings at the renderer. That leaves
unnecessary work and can hide real selected-cleanup consequences.

### 3. Derive selected cleanup effects before deciding to warn

Preserve the existing conservative deletion/retention plan unchanged. Add typed,
payload-free evidence of which selected canonical member would otherwise have
been deleted and why it could not be; do not treat `retentions().is_empty()` or
an inspection-complete flag as the relevance predicate.

The minimum conservative relevance matrix is:

- **Unmatched/legacy group:** preserve silently. It has no proven selected owner.
  With unique name lookup, the user's example prints only
  `Removed layer-a from layer-b.`; exact-reference selection still prints that
  reference, not a name obtained through a new source read.
- **Known surviving owner of a shared group:** preserve silently. The group remains
  associated with a declaration the user did not select. This is correct
  retained ownership, not incomplete selected cleanup or a warning merely because
  a collision existed before removal.
- **Unknown surviving declarations:** warn only if an object member exists at a
  schema-derived selected key, at least one proven owner is selected, all known
  owners are selected, and unresolved surviving ownership is what prevents its
  deletion. Identify that member and uncertainty; do not say it belongs exclusively
  to the removed layer. If no such member exists, preserve silently.
- **Opaque answers:** preserve silently on opacity alone. A non-object cannot
  establish a selected canonical member or its owner; do not claim “selected
  answers remain” or infer members from nested payloads. Any future warning about
  materially limited cleanup needs independent typed evidence of that limitation,
  not just the pre-existing container shape.
- **Unrelated metadata/questions/source findings or audit limit:** no warning.
  A source name may still be valid without validating its questions.
- **Duplicate discovery / post-create duplicate-check failure:** retain warnings:
  these explain which file actually governs the operation or uncertainty created
  by its creation lifecycle, not an unrelated configuration audit.

Unknown selected references still have no invented key; a legacy-looking member
owned by a surviving published declaration keeps that association. No answer
payload or nested schema/validator fragment is printed. Bound relevant notices to
32 invocation-wide and summarize omitted *relevant consequences*, not “configuration
not fully checked.” Required proof is never budget-truncated.

**Alternative rejected:** warn for every preserved value or suppress all retention
warnings. The former recreates the noise; the latter hides demonstrated withheld
cleanup for a selected canonical member.

### 4. Report the primary result before post-write warnings

After successful creation/replacement, attempt the established completion
write/flush first, then relevant post-write warnings. This applies across commands,
including init's post-create observation, not only remove. Discovery warnings that
explain selection before use/dependent failures keep their current timing and
once-per-directory deduplication.

Preserve stdout completion for compact execution, stderr completion for native
guided sessions, stderr warnings/errors, one invocation-opening gap and existing
style gates. This is program-order delivery, not a guarantee that independently
redirected stdout/stderr will be observed in that order. Each post-write warning
remains truthful on its own, with a concise completed-operation context rather
than a repeated success paragraph or certification.

If the fallible completion path fails, stop normal completion and use its existing
fatal already-created/updated diagnostic; do not follow it with queued routine
post-write warnings. Diagnostic delivery stays best effort, without status changes,
rollback, descriptor probing or terminal reopening. Preserve preparation/no-change,
partial creation, staging-leftover and already-updated failure distinctions.

**Alternative rejected:** move warnings to stdout or suppress completion errors.
Neither is needed for success-first presentation and both break automation.

## Risks / Trade-offs

- **Quiet success may be mistaken for validation** → State operation scope in
  help/references, not a repeated validity disclaimer after every success.
- **Path shortening may hide identity** → Keep typed roles, component-aware
  relationships, one meaningful base and necessary absolute recovery paths.
- **Required checks may be removed along with audits** → Inventory each inspect
  call and retain setup/classification/proof dependencies explicitly; regress
  safety and strict callers alongside negative warning assertions.
- **Existing tests encode old warning policy** → Revise only affected assertions,
  preserve filesystem/ownership checks, and record new evidence separately.
- **Cross-stream order is outside the process's control** → Test completion/flush
  call order and standalone warning truthfulness, not guaranteed reader receipt.

## Migration Plan

Implementation followed independent review and the explicit user apply request.
Shared path context, selected-effect facts, audit separation, delivery order and
focused fixtures are implemented, and current guidance reflects them. No stored
data migration is needed. Reverting a later presentation change must not revert
completed user operations or change answer preservation.

Do not rewrite predecessor artifacts or verification. When synchronizing specs,
apply this delta after the implemented predecessor deltas. The guided-removal
proposal's reporting baseline is reconciled to this change, but its interaction
remains unimplemented.

## Open Questions

No additional product decision is required for the minimum conservative matrix.
Review should explicitly challenge any proposed opacity/ambiguity warning that
lacks selected-member evidence; expanding that criterion needs a separately
justified decision, not a catch-all fallback. Exact helper signatures and concise
base/warning wording remain implementation/review choices. The future checking
command's name, traversal, reporting and fix policy remain open.
