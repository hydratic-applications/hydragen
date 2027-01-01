# Research evidence and limits

Primary-source review and read-only endpoint observations from 2026-12-29 to
2026-12-30 informed the final design. These are dated feasibility observations,
not completed implementation tests, a guarantee of future service behaviour, or
authority to modify a repository. Future application must test maintained fixtures
and authorised integration environments separately.

## Shields delivery

- Native dynamic
  [YAML](https://shields.io/badges/dynamic-yaml-badge),
  [TOML](https://shields.io/badges/dynamic-toml-badge), and
  [JSON](https://shields.io/badges/dynamic-json-badge) routes support field
  extraction. Live requests against public Shields YAML, Hydragen Cargo TOML,
  and badge-maker package JSON returned the selected data. These checks do not
  establish complete parity with all Hydragen-accepted document syntax.
- Native dynamic JSON rejected public VS Code JSONC examples with comments,
  returning an `unparseable json response` image despite HTTP 200.
  The inspected [JSON parser](https://github.com/badges/shields/blob/b99489bee54bbed4f97141db8d7d0809f0509eef/core/base-service/json.js)
  uses `JSON.parse`. General JSONC therefore uses the stored-text method; a
  strict-JSON-compatible `.jsonc` file is not evidence of JSONC syntax support.
- The live [`static/v1` query endpoint](https://img.shields.io/static/v1?label=Hydragen&message=%3E%3D1.2.3%20%3C2.0.0&color=20262e&labelColor=20262e)
  accepted `>=1.2.3 <2.0.0`; `%2B` preserved `+build.7`; three encoded spaces
  remained in SVG title/text/accessibility output. These isolated parser examples
  omit the logo for readability; production snippets include the exact icon.
  Text preservation does not prove identical visual whitespace rendering.
- Both `color=20262e` and `labelColor=20262e` are necessary for the intended
  two-sided dark palette; the former alone left the label background `#555`.
- Live native-style requests embedded the exact supplied SVG in all five styles.
  The inspected [renderer](https://github.com/badges/shields/blob/b99489bee54bbed4f97141db8d7d0809f0509eef/badge-maker/lib/badge-renderers.js)
  uppercases both fields for `for-the-badge`; static endpoint checks confirmed
  `rc.1+build.7` becoming `RC.1+BUILD.7`. Native social uses light backgrounds
  instead of the requested dark palette. Approximate solid-colour contrast was
  white/dark 15.24:1, cyan/dark 7.61:1, and cyan/social-light 1.95:1; gradients,
  actual small-size readability, and accessibility still require review.
- [Shields static-badge documentation](https://shields.io/badges/static-badge)
  and source remain references, not a requirement to add a badge server or local
  renderer. Earlier renderer/package research is no longer an implementation
  dependency under the approved URL-only design.

## Source reporting and Cargo distribution

Repository inspection found shared all-format decoding, maintained schema
validation, and ordered declaration semantics. Existing operational loading checks
the running version before full interpretation. Refresh/check must factor a
content-reporting path rather than use that loader unchanged or copy grammars.

[Cargo install](https://doc.rust-lang.org/cargo/commands/cargo-install.html)
installs a published package by compiling it; it does not commit a binary into a
consumer repository. The user accepted this for CI. Fix the package, registry,
and exact version in trusted recipe code, not PR data; no local `--path` build.

Cargo's command-specific documentation states registry `cargo install` ignores
project-local configuration and begins at `CARGO_HOME`. Do not claim otherwise.
Still control trusted home/config/environment and compiler wrappers. Separately,
[Rustup overrides](https://rust-lang.github.io/rustup/overrides.html) can be
directory/toolchain driven, so install from a trusted context outside the PR tree
with a selected toolchain. Dependencies/build scripts remain supply-chain inputs,
not sandboxed just because the PR's scripts are avoided.

The Cargo install page's lockfile sections contain potentially differing wording;
verify the selected Cargo release and packaged lockfile before promising stronger
reproducibility from `--locked`.

At research time the public
[Hydragen releases API](https://api.github.com/repos/hydratic-applications/hydragen/releases)
returned an empty list and the queried public
[crate endpoint](https://crates.io/api/v1/crates/hydragen) returned 404.
This is not proof that no private distribution exists or permission to publish.
The exact public recipe/tool references remain shipping evidence to establish.

## GitHub discovery and README location

- [Repository metadata](https://docs.github.com/en/rest/repos/repos#get-a-repository)
  supplies visibility and default-branch evidence. Origin transport/authentication
  success is not public visibility, and an error is not privacy evidence.
- [GitHub CLI API](https://cli.github.com/manual/gh_api) supports explicit
  host/repository calls using existing credentials. Do not initiate login,
  broaden scopes, or transfer credentials across arbitrary hosts/redirects.
- [README documentation](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes)
  states `.github`, root, then `docs` precedence. GitHub-renderable extensions
  are not automatically safe Hydragen editing formats; define/test the maintained
  supported subset and preserve unsupported existing content.

## Read-only reusable CI

- Public reusable workflows can be called by public/private repositories subject
  to Actions policies. Full SHA is the safest reference. Caller GitHub context and
  token permissions apply; a called workflow cannot elevate its caller.
  See [reusing workflows](https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows)
  and [reference](https://docs.github.com/en/actions/reference/workflows-and-actions/reusing-workflow-configurations).
- Use ordinary
  [`pull_request`](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#pull_request),
  not `pull_request_target`. Fork PRs normally get read-only tokens/no secrets;
  explicit caller permissions remain necessary because repository settings and
  same-repository PRs differ. Do not inherit secrets.
- [Checkout](https://github.com/actions/checkout#recommended-permissions)
  recommends `contents: read`; a local check needs no checks/PR write API. Disable
  persisted checkout credentials. GitHub records job status without a checker
  token posting a status itself.
- The PR event normally checks the proposed merge ref. A newly added workflow can
  run from that PR: [workflow loading](https://docs.github.com/en/actions/concepts/workflows-and-actions/workflows#workflow-triggers)
  uses files in the associated SHA/ref. Merge conflicts, fork approval, and Actions
  allowlists can prevent execution. Manual dispatch has its own default-branch
  prerequisite; do not generalise it to PRs.
- [Required-check troubleshooting](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks)
  warns that workflow path/branch skips can leave required checks Pending.
  Job-level `if` skips can report success; that is not actual validation.
  [Merge queues](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#merge_group)
  need `merge_group`; PR/push alone is insufficient.
- Event branch filters do not accept live expressions. Runtime
  [context availability](https://docs.github.com/en/actions/reference/workflows-and-actions/contexts#context-availability)
  can support dynamic default-branch selection; a template `$default-branch`
  placeholder is not a live variable in installed YAML.
- Dependabot can update reusable-workflow SHA pins associated with version tags.
  That research does not put updater configuration or upgrade tooling in scope;
  the user explicitly deferred it.

## Required-check enforcement

- Committing a ruleset JSON file does not activate it:
  [ruleset import/management](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/managing-rulesets-for-a-repository)
  includes an explicit server-side operation.
- [Rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets)
  layer with other rules/branch protection. Availability varies by visibility and
  plan; do not promise private Free-plan support or authority from authentication.
- The [create API](https://docs.github.com/en/rest/repos/rules#create-a-repository-ruleset)
  supports branch target, active enforcement, `~DEFAULT_BRANCH`,
  `required_status_checks`, context/app identity, explicit strict-up-to-date policy,
  and `do_not_enforce_on_create`. Mutation needs appropriate Administration write
  authority and existing platform access. Add only the agreed narrow check.
- [Check naming](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/troubleshooting-rules#troubleshooting-required-status-checks)
  is caller job name plus reusable job name, not workflow display name.
  Requirements do not uniquely bind workflow/matrix/event identity.
- A read of `https://api.github.com/apps/github-actions` returned HTTP 200,
  app ID `15368`, slug `github-actions`, owner `github`. This is a dated
  GitHub.com observation, not a cross-host hardcoded identity contract.
  [Get an app](https://docs.github.com/rest/apps/apps#get-an-app) permits public
  metadata reads without special fine-grained permissions. Resolve/validate
  identity independently; app, installation, and bot user IDs are different.
- Documentation mentions checks succeeding within seven days, while the API
  accepts explicit context strings and documents no prior-run field. Do not
  assert that the seven-day wording is UI-only or that unobserved configuration
  universally succeeds. The approved product policy is to **attempt immediately
  under consent**, not require prior success; actual API refusal remains visible.
  Real authorised testing is still required. Manual dispatch is not proof that
  a required PR check will be satisfied.
- Empty/unborn repositories have additional bootstrap constraints; the approved
  creation exception addresses this new rule only, not all existing policy.
  Readback proves configured state, not future execution or a no-lockout guarantee.

## Clipboard handoff

macOS `pbcopy`, Windows [clip](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/clip),
and Linux clipboard mechanisms are session-specific. Interactive terminals/SSH
do not prove desktop clipboard access. Linux
[wl-copy](https://github.com/bugaevc/wl-clipboard) and libraries can require ongoing
ownership/process lifetime; compositor/helper failures must be bounded.
Offer selectable text on failure and do not introduce an implicit OSC 52 fallback.

Structural Markdown parsing does not automatically parse embedded HTML attributes.
Review/test both recognised syntaxes, ignore code/comments, and preserve manual
edits. Verification is local linked-badge detection, not proof of Shields/GitHub
rendering. The no-block warning/continuation policy is a product decision,
not a claim that every hand-edited document can be recognised.
