# Open design questions

These questions are shared planning context for OpenSpec changes to Hydragen.
They describe unresolved product and design choices, not agreed requirements.
[FOUNDATIONS.md](../FOUNDATIONS.md) records the product's beliefs and goals;
[AGENTS.md](../AGENTS.md#openspec-planning-and-decisions) explains how to use and
maintain this question list.

Resolve the questions relevant to the current change as they become necessary.
The examples below are possibilities, not selected designs or a requirement to
design everything upfront.

1. **Audience and initial scope.** Who should the first useful version serve:
   individual developers, teams, or both? Which ecosystems should it support first,
   and how broad should support beyond them be?
   - **Initial implementation scope:** Start with `hydragen init`, which creates a
     layer manifest without requiring a root/dependent type choice.
     Dependency management and inheritance are later increments; this does not
     settle the broader audience or ecosystem questions. See the
     [initialisation proposal](changes/archive/2026-10-16-add-layer-init/proposal.md) and
     [layer-type decision](changes/archive/2026-10-16-add-layer-init/design.md#initialise-a-layer-without-a-type-declaration).
2. **Shared sources and references.** Where do shared sources live—a repository,
   package, or directory? How do developers and agents find available sources and
   decide which to use? How does a consumer select a source and version, and which
   commands support that workflow? Should references pin a version, follow updates
   automatically, or support both by consumer choice?
   - **Partial resolution:** Every layer has a layer manifest declaring its required
     name, optional author and description, and the other layers it depends on. Name
     and any supplied description must be non-blank strings. Author accepts a
     non-blank string or a name-bearing object with optional email/URL, through
     the author-contact extension below. An omitted dependency list and an empty
     list both mean no dependencies. See the
     [layer manifest decision and draft schema choices](changes/archive/2026-10-16-define-layer-manifest/design.md#decisions).
     That increment left source locations and reference/version syntax open;
     the dependency-declaration decision below resolves the initial subset.
   - **Dependency-declaration decision:** Use `hydragen add` for local-path batch
     additions and an ordered `dependencies` list of reference strings. Explicit
     paths have no version; published declarations use `name@version` with exact
     SemVer versions only, including optional prerelease/build identifiers. No
     ranges, tags, implicit versions, or lockfile generation. The initial command
     verifies local layers and recognises existing published declarations without
     registry access; adding published layers, publishing, and registry design
     remain deferred. Names follow an explicit lowercase, npm-inspired policy
     without silent conversion. See the
      [reference decision](changes/archive/2026-10-18-add-local-layer-dependencies/design.md#use-ordered-reference-strings-without-duplicated-names),
      [exact-version decision](changes/archive/2026-10-18-add-local-layer-dependencies/design.md#accept-exact-published-declarations-but-defer-published-addition),
      and [name policy](changes/archive/2026-10-18-add-local-layer-dependencies/design.md#adopt-an-explicit-lowercase-name-policy-through-the-maintained-schema).
   - **Operational validation decision:** Add verifies the current layer and all
     direct local dependencies, enforces unique names including the current layer,
     and verifies a complete new batch before editing. Share those read-only checks
     with other dependent operations and the future validate command. This does
     not limit validate's eventual scope or require chain traversal in add. See
      [direct verification](changes/archive/2026-10-18-add-local-layer-dependencies/design.md#verify-direct-relationships-through-reusable-read-only-operations).
    - **Implemented self-dependency diagnostic refinement:** A local path resolving to
      the current layer directory has a known self-dependency cause, distinct from
      a different local directory or published declaration sharing its name.
      Report that cause concisely without weakening name uniqueness or inferring
      published identity. See the
      [identity decision](changes/clarify-local-self-dependency-error/design.md#classify-confirmed-local-identity-with-a-dedicated-typed-failure)
      and [focused diagnostic](changes/clarify-local-self-dependency-error/design.md#keep-the-single-source-error-focused).
    - **Implemented incremental cycle checking:** Reject genuinely new local
      relationships that close a proven path back to the destination, including
      `layer-a -> layer-b -> layer-a` and
      `layer-x -> layer-y -> layer-z -> layer-x`. This deliberately extends
      direct-only verification for new relationships, not re-adds or a general
      graph audit. Research finds
      that npm permits package cycles, while Hydragen's inheritance model has no
      agreed partial-result semantics. The user selected checking genuinely new
      local edges for a path back to the destination, not auditing pre-existing
      downstream cycles. The user selected blocking incomplete local checks with
      a distinct error, not a cycle claim; reviewed finite work budgets and
      deterministic evidence selection are recorded in the design;
      see the [research and scope decision](changes/clarify-local-self-dependency-error/cycle-research.md)
      and [incremental checking design](changes/clarify-local-self-dependency-error/design.md#reject-cycles-introduced-by-a-new-edge-not-pre-existing-downstream-cycles).
    - **Terminology decision:** Use “layer manifest” in full throughout Hydragen's
     documentation, CLI, code, and tests to distinguish it from other tools'
     manifests. File contents and behavior do not change. See the
     [terminology decision](changes/use-layer-manifest-terminology/design.md).
    - **Field-order direction:** Field order is output presentation, not input
      validity. The earlier implementation kept identifying metadata familiar
      while preserving authored source layout. See the historical
      [field-order decision](changes/archive/2026-10-19-guide-layer-manifest-field-order/design.md#guide-field-order-without-enforcing-it-on-input)
      and [insertion rules](changes/archive/2026-10-19-guide-layer-manifest-field-order/design.md#append-a-missing-dependency-field-without-moving-existing-fields).
      The **canonical-formatting decision** supersedes that source-layout promise:
      Hydragen owns the complete destination layer manifest's presentation on
      successful init/add, preserving configuration values but not comments,
      whitespace or physical object-member order. A semantic repeat can need a
      formatting-only update; only byte-identical canonical repeats are true
      no-ops. TOML native table grouping governs physical placement. See the
      [canonical formatting design](changes/pretty-layer-manifest-updates/design.md).
      A separate formatter command and the future validate/fix policy remain
      deferred; read-only loading does not format source files.
   - **Implemented author-contact extension:** Accept npm-style author objects with
     a required name and optional email/URL alongside existing strings; init
     generates objects without a representation question. Explicit Author input
     recognises shorthand and treats other text as a literal name. Existing
     layer manifests are not rewritten. See the
     [representation and validation decision](changes/archive/2026-11-30-extend-init-author-details/design.md#accept-both-representations-without-rewriting-existing-author-data)
     and [input interpretation](changes/archive/2026-11-30-extend-init-author-details/design.md#interpret-shorthand-only-at-explicit-input-boundaries).
    - **Historical insertion safety refinement:** Preserve YAML string meaning and
     multiline collection/comment layout, not only values compared through the
     same decoder. Check source-sensitive insertion boundaries, including terminal
     block-scalar keys with implicit null values, and retain safe ordinary YAML.
     Use independent source-preservation regressions without requiring one global
     insertion site. See the [source-facts decision](changes/amend-local-add-review-findings/design.md#guard-the-actual-scanner-scalar-using-bounded-source-facts),
     [flow-layout decision](changes/amend-local-add-review-findings/design.md#separate-flow-collection-boundaries-from-insertion-layout)
      and [regression decision](changes/amend-local-add-review-findings/design.md#test-permitted-source-changes-independently).
      Canonical formatting replaces insertion editing, but still requires exact
      configuration-value checks and no writes on failed or lossy preparation.
    - **Implemented direct-removal decision:** Add a prompt-free
      `hydragen remove` batch command selecting declared names or exact stored
       references. The initial rule removed complete declaration-derived answer
       groups together; the bounded prerequisite refinement below replaces that
        unconditional cleanup/full-validity rule. Exact-reference selection and
        cleanup need no source access;
      name lookup requires all direct local identities, including for
      published-name requests, and rejects unavailable or ambiguous identities
      with exact-reference recovery. The answer-key prerequisite and removal are
      implemented and verified together in one branch, for one PR. Content
      deletion and contribution reconciliation remain deferred. See the
       [removal design](changes/remove-layer-dependencies/design.md#verify-only-what-selection-and-cleanup-require),
      [cleanup decision](changes/remove-layer-dependencies/design.md#delete-declarations-and-complete-answer-groups-in-one-plan),
       and [verification evidence and limits](changes/remove-layer-dependencies/verification.md).
    - **Agreed reference-first removal result:** Report the unchanged stored
      dependency reference, regardless of the selector used. Local paths add a
      declared name in parentheses when available; published references retain
      their full version without parentheses. After successful plan preparation,
      optional reads of selected local sources may supply display names, silently
      falling back to the reference alone. This supersedes the earlier ban on
      display-only source reads, not source-independent exact selection/cleanup.
      See the [presentation boundary](changes/show-removal-references/design.md).
    - **Agreed consistent dependency labels:** Extend reference-first identity
      to add outcomes, saved-answer feedback, guided intent and known-question
      context, using retained verified declarations and no new lookups. Preserve
      destination names, answer keys, raw source evidence and name-validation
      facts as distinct concepts. This supersedes earlier name-only introduction
      and question-context presentation, not answer association or controls.
      See the [shared-label decision](changes/unify-dependency-labels/design.md).
    - **Proposed guided-removal follow-up:** An eligible argument-free
      `hydragen remove` would offer a native multi-select of direct stored
       references, with nothing preselected, no source reads, and the same proven
       whole-member cleanup or uncertain-data retention as explicit removal.
       Explicit arguments remain prompt-free; bare automation
      retains its pre-project-access usage failure. This deliberately changes the
      initial always-prompt-free rule and is not implemented. See the
      [route decision](changes/guide-dependency-removal/design.md#select-the-route-before-project-access)
      and [selection design](changes/guide-dependency-removal/design.md#make-selection-deliberate-and-native).
     - **Agreed operation-specific validation policy:** Continue when the requested
       operation can be completed safely without full validity; error and stop when
       its required facts cannot be established. Do not silently discard data or
       guess ambiguous answer ownership. The approved reporting refinement below
       limits warnings to relevant operation limitations/consequences, not every
       remaining defect. Once a checking command exists, relevant warnings should
       direct developers to it; its name and interface remain undecided. This
       supersedes blanket full-validity gating as a product rule, not the schema's
       definition of valid content. The implemented bounded remove contract uses
       all-occurrence exact selection, conservative retention of
       legacy/shared/opaque/uncertain answers, a complete name universe for name
       lookup and exact decoded preservation proof. Its broad warning/inspection
       policy is superseded by the implemented reporting refinement below. Generic
       strict loading, validation, encoding, add and init remain unchanged; this is not
       implementation across all operations. The earlier implementation and CLI
       integration passed full stable and Rust 1.89.0 suites; see the
       [verification evidence and limits](changes/validate-removal-prerequisites/verification.md),
       [removal prerequisite decision](changes/validate-removal-prerequisites/design.md),
       [product scenario](../FOUNDATIONS.md#repairing-configuration-without-unrelated-blockers)
       and [guided-removal design boundary](changes/guide-dependency-removal/design.md#respect-the-operation-specific-validation-policy).
     - **Implemented operation-focused diagnostic refinement:**
       All CLI commands default filesystem path display to the established layer
       root, not a nested invocation or an absolute self path. Keep unchanged
       references distinct from displayed paths and metadata, with meaningful
       outside/base/absolute recovery context. Report primary success before
       relevant post-write warnings; preserve streams, exits, best-effort
       diagnostics and already-written failure states. Unmatched legacy groups,
       known surviving shared ownership and opaque answers alone are silent;
       warn only for demonstrated selected-cleanup limitations. Stop removal's
       broad warning-only content/own-question audits, not required schema setup,
       selection, ownership or exact preservation checks. This supersedes broad
       remaining-finding/retention reporting and advisory inspection in the
       implemented prerequisite increment, not its historical verification or
        schema authority. See the
        [shared decisions and relevance matrix](changes/focus-operation-diagnostics/design.md#decisions)
        and [verification evidence and limits](changes/focus-operation-diagnostics/verification.md).
       No checking command is implemented or named. The separate guided-removal
       proposal has been reconciled with this reporting baseline but remains
       unimplemented; its picker and interaction decisions are unchanged.
3. **Files and tool dependency.** Are shared files committed into a consumer's
   repository, or created or linked by Hydragen when needed? What project layout
   does this require? Can collaborators and continuous integration (CI) build,
   run, and edit the project without Hydragen installed? What must work after a
   plain clone?
   - **Filename and format resolution:** The layer manifest remains at the layer's
     repository root, with one of five fixed filenames. Selection follows
     `layer.yaml` > `layer.yml` > `layer.toml` > `layer.json` > `layer.jsonc`;
     new layer manifests default to YAML. This offers familiar editing formats while
     keeping the governing file predictable: duplicates are warned about, not
     merged, and a selected-file error does not cause fallback. See the
     [format and priority decision](changes/archive/2026-10-17-support-layer-manifest-formats/design.md#fixed-filenames-and-an-explicit-priority-order)
     and [discovery/loading separation](changes/archive/2026-10-17-support-layer-manifest-formats/design.md#separate-discovery-loading-validation-and-presentation).
     This supersedes the JSON-only part of the historical
     [layer manifest location decision](changes/archive/2026-10-16-define-layer-manifest/design.md#agreed-layer-manifest-filename-location-and-format),
      not its repository-root location.
    - **YAML tag compatibility refinement:** The latest YAML-parser migration
      requires standard type-tag identities such as `!!str` and `!!int`, including
      handles that resolve to their standard URIs. Former local/legacy aliases
      such as `!str` and `!int` are explicitly rejected with migration guidance;
      binary data remains unsupported. The user chose this bounded input change
      rather than a compatibility adapter or retaining an outdated parser. See the
       [tag migration decision](changes/update-dependencies-full-coverage/design.md#require-standard-yaml-tag-identities-rather-than-retain-legacy-aliases).
    - **JSONC depth refinement:** Count actual array/object containers toward the
      upgraded parser's 512-container limit, not object-property ranges. The user
      approved expanded deep-object acceptance and changed depth-error locations;
      strict JSON token checks and schema limits remain. See the
      [JSONC depth decision](changes/update-dependencies-full-coverage/design.md#adopt-the-jsonc-parsers-consistent-container-depth-limit).
   - **Partial resolution:** The CLI renders the layer result of a dependent layer
     into its workspace. The layer result is the files and directory structure
     produced by applying its contributions to inherited content; the workspace
     is the directory where developers and agents edit those files. Workspace
     files are not committed; the repository records the layer manifest
     and the layer's own contributions. The CLI handles translation between the
     two. See [the layer model](../FOUNDATIONS.md#the-layer-model).
     Directory layout, how files are made available, and installation requirements
     for collaborators and CI remain open.
   - **Initialisation decision:** `hydragen init` targets the current directory,
     permits initialisation before Git setup, and refuses a location below a
     detected conventional Git working-tree root. It creates only the selected
     layer manifest and does not initialise Git or render files. See the historical
     [directory and repository-boundary decision](changes/archive/2026-10-16-add-layer-init/design.md#use-the-current-directory-and-respect-repository-boundaries)
     and [initialisation requirements](specs/layer-initialization/spec.md).
     The new [creation lifecycle decision](changes/archive/2026-10-17-support-layer-manifest-formats/design.md#check-once-for-permission-to-initialise-keep-exact-target-exclusive-creation)
     replaces JSON-only checks: any occupied supported name initially refuses
     init, but the final write exclusively creates only the chosen path. There is
     no lock or late refusal because a different format appeared. Best-effort
     post-write discovery warns about observed duplicates or a failed check
     without undoing successful creation. This keeps overhead low but allows
     concurrent invocations to create different formats in the same directory.
   - **Dependency-command location decision:** Add searches upward for the nearest
     occupied supported layer manifest directory, through the filesystem root
     without a Git boundary; it does not skip invalid selections. Relative paths
     resolve from that layer manifest's directory and are stored unchanged. This
     does not change init's location guard or make shared single-directory
     discovery search ancestors. See the
      [discovery decision](changes/archive/2026-10-18-add-local-layer-dependencies/design.md#search-upward-for-the-nearest-layer-manifest)
      and [relative-path decision](changes/archive/2026-10-18-add-local-layer-dependencies/design.md#resolve-relative-arguments-from-the-declaring-layer).
4. **Local changes.** May a consumer edit a shared file in place? How would a local
   exception, a change to the shared source, or a decision to stop sharing be
   distinguished, and what happens to each on the next update? How can a consumer
   propose or contribute a reusable improvement back to the shared source?
   - **Partial resolution:** Developers and agents edit ordinary files in the
     dependent layer's workspace. The CLI uses
     [contribution capture](../GLOSSARY.md#contribution-capture) to reflect those
     edits in its contributions rather than requiring users to author patches or
     deletion markers during ordinary editing. See
     [the layer model](../FOUNDATIONS.md#the-layer-model).
      Commands and translation timing, handling shared-source improvements,
      reconciling content and contributions after stopping a declared relationship,
      and update behaviour remain open. The bounded declaration-and-answer removal
      decision above does not resolve those content consequences.
5. **Partially shared files.** How are shared dependencies, scripts, or settings
   combined with consumer-owned content in one file? How are conflicting choices
   resolved while preserving one [authoritative source](../GLOSSARY.md#authoritative-source)
   for each shared part?
6. **Incompatible updates.** What happens when a shared source removes a file,
   changes its structure, or requires consumers to change their code? Who supplies
   and runs migration steps, and how are updates across layers coordinated?
   - **Published version-change boundary:** Future published add must reject a
     different version of an already-declared layer rather than overwrite it.
     An explicit upgrade/version-change workflow is deferred; migration and
     compatibility handling remain open. See the
      [published-reference decision](changes/archive/2026-10-18-add-local-layer-dependencies/design.md#accept-exact-published-declarations-but-defer-published-addition).
    - **Hydragen-version compatibility decision:** A layer's required
      `hydragen` declaration describes supported CLI versions, with no
     bypass and automatic init defaults. This is distinct from upgrading a
     published layer dependency or migrating its contributions. See
     [question 15](#15-layer-and-hydragen-version-compatibility) and the
     [compatibility design](changes/establish-layer-compatibility/design.md).
7. **Product boundaries and non-goals.** Which responsibilities should Hydragen
   explicitly leave to existing tools—for example package management, monorepo
   coordination, builds, or Git operations? These exclusions, called non-goals,
   have not been agreed.
   - **Customisation principle:** Layers can expose extension interfaces and
     supported choices just as packages can; neither has a blanket preference.
     Extensive local modification is a reason to review layer design or fit.
     Seeing and editing a complete configuration can justify a layer even when
     native overrides exist. See the
     [decision and rationale](changes/clarify-reuse-boundaries/design.md#preserve-shared-responsibilities-without-ranking-distribution-mechanisms).
     Operational boundaries remain open.
8. **Rust and the CLI.** What benefits motivate the intended Rust implementation,
    and should this detail remain in the product foundations or move to an
    implementation document?
    - **Compiler-support decision:** Declare a minimum supported Rust version
      (MSRV) in `Cargo.toml`, verify it alongside current stable in CI, and show a
      matching dynamic README shield sourced from public `main`. Rust 1.89.0
      passed a locked build and all 190 Rust tests on Apple Silicon macOS; see the
      [verification record](changes/declare-rust-msrv/verification.md).
      The baseline is not an exact development-toolchain pin. See the
      [MSRV support decision](changes/declare-rust-msrv/design.md#make-cargo-metadata-the-support-contract).
      Rust's broader motivation and where to explain it remain open.
9. **Agent interfaces.** Which purpose-built interfaces best support agents, and
   which should come first? Options include an MCP server (Model Context Protocol,
   a standard way for AI applications to use tools) and skills—reusable instructions
   that teach agents how to use Hydragen. The [AI support value](../FOUNDATIONS.md#guiding-values)
   sets the requirement; the specific interfaces remain open.
   - **CLI interaction decision:** Use cliclack for suitable interactive flows,
     starting with init, while retaining a complete flag-based path for scripts,
     CI, and agents. **Agreed input rule:** No input flags means guided init when
     interaction is available; any of `--name`, `--author`, `--description`, or
     explicit `--format` means flag-only init, with no questions to complete
     missing values. The author-contact extension also makes `--author-email`
     and `--author-url` input flags, requiring `--author`. Format alone therefore
     uses the directory-name default and omits author and description. Omitted
     format defaults to `layer.yaml` without
     counting as a supplied flag. Guided input asks Name, Author, unresolved
     Author email, unresolved Author URL, Description, then Layer manifest format,
     with extension-only labels (`yaml`, `yml`, `toml`, `json`, `jsonc`) and `yaml`
     initially selected. The prompt already identifies
     the choice as a format, so repeating `layer.` adds no useful distinction;
     generated filenames remain unchanged. See the
     [shorter-label decision](changes/shorten-init-format-labels/design.md).
     This keeps format choice within the existing complete, prompt-free
     automation route rather than mixing flags and questions. See the
     [format/input-route decision](changes/archive/2026-10-17-support-layer-manifest-formats/design.md#keep-format-selection-within-the-existing-input-route-policy),
     which supersedes the metadata-only flag list and three-question flow in the
     historical interaction decision. Its exact-filename selector labels are
     superseded by the shorter-label decision above.
     The explicit and automatic non-interactive policy still prevents prompts in
     unattended environments. Supplying name is optional: both routes use a
     validated directory-derived suggestion when available, with Enter accepting
     the displayed guided default. Without a suggestion, guided Name requires an
     answer without a default; flag-only input requires a valid `--name`.
     That override selects flag-only input and bypasses suggestion derivation.
     Author names and description retain their non-blank
     string rules, not the layer-name restrictions; author contacts use the
     shared schema's email and absolute-URI rules (a URL including a scheme such
     as `https:`). See the
     [shared name policy](changes/archive/2026-10-18-add-local-layer-dependencies/design.md#adopt-an-explicit-lowercase-name-policy-through-the-maintained-schema)
     and the historical
     [directory-name default decision](changes/archive/2026-10-16-add-interactive-init/design.md#default-name-to-the-current-directory).
     Historical context: the [separate-input-route decision](changes/archive/2026-10-16-add-interactive-init/design.md#separate-guided-and-flag-only-input),
     [mode-selection decision](changes/archive/2026-10-16-add-interactive-init/design.md#select-interactive-mode-conservatively),
     and [future-command convention](changes/archive/2026-10-16-add-interactive-init/design.md#keep-the-convention-reusable-without-adding-future-commands).
     This does not select an MCP server or skills as an agent-specific interface.
   - **Implemented short-flag increment:** Accept init spellings
     `-n`/`--name`, `-a`/`--author`, `-d`/`--description`, and `-f`/`--format`
     as the same input options, including flag-only execution and no discovery.
     Keep contact flags and `--non-interactive` long-only, and retain clap's
     help/version defaults without lowercase `-v`. This does not require a short
     form for every future option. See the
     [short-flag decisions](changes/archive/2026-12-04-add-init-short-flags/design.md#decisions).
   - **Implemented directory-suggestion refinement:** The
     reported `HT001` rejection is replaced by a conservative `ht001` suggestion;
     digits remain valid. Both input routes use the same transformed candidate
     when name is omitted. Uncertain conversion leaves guided Name required
     without a default and does not suppress bounded author preparation;
     flag-only input instead fails with specific `--name` recovery. Explicit
     input and schema validity remain unchanged. Limited Latin accent removal
     (`café` → `cafe`) supports composed/decomposed accent spellings using
     maintained Unicode composition data and original-character/attachment
     evidence, not blanket mark stripping, broader transliteration or unsupported
     remainder salvage. CLI-wide errors explain actual known causes and useful
     corrections without unrelated rule lists. See the
     [suggestion and diagnostic design](changes/suggest-safe-init-layer-names/design.md)
     and [verification evidence and limitations](changes/suggest-safe-init-layer-names/verification.md).
   - **Guided-author decision:** Prefer directly declared authors in the init
     directory's `package.json`, `Cargo.toml`, and `pyproject.toml`, followed by
     Git/account names and optional GitHub profile/organisation names through
     existing `gh` authentication. Group equal values into single choices with
     combined source hints. When names exist, show a single-choice selector with
     those names, Enter another
     author, and Skip. Skip omits author and moves to Description. With no names,
     or after choosing Enter another author, reuse one empty optional text prompt;
     an empty submission also omits author and moves to Description. GitHub lookup
     uses one selected host/account and bounded background preparation; it never starts
     login or requests permissions. GitHub-membership-only choices are never
     selected initially, but a project-declared organisation is eligible.
     All discovery is best effort and disabled entirely for flag-only execution;
     offline use remains supported. See the original
     [source order](changes/archive/2026-10-20-suggest-init-author/design.md#order-project-and-identity-sources),
     [project author discovery](changes/archive/2026-10-20-suggest-init-author/design.md#read-directly-declared-authors-from-project-files),
     [optional GitHub discovery](changes/archive/2026-10-20-suggest-init-author/design.md#add-optional-github-candidates-through-existing-gh-authentication),
     [early preparation and Author waiting](changes/archive/2026-10-20-suggest-init-author/design.md#prepare-author-choices-while-name-is-being-answered),
     [grouping](changes/archive/2026-10-20-suggest-init-author/design.md#group-equal-names-and-retain-their-sources),
      and [conditional author interaction](changes/archive/2026-10-20-suggest-init-author/design.md#show-a-selector-only-when-there-are-names-to-choose-from).
   - **Implemented contextual-ranking refinement:** Prefer explicit project
     attribution, then a known organisation corroborated by the repository's
     configured GitHub remote, then developer-wide identities and other memberships.
     Preserve the existing declared-author order, all alternatives, and actual
     contact associations. Membership alone remains ineligible as a default;
     corroborated repository context makes the matching organisation eligible.
     This is a relevance policy, not a claim that organisation-owned repositories
     usually credit organisations or that ownership proves authorship. See the
     [ranking decision](changes/archive/2026-11-30-prefer-contextual-init-authors/design.md#prefer-explicit-attribution-before-inferred-context),
     [bounded origin-only scope](changes/archive/2026-11-30-prefer-contextual-init-authors/design.md#corroborate-an-existing-organisation-using-a-local-origin-remote),
     and [primary-source evidence and limitations](changes/archive/2026-11-30-prefer-contextual-init-authors/research.md).
     Other remote conventions, non-member owner discovery, providers and configurable
     policies remain deferred. The ranking changes neither attribution semantics
     nor the selected group's contact order and provenance.
   - **Implemented guided contact decisions:** After a selected author, offer email
     then URL using only that equal-name group's source records; preserve all
     distinct associated contacts. Custom author input gets no inferred choices,
     contacts already supplied in shorthand bypass their prompts, and skipping
     Author bypasses both contact steps. Use public GitHub email only; OS contact
     stores and private email enumeration remain deferred. Contacts freeze with
     names under the existing preparation deadlines, without new per-step waits.
      Separate contact flags keep automation explicit and discovery-free. Preserve
      organisation lookup when public viewer email needs permissions not advertised
      by the existing token: omit that optional field without requesting permissions
      or retrying the query. See the
      [permission-safe discovery decision](changes/archive/2026-11-30-extend-init-author-details/design.md#extend-only-the-sources-already-used-by-author-discovery).
      This extends the earlier name-only Author flow. See the
     [interaction decision](changes/archive/2026-11-30-extend-init-author-details/design.md#collect-only-unresolved-fields-using-the-selected-name-groups-records),
     [source evidence](changes/archive/2026-11-30-extend-init-author-details/design.md#extend-only-the-sources-already-used-by-author-discovery),
     [privacy boundary](changes/archive/2026-11-30-extend-init-author-details/design.md#treat-contact-publication-as-an-explicit-choice),
     and [flag/output decision](changes/archive/2026-11-30-extend-init-author-details/design.md#keep-automation-explicit-and-generation-consistent-across-formats).
   - **Author presentation refinement:** Replace the previous emoji/icon slots
     with compact source summaries on every visible name, such as
     `(Git, GitHub, local account)`. Keep text and wrapping fixed while focus
     changes only selection styling; do not swap category descriptions for sources.
     Deduplicate source families rather than list every setting, file and login;
     retain full evidence internally and keep Enterprise hosts and organisation
     support distinct. Names and actions stay aligned, without guessing entity
     types, truncating hints or adding expansion input. This supersedes the earlier
     icon and exhaustive-picker-hint presentation, not discovery or author values.
     See the [summary decision](changes/archive/2026-11-30-simplify-author-choice-labels/design.md#separate-detailed-evidence-from-compact-display)
     and [stable-row decision](changes/archive/2026-11-30-simplify-author-choice-labels/design.md#keep-row-text-fixed-while-navigating).
     The same stable summaries apply to email and URL candidates, using only
     structured sources that supplied the contact, not every source of the name.
     See the [contact presentation reconciliation](changes/archive/2026-11-30-extend-init-author-details/design.md#collect-only-unresolved-fields-using-the-selected-name-groups-records).
    - **Historical initial add interaction decision:** Require source arguments
      without a guided flow. The implemented direct-answer collection decision in
      [question 14](#14-layer-questions-and-answers) adds eligible prompts for missing
      answers while keeping source arguments explicit. Defer registry-backed search,
     autocomplete, existence checking, and available-version selection until
     registry support exists. See the
      [command boundary](changes/archive/2026-10-18-add-local-layer-dependencies/design.md#separate-adding-a-relationship-from-preparing-its-content).
10. **Success criteria.** Which real projects and observations should we use to
    assess success? The assessment should cover:
    - Effort to adopt reuse compared with editing directly.
    - Clarity of source definitions, selected versions, ownership, and how a
      consumer changes or extends inherited content.
    - Work saved by shared improvements and effort spent returning to or switching
      between projects.
    - The usefulness of the workflows described in the AI support value.
    - **Partial resolution — CLI experience:** Review beauty, enjoyment,
      functionality, and ease of use as equally important goals across help,
      prompts, results, and errors. Audit the implemented CLI after establishing
      the principle, using captured output, behavioural tests, and actual terminal
      observation; distinguish evidence from design judgement and plan remediation
      for observed gaps. See the
      [CLI audit decision](changes/archive/2026-10-17-clarify-cli-experience-principles/design.md#audit-after-establishing-the-principle).
       This does not select real projects or settle the broader success criteria.
       The quiet-interaction refinement keeps generic instructions out of guided
       openings and offers concise help at the affected control or error instead.
       Init and add go directly from their operation introduction to the first prompt; safety
       warnings and useful local help remain. See the
       [shared interaction decision](changes/collect-direct-layer-answers/design.md#keep-the-question-experience-consistent-with-init).
      The [presentation increment](changes/archive/2026-10-17-improve-cli-presentation/design.md#decisions)
      applies this review to width-aware help, prompt-specific validation feedback,
      and safe recovery advice for occupied layer manifest paths without selecting a visual theme
      or minimum terminal width.
      The subsequent [visual-identity increment](changes/archive/2026-10-19-define-cli-visual-identity/design.md#decisions)
       originally implemented init's selected dense 16-by-8 braille motif, separate brand and
      operation text, and console-reviewed styling and spacing. Its broader header
      policy establishes multi-step guided or
      long-running foreground sessions once, rather than announcing one-shot
      actions. Use cliclack where interactive input or a guided process is useful,
      independently of the header decision—not as every command's renderer.
      See the [header policy](changes/archive/2026-10-19-define-cli-visual-identity/design.md#use-the-full-header-to-establish-a-session-not-announce-every-invocation)
       and [cliclack decision](changes/archive/2026-10-19-define-cli-visual-identity/design.md#use-cliclack-for-suitable-guided-interactions).
       **Superseding introduction decision:** Remove logo and product/version
       banners from every command. Guided work uses one concise operation
       sentence instead; ordinary one-shot results and explicit help/version
       remain unchanged. See the
       [operation-introduction decision](changes/collect-direct-layer-answers/design.md#introduce-the-operation-without-branding).
      The [status decision](changes/archive/2026-10-19-define-cli-visual-identity/design.md#share-status-styling-without-coupling-it-to-prompts-or-the-header)
      selects consistent green-check success, yellow-triangle warning, and
      red-cross error feedback, including compact flag-only terminal output.
      [Rejected input and cancellation](changes/archive/2026-10-19-define-cli-visual-identity/design.md#use-red-for-rejected-input-and-cancellation)
      also use red, with rejected input sharing the red-cross error pairing rather
      than a recoloured warning triangle. Placement, wording, and behaviour
      distinguish editable input errors, deliberate stops, and operational failures.
      The [completion decision](changes/archive/2026-10-19-define-cli-visual-identity/design.md#report-init-completion-once-naming-the-layer-manifest-rather-than-its-directory)
      selects a single success naming the layer manifest filename; guided feedback
      uses stderr without a duplicate stdout result, while flag-only results use stdout.
      [Occupied-entry refusals](changes/archive/2026-10-19-define-cli-visual-identity/design.md#name-current-directory-collisions-without-repeating-the-absolute-path)
      identify the existing layer manifest and its filename, with one sentence
      explaining that init creates rather than overwrites it. They do not append
      generic recovery advice, assume valid contents, or shorten unrelated paths.
      These revise the earlier contracts through the change's delta
      specifications and aligned project guidance. The
      [increment policy](changes/archive/2026-10-19-define-cli-visual-identity/design.md#use-a-conservative-presentation-policy-for-this-increment)
      keeps CI and mixed redirected execution plain, honours explicit colour
      disables over force, and uses text-only openings when the motif cannot fit
      or the terminal is basic. Broader font detection and future-command display
      policy remain outside this increment.
      The [name and icon](../docs/brand.md) express the
      generative layer model, simplicity, connected dependencies, and visibility
      into the result; see the
      [identity decision](changes/archive/2026-10-19-define-cli-visual-identity/design.md#preserve-the-meaning-of-the-name-and-icon).
    - **Help-presentation decision:** Eligible terminal help uses the same
      restrained hierarchy as guided prompts: accented headings, bold syntax,
      and dimmed secondary annotations, with complete readable plain fallbacks.
      This replaces the previous always-plain-help policy; version output,
      diagnostic classification, automation gates, and syntax-first handling remain
      unchanged. Application-owned parser summaries now use command rather than
      subcommand, without rewriting opaque fallback details. See the
      [help presentation design](changes/improve-help-presentation/design.md#use-a-restrained-hierarchy-drawn-from-the-existing-prompt-style)
       and [diagnostic isolation](changes/improve-help-presentation/design.md#keep-claps-command-definition-authoritative-and-diagnostic-evidence-plain).
      The selected content refinement keeps a broader development-system
      description at the start of root help and adds a repository documentation
      footer to root/init/add help, without moving essential guidance online. See
      the [introduction and documentation decision](changes/improve-help-presentation/design.md#keep-an-accurate-introduction-and-put-full-documentation-after-command-help).
      Command summaries lead with the user's action, with concise local
      explanations of their target and actual effect; a standing authoring rule
      in `AGENTS.md` applies this clarity standard to future commands, including
      accurate implications about repeatability, item counts and omitted
      arguments. See the
      [command explanation decision](changes/improve-help-presentation/design.md#explain-the-users-action-before-constraints-or-implementation-detail)
      and [authoring guidance](changes/improve-help-presentation/design.md#make-clear-command-explanations-a-standing-authoring-rule).
      Root help also signals command-specific input with `[ARGS]` and a
      concise help hint while retaining precise native per-command usage and
      unchanged operational argument parsing. See the
      [root usage decision](changes/improve-help-presentation/design.md#make-command-specific-input-discoverable-from-root-usage).
      The selected help interface removes the redundant `help` subcommand,
      retaining `-h` / `--help` at each command level without a hidden alias.
      This deliberately breaks the old help-command forms; shared usage-error
      handling remains. See the
      [help interface decision](changes/improve-help-presentation/design.md#offer-help-through-flags-without-a-separate-help-command).
      Option descriptions follow the same clarity standard, with contextual help
      labels that name the relevant command explicitly and locally available
      input/default requirements. See the
      [option explanation decision](changes/improve-help-presentation/design.md#explain-options-by-their-effect-and-accepted-input).
      **Agreed cross-output refinement:** Use one opening blank line per
      all-terminal, CI-disabled invocation across every command and outcome,
      independent of colour; leave captured output unchanged. Share displayed
      usage and neutral syntax styling between help and parser errors, including
      root `[ARGS]`, while preserving canonical parsing/context evidence.
      This supersedes compact-output no-gap and help-only syntax exceptions.
      See the [spacing decision](changes/improve-help-presentation/design.md#begin-terminal-output-consistently-across-commands-and-outcomes)
      and [shared syntax decision](changes/improve-help-presentation/design.md#reuse-trusted-usage-syntax-across-help-and-diagnostics).
      This refinement is implemented and verified; the linked verification
      record distinguishes its current results from initial-implementation evidence.
      The initial help implementation and terminal review are complete; see the
      [verification record](changes/improve-help-presentation/verification.md)
      for evidence and unverified environments. This increment does not settle
      broader success criteria.
      **Implemented command-help clarity refinement:** Keep the concise root overview,
      simplify init/add/remove help around the developer's task, and separate
      distinct ideas with paragraphs or aligned lists. Essential invocation rules
      stay local; reference-level detail and generic caveats do not need to remain
      in terminal help. Shared composition and maintained authoring guidance apply
      the same standard to future commands. A shared voice guide requires direct,
      natural wording across prompts, progress, results, and diagnostics, with
      editorial review and targeted fixes to existing text, not an AI detector or
      blanket rewrite. This refines earlier help-content preservation without
      changing command behaviour or diagnostic authority. See the
      [content and layout decisions](changes/archive/2026-12-30-clarify-command-help/design.md#decisions)
      and [verification evidence and limits](changes/archive/2026-12-30-clarify-command-help/verification.md).
    - **Dependency feedback decision:** Use a compact result naming the destination
      layer and separate counted `Added` and `Already present` name lists. Group
      independent errors cleanly in source order with actionable details and a
      plain-output equivalent. Review both terminal and captured output. See the
      [feedback decision](changes/archive/2026-10-18-add-local-layer-dependencies/design.md#report-actual-additions-and-pre-existing-dependencies-separately).
      The [single-result refinement](changes/archive/2026-10-19-compact-single-add-results/design.md#select-the-layout-from-verified-outcomes)
      uses one sentence for one effective requested dependency after deduplication,
      naming both layers and explicitly identifying no changes when already present.
      Multiple and mixed results retain the counted groups; operation and styling
      rules are unchanged.
      The [informational-status refinement](changes/archive/2026-10-19-add-info-status-style/design.md#classify-the-complete-verified-add-outcome)
      uses shared blue info styling for all no-change add results, while actual
      additions retain green success styling. Neutral feedback remains successful
      stdout output; plain text, grouping and operational behaviour are unchanged.
      The **implemented answer-summary refinement** removes the separate counted
      `Answers saved` block. Added results keep their dependency summary;
      answer-only updates use one sentence naming only layers receiving new
       answers, in request order, using “to” before the destination layer name.
       Guided/unguided streams, persistence and
      no-op/formatting distinctions remain unchanged.
      See the [completion decision](changes/simplify-add-answer-summary/design.md#report-the-operations-result-not-a-second-answer-inventory)
       and [answer-only decision](changes/simplify-add-answer-summary/design.md#make-answer-only-success-one-sentence-for-any-batch-size).
      **Implemented list-presentation follow-up:** Choose
      inline or vertical layout for readability before applying punctuation.
      Short inline enumerations use `and` and an Oxford comma for three or more
      items; alternatives retain `or`. Vertical result groups, source-grouped
      failures, and native selector options remain vertical. Apply this as a
      standing rule across current and future commands, superseding comma-only
      answer and author/contact source summaries without changing their other
      contracts. See the
      [layout decision](changes/archive/2026-12-29-improve-cli-inline-lists/design.md#choose-the-layout-before-choosing-separators)
      and [grammar decision](changes/archive/2026-12-29-improve-cli-inline-lists/design.md#use-english-conjunctions-and-oxford-commas).
      The [verification record](changes/archive/2026-12-29-improve-cli-inline-lists/verification.md)
      records the passing serial suite, terminal review, and lint/platform limits.
    - **Approved usage-error follow-up:** Root and subcommand parser failures use
      the shared compact red-cross error style in eligible terminals and meaningful
      plain output otherwise, under the existing colour controls. Explicit help
      and version remain plain and successful; usage failures retain clap's stderr
      and nonzero exit status, useful diagnostic context, and concise recovery
      guidance. One shared body orders the problem, optional context/correction,
      usage with an optional example, then command-specific help; review errors as
      a family rather than approving different templates through isolated
      snapshots. See the [shared body decision](changes/archive/2026-10-19-unify-cli-usage-errors/design.md#render-one-familiar-optional-block-grammar).
      The [missing-current-layer refinement](changes/archive/2026-10-19-unify-cli-usage-errors/design.md#explain-a-missing-current-layer-without-a-batch-wrapper)
      reports that prerequisite directly with recovery and no-change information,
      omitting the invocation path and batch wrapper while preserving useful
      paths and source groups for other operational failures.
      All parsing outcomes precede layer discovery, schema preparation, prompts,
      or writes. This supersedes only the earlier plain-usage-error exception,
      not the input, session-header, help/version, or stream policies. See the
      [shared presentation decision](changes/archive/2026-10-19-unify-cli-usage-errors/design.md#apply-existing-visual-and-security-rules-at-shared-boundaries),
      [syntax-first decision](changes/archive/2026-10-19-unify-cli-usage-errors/design.md#keep-error-priority-independent-of-layer-state),
      and [policy-history boundary](changes/archive/2026-10-19-unify-cli-usage-errors/design.md#record-the-policy-without-rewriting-historical-decisions).
    - **CLI-wide diagnostic follow-up:** Extend shared composition beyond parser
      failures to all current errors: direct single problems, ordered source groups
      for multiple failures, useful path context and cause-specific recovery, and
      truthful creation/replacement/reporting state. Guided rejection and
      cancellation retain their interaction variants. The maintained reference and
      new-error checklist require family-wide tests and wording review without
      changing operation or safety rules. See the
      [shared composition decision](changes/archive/2026-10-19-unify-cli-diagnostics/design.md#compose-structured-facts-once-at-the-cli-boundary)
       and [new-error contract](changes/archive/2026-10-19-unify-cli-diagnostics/design.md#make-new-errors-join-the-same-contract).
    - **Implemented diagnostic hierarchy refinement:**
      Application-owned context, choice, recovery and source-role labels share
      help's neutral bold-cyan palette; escaped values and ordinary prose remain
      normal. Explicit related rows/blocks govern spacing, and structured roles
      must survive actual error and warning delivery. Compact result section
      headings share the palette with dim counts; native controls and opaque
      payloads retain their own boundaries. The audit and regression guard must
      cover all production families, not just the reported answer-group error.
      See the [shared label decision](changes/unify-diagnostic-context-presentation/design.md#2-share-one-authored-label-palette-not-one-layout-for-every-output)
      and [audit closure contract](changes/unify-diagnostic-context-presentation/design.md#7-require-a-closed-audit-disposition-and-a-durable-regression-guard).
       Stable and Rust 1.89.0 full suites each passed 1,017 tests with one existing
       ignored test; see the [verification and limitations](changes/unify-diagnostic-context-presentation/verification.md).
    - **Implemented diagnostic clarity and wrapping increment:** Keep a single
      failed action and concise known reason in one logical severity headline;
      preserve independent batch groups and neutral supporting details. Recovery
      gives a concrete next action in plain language; unknown removal points to
      `dependencies` in the actual selected layer manifest filename. Compact
      authored prose uses width-aware hanging layout, with explicit prose/literal
      boundaries and opaque defaults, preserving literal values and semantic
      breaks. Canonical `.body()`/Display stays unwrapped; actual rendering
      retains headline/body roles and uses help's cap/fallback independently of
      colour. See the [decisions and finite adoption inventory](changes/clarify-and-wrap-diagnostics/design.md#decisions).
      Stable and Rust 1.89.0 suites each passed 1,128 tests with one existing
      ignored test; all 72 standalone smoke cases passed. See the
      [verification record](changes/clarify-and-wrap-diagnostics/verification.md).
      This diagnostic increment does not change matching, operation policy,
      native controls, path defaults, streams, exits or write/delivery guarantees,
      or rewrite earlier verification. The separately approved
      [reference-first removal result](changes/show-removal-references/design.md)
      adds optional selected-local display lookup without changing selection
      or cleanup prerequisites.
    - **Approved review reporting clarification:** Completion write/flush errors
      returned by the established fallible path remain fatal and retain the actual
      created, updated or unchanged state. Warning/error diagnostic delivery stays
      best effort; a warning delivery failure does not change completed-write
      status. Successful output calls do not guarantee receipt, and this increment
      adds no descriptor checks, terminal reopening or rollback. Library Display
      and contextual CLI composition remain distinct audiences rather than a
      wording-deduplication target. See the [reporting boundary](changes/amend-local-add-review-findings/design.md#bound-completion-reporting-without-changing-diagnostic-delivery)
      and [diagnostic-audience rationale](changes/amend-local-add-review-findings/design.md#correct-diagnostic-facts-without-changing-audiences-or-api-shapes).
11. **Performance targets.** What response times and resource limits should startup
     and common operations meet, and for what project sizes?
    - **Responsiveness decision:** Prepare safe, likely later-step information
      during earlier input rather than moving optional delays to startup. Limit
      background lifetime/resources separately from the short wait starting when
      results are needed, with meaningful progress, cancellation, stable choices,
      and cleanup. The init increment uses a 15-second preparation lifetime and
      at most 1,500 ms additional Author wait; these are scoped values, not global
      targets for all commands. See the
      [preparation decision](changes/archive/2026-10-20-suggest-init-author/design.md#prepare-author-choices-while-name-is-being-answered)
      and the existing [DX/performance values](../FOUNDATIONS.md#guiding-values).
      Broader command targets and project-size benchmarks remain open.
12. **Patch structure.** What internal structure should `.patch` files use to
    describe modifications to inherited files? The filename suffix does not select
    an existing patch format. See [Patch](../GLOSSARY.md#patch) for the agreed meaning.
13. **Project licensing.** Which license should govern Hydragen before the
    repository becomes public, and does using the CLI constrain a layer's license?
    - **Project-license decision:** Adopt `GPL-3.0-or-later`
      for Hydragen-owned project content, naming Leyton Blackler in the project
      notice and preserving third-party terms. Using Hydragen does not, by itself,
      impose the GPL on independently authored projects or layers. Confirm
      licensing authority and third-party compatibility before applying the grant;
      the [prerequisite review](changes/archive/2026-10-18-add-project-license/licensing-review.md)
      records that check. Publication remains a separate action. See the
      [licensing decisions](changes/archive/2026-10-18-add-project-license/design.md#decisions).
      Broader license policy or enforcement for layer dependencies is not settled
      by this project-license choice.
<a id="14-layer-questions-and-answers"></a>

14. **Layer questions and answers.** What structure defines a layer's questions,
    and where and how does a consumer record its answers? When dependencies are
    applied, how are questions aggregated across direct and transitive dependencies,
    identified without collisions, and presented? How do validation, defaults,
    changed answers, and questions added or removed by updates interact with
    contributions?
    - **Agreed direction:** A layer defines questions for supported variation;
      answers are application inputs persisted by the consumer, distinct from
      contributions beyond the configured result. See the
      [bounded decision](changes/clarify-reuse-boundaries/design.md#record-the-relationship-not-the-format).
      That decision established the relationship without selecting an answer
      format, template engine, CLI command, or traversal policy. The bounded
      collection decision below now resolves the initial storage and input subset,
      not dependency application.
    - **Implemented bounded collection decision:** Source layer manifests declare
      per-answer Draft 2020-12 JSON Schemas in `questions`, with only the aliases
      `prompt` → `title` and `choices` → `enum`. Consumer layer manifests persist
      `answers` grouped by verified dependency name and exact question identifier.
      `add` still requires explicit local sources; it collects only their missing
      direct answers through eligible native terminal prompts or a distinct,
      strictly validated, prompt-free `--answers <VALUE>` route accepting inline
      JSON objects or native file paths. Questions are required by default, with
      question-root `optional: true` allowing omission. Required empty strings
      fail on every route; skips save no answer and may be offered again on
      explicit re-add. See the
      [presence decision](changes/collect-direct-layer-answers/design.md#make-required-answers-non-empty-and-optional-omission-explicit).
      It reuses valid saved values and saves new answers and references together
      without applying content. This makes supported variation recordable now
      while preserving the
      distinction from contributions and deferring application semantics. See the
      [schema and alias decision](changes/collect-direct-layer-answers/design.md#use-standard-per-answer-schemas-with-two-optional-aliases),
      [direct-source boundary](changes/collect-direct-layer-answers/design.md#verify-and-freeze-the-full-batch-before-collecting),
      and [combined persistence decision](changes/collect-direct-layer-answers/design.md#insert-references-and-arbitrary-answer-values-in-one-atomic-update).
      Transitive aggregation, application/rendering, automatic
      defaults, changed answers/reset, question changes on updates and migrations,
      and secret handling remain future design work.
    - **Proposed single-layer answer shorthand:** When one verified, deduplicated
      layer is explicitly requested, accept its direct question/value object
      alongside grouped input, for both inline JSON and answer files. The proposal
      predates declaration-derived answer keys: its name-keyed examples need
      reconciliation with the answer-key decision below before implementation.
      Its grouped-versus-unwrapped precedence remains part of that separate design;
      this merge does not introduce shorthand at runtime.
      This follow-up is separate from help presentation and is not implemented.
      See the [request-count decision](changes/allow-unwrapped-single-layer-answers/design.md#count-effective-explicit-requests-after-verification)
      and [unambiguous layout rule](changes/allow-unwrapped-single-layer-answers/design.md#preserve-grouped-input-precedence-without-validation-retries).
    - **Implemented answer-removal boundary:** Explicit removal
      of a direct dependency deletes its complete saved answer group atomically
      with its declaration. Re-adding does not recover those answers. Unrelated
      groups are preserved; this is not an orphan-answer sweep or a general
      answer-reset command. See the
      [removal cleanup decision](changes/remove-layer-dependencies/design.md#delete-declarations-and-complete-answer-groups-in-one-plan).
    - **Implemented answer-key decision:** Derive local answer keys from exact
      stored paths and published keys from versionless names, including scopes.
      Require saved groups to associate with declarations and reject duplicate
      derived keys through offline document-local checks. Use the same keys on
      all answer routes, preserving the original stored key on alias re-add.
      This supersedes the implemented local-name-keyed storage direction above;
      published upgrades still need their own answer-compatibility policy.
      This is a breaking change requiring manual outer-key conversion in saved
      and supplied maps, without automatic migration, fallback, merging, or
      discarding values. A legacy local name that matches a published declaration
      associates with that published dependency; its earlier intent cannot be
      detected from the document. Extra saved question IDs within associated
      groups remain preserved unless their dependency is explicitly removed.
      Both the prerequisite and removal are verified as separate changes in the
      same branch, for one PR. See the
      [answer-key design](changes/associate-answers-with-dependency-references/design.md)
      and [compatibility decision](changes/associate-answers-with-dependency-references/design.md#make-compatibility-explicit-rather-than-guessing-migration),
      with [verification evidence and limits](changes/associate-answers-with-dependency-references/verification.md).

<a id="15-layer-and-hydragen-version-compatibility"></a>

15. **Layer and Hydragen version compatibility.** How does a layer declare the
    CLI versions it supports, and how does Hydragen preserve meaningful version
    promises without obstructing initial development?
    - **Implemented declaration:** Require `hydragen` on
      every layer manifest; init generates it without another prompt or flag.
      Development/prerelease builds default to an exact requirement; stable
      builds default from the running release to the next major, exclusive.
      Missing, invalid, or unmet requirements fail before questions or writes,
      without force/ignore routes. Existing development layers need explicit
      author review, not automatic repair. See the
      [declaration and init decisions](changes/establish-layer-compatibility/design.md#require-one-support-declaration-rather-than-several-kinds-of-version)
       and [enforcement decision](changes/establish-layer-compatibility/design.md#gate-interpretation-before-compiling-source-questions).
       The user-selected key distinguishes supported CLI versions from
       compatibility between layers; the former `compatibility` key is not an
       alias. See the [naming decision](changes/establish-layer-compatibility/design.md#require-one-support-declaration-rather-than-several-kinds-of-version).
    - **Agreed release policy:** Versions below final 1.0.0 carry no historical
      preservation or migration obligation. Stable patch/minor releases preserve
      supported contracts; reviewed breaking changes require a major.
      **Superseding simplification:** No per-increment compatibility assessments,
      mandatory version bumps, or historical-release evaluator during development.
      The top-level `changes/` ledger is retired; older branches must drop obsolete
      assessments when brought up to date. No permanent CI guard is added for this
      transition. This does not retire `openspec/changes/`.
      Keep current correctness/safety tests and runtime declaration enforcement.
      This replaces the earlier requirement to build stable-baseline machinery
      now and activate it automatically. See the
      [simplification decision](changes/simplify-development-versioning/design.md)
      and [current policy](../docs/versioning.md).

<a id="stable-release-safeguards"></a>

16. **Stable release safeguards (pending before final 1.0.0).** How will Hydragen
    test its supported public contracts and build, approve, tag, and publish
    releases without accidentally breaking stable patch/minor compatibility?
     - Establish appropriate compatibility tests and release safeguards before
       publishing final 1.0.0. Decide how to retain trustworthy expectations,
       associate checked source with the published artifact, and prevent publishing
        without required checks. Development-release publishing will use the
        manually triggered, approval-gated workflow in the
        [distribution decision](changes/distribute-hydragen-cli/design.md).
        Stable compatibility tests and final-1.0 safeguards remain open; reusing
        the retired evaluator or JSON ledger is not a requirement.
     - Current CI tests current behaviour. It is not a stable compatibility
       baseline or release-readiness gate.
       See the [scope and deferred work](changes/simplify-development-versioning/design.md).

17. **Layer support badges.** How can public and private layer repositories show
    useful Hydragen branding and keep declared support visible without publishing
    private source?
    - **Agreed direction, application incomplete:** Use the unchanged supplied
      molecule icon, native Shields text, and complete `hydragen` declaration.
      Support all five native styles, approved dark palette/native-social
      exception, and explicit uppercasing/contrast caveats. Leyton Blackler approved
      narrow badge-artwork display/redistribution permission; software licensing
      and operational layer compatibility remain unchanged. See the
      [final design](changes/add-layer-support-badges/design.md#decisions).
    - **Delivery and CI:** Public YAML/YML/TOML/JSON use dynamic source URLs;
      private/public-JSONC use stored-text Shields URLs. Disclosure of requirement,
      icon, and style to Shields is accepted, not private source or credentials.
      Stored-text setup adds local refresh and read-only PR consistency checking
      so the declaration and README can land together. No generated SVG, renderer,
      automatic writer, or bot commit is selected. See the
      [delivery decision](changes/add-layer-support-badges/design.md#choose-delivery-by-positive-visibility-evidence-and-format)
      and [CI decision](changes/add-layer-support-badges/design.md#install-only-a-pinned-read-only-consistency-workflow).
    - **CLI and consent:** Share eligible GitHub.com root installation between
      guided init and `hydragen repo install badge [--require-check]`; add separate
      `repo refresh badge` and `repo check badge` tasks, not `--refresh-only`.
      Omission never removes enforcement; complete repeats stay quiet.
      Guided badge consent is default No after Description/before format;
      flag-only init remains unchanged. See the
      [task/flag decision](changes/add-layer-support-badges/design.md#use-commands-for-tasks-and-an-additive-flag-for-enforcement).
    - **README recovery:** Respect `.github/`, root, then `docs/` locations and
      existing Markdown/HTML presentation. Use explicit safe insertion retry or
      a post-write copy/edit/check handoff, not ambiguity menus. Non-detection
      warns and permits continuation, but CI still fails until corrected. See the
      [handoff decision](changes/add-layer-support-badges/design.md#make-manual-insertion-a-post-write-non-blocking-handoff).
    - **Optional remote enforcement:** Separate explicit consent may add a narrow
      default-branch required-check ruleset with no bypass or unrelated protections
      and a branch-creation exemption. No prior successful run or second PR is
      mandatory; distinguish configured from execution-verified state. Existing
      authentication/authority must suffice. No Git commits/pushes, login,
      permission expansion, or implicit settings changes are authorised. See the
      [enforcement decision](changes/add-layer-support-badges/design.md#make-github-enforcement-an-explicit-additive-phase).
    - **Scope/readiness:** Pins update manually; updater setup, upgrade offers,
      and latest-version discovery are deferred. Application must establish
      published recipe/tool references, concrete limits, and integration evidence;
      no publication is incidental. The
      [decision tree](changes/add-layer-support-badges/decision-tree.md) and
      [research limits](changes/add-layer-support-badges/research.md) preserve the
       interview outcome without claiming implementation is complete.
      Local offline refresh/check are implemented. Installation frontends are
      implemented and locally verified; production installation remains closed
      on missing genuine published tooling and a public tagged workflow identity.
      Private/public rendering, production CI, and required-rule acceptance are
      not established. See the [current guide](../docs/badges.md) and
       [distribution readiness record](changes/add-layer-support-badges/distribution-readiness.md).
     - **Agreed next increment — working distribution:** Ship an installable
       Cargo package and a publicly tagged reusable badge-check workflow; verify
       a real caller pinned to its full SHA. Investigation belongs inside that
        implementation, not a separate audit. Publication and hosted test writes
        need explicit approval; badge activation and required-rule verification
        remain separate. First and later releases will use the same manually
        triggered, approval-gated publisher, not a manual bootstrap release. See the
       [distribution decision](changes/distribute-hydragen-cli/design.md).
