## Why

Bare `hydragen remove` currently returns a missing-argument error even when a
developer could choose from the current layer's declared dependencies. A native
multi-select would make removal easier to discover and use without remembering
exact names or paths, while preserving predictable automation.

## What Changes

- In an eligible interactive terminal, offer a cliclack multi-select when
  `hydragen remove` receives no selections.
- List identical raw-string reference groups once in first-occurrence declaration
  order, retaining all occurrence identities, including invalid strings.
  Do not read source layers just to populate or label choices.
- Start with nothing selected; require at least one selection, explain that
  removal deletes only provably owned answer members, retains uncertain data with
  warnings and does not delete source or project files. Support cancellation
  without writes.
- Keep explicit arguments prompt-free. Keep argument-free automation a usage
  failure before project access, including CI, redirected streams, and
  `--non-interactive`.
- Report an empty dependency list as a successful informational no-op, without a
  picker, formatting, or writes.
- Reuse operation-aware selection, proven answer cleanup/conservative retention,
  canonical preservation proof, atomic replacement,
  styling and truthful write-state reporting.
- Supersede only the initial removal change's always-prompt-free/no-arguments
  policy and its corresponding help/completion rules. No new flags or confirmation
  step are introduced.

## Capabilities

### New Capabilities

- `guided-dependency-removal`: Native direct-dependency multi-selection, safe
  defaults, empty-list handling, cancellation and guided completion.

### Modified Capabilities

- `layer-dependency-removal`: Allow a guided no-argument route while retaining
  prompt-free explicit batches, automation boundaries, and removal safety.
  This capability is introduced by the prerequisite
  `remove-layer-dependencies`, then refined by `validate-removal-prerequisites`;
  reconcile those prerequisites before applying this unimplemented follow-up.

## Impact

- Depends on `remove-layer-dependencies`, its answer-key prerequisite and
  `validate-removal-prerequisites`; it must not be applied independently of that
  integrated, verified baseline.
- Changes CLI parsing/dispatch in `src/main.rs`, shared interaction in
  `src/interaction.rs`, removal preparation in `src/removal.rs`, and help/parser
  metadata and diagnostics.
- Extends current cliclack use; no new dependency, network access, identity
  discovery, lock, rendering or source mutation is required.
- Updates README, agent guidance, focused diagnostics references and design
  decisions at implementation time. Adds core, parser, cancellation, output-failure
  and real-terminal tests. Existing explicit removal semantics remain unchanged.
