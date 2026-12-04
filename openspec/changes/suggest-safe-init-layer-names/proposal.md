## Why

Running `hydragen init` in `HT001` currently exits before guided setup because the
directory's name contains uppercase letters. A convenience default should help a
developer start, not prevent them from entering a valid name; the current error
also obscures the cause with a full path and every naming rule.

## What Changes

- Derive a best-effort layer-name suggestion from the current directory's final
  component only. Remove Latin accents where canonical Unicode decomposition
  yields an ASCII letter, lowercase ASCII letters, and convert underscores and
  ASCII spaces to hyphens; validate the candidate through the maintained schema.
  Treat composed and decomposed accent spellings consistently.
- Open guided setup after the existing safety checks even when no usable
  suggestion exists. Offer a valid suggestion such as `ht001`, or require an
  explicitly entered Name without a default.
- Preserve digits, including digit-only names. Do not relax layer-name validity,
  normalise explicit names, rename directories, or rewrite existing layer manifests.
- **BREAKING:** Flag-only init without `--name` uses the same deterministic
  transformed suggestion instead of requiring an unchanged directory name.
  If no usable candidate exists, it fails with specific `--name` recovery and
  never starts questions or author discovery.
- Make relevant, cause-specific diagnostics a product requirement across current
  and future CLI errors. A name containing uppercase letters should be explained
  in those terms, not by dumping unrelated naming constraints.
- Update contributor guidance, the existing DX value and everyday-development
  scenario, maintained diagnostics guidance, and tests to reflect the new policy.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `layer-initialization`: Best-effort directory-derived names, guided fallback,
  shared deterministic defaults for automation, and preservation of explicit input.
- `layer-manifest`: Keep init's shared schema-validation contract consistent with
  transformed directory suggestions and guided fallback, without changing content validity.
- `cli-interaction`: Optional Name defaults, non-blocking author preparation when
  the suggestion is absent, and relevant diagnostic causes across CLI errors.
- `cli-experience-principles`: Product-level expectations for helpful suggestions
  and cause-specific, relevant errors, reflected in foundations and review guidance.

## Impact

Likely implementation areas are `src/main.rs`, `src/interaction.rs`,
`src/layer_manifest/schema.rs` and its maintained supporting modules,
`src/diagnostics/`, init/interaction/diagnostic tests, and CLI help.
The maintained schema stays authoritative and its accepted names do not change.
A small maintained Unicode-normalisation dependency may be needed; review its
minimum Rust support and cost during implementation rather than maintaining an
ad hoc accent table. No registry integration, filesystem mutation beyond existing
init creation, broad transliteration engine, or general-purpose naming framework
is required.

This supersedes the explicit early-failure/no-transformation directory-default
policy. It does not weaken repository-location, occupied-path, schema-readiness,
input-route, cancellation, author privacy, or exclusive-write safeguards.
