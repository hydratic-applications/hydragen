# Hydragen foundations

This document records the problem Hydragen exists to solve and the principles
that guide it. It is an evolving foundation, not a complete specification.

## What Hydragen is

Hydragen is a development system for building distinct projects from shared code,
configuration, and project files, without maintaining the same content separately
in every repository. It aims to make reuse fast and as natural as editing directly,
saving time and mental effort. Projects take only what they need and keep their
own choices, with clear dependency sources, versions, and contributions as they
adopt improvements. AI support is native and optional.

Its intended first interface is the [Hydragen CLI](GLOSSARY.md#hydragen-cli), a
command-line tool run from a terminal and written in Rust.

Hydragen-owned code and project material are licensed under GNU GPL version 3 or
later (`GPL-3.0-or-later`); see the [project notice](README.md#license) and
[license text](LICENSE). This allows commercial use while requiring covered
distributions to meet the GPL's source-sharing and licensing conditions. Using
Hydragen does not, by itself, require independently authored projects or layers
to use the GPL. Third-party material retains its applicable terms; see the
[third-party notices](THIRD_PARTY_NOTICES.md).

## Who it is for

Hydragen is for developers who want to share and reuse code, configuration, and
other files across projects while keeping each project's own choices. It is
especially relevant when repeated setup and carrying improvements between
separate repositories have become ongoing work.

Developers with any level of AI use, including none, are part of the intended
audience; see the [AI support value](#guiding-values).

Examples include JavaScript, TypeScript, and npm (the JavaScript package ecosystem),
but the reuse problem also covers configuration in other formats and Markdown
instructions for coding agents.

## The problem

Setting up each project from scratch repeats tedious boilerplate work. A template
provides a quicker start, but often bundles a particular set of technologies.
Projects must add missing pieces or remove unwanted code, configuration, and
package dependencies. Cleanup can be messy and incomplete. Maintaining a custom
template does not eliminate this mismatch between projects.

Hydragen's motivation comes from the author's experience maintaining many separate
repositories. Even with one maintainer, projects could use different technologies
or configurations, repeat files, or contain different code serving similar purposes.

The cost continues after setup. Separately maintained code gradually differs
between repositories—often called **[drift](GLOSSARY.md#drift)**. An improvement in
one project must be identified and carried to others that could benefit. Plain
template copies also miss later improvements to the template; update tools help
propagate them, but still leave project copies to reconcile.

Differences also cost attention. Projects can use the same technology or solve the
same problem in slightly different ways, leaving developers to remember or
rediscover each setup. Switching projects or returning after a break then requires
time and mental effort before useful work can resume.

When developers see only a final file, it can be hard to tell which parts came
from a shared source, how a project changes or extends them, or whether a new
improvement should be shared. A record of the template repository and version
helps, but does not show how inherited content and local changes combine while
editing.

Customisation can add its own burden. Files full of template conditions become
harder to read, and combining templates can require extra conventions or stages
of generation. Importing or configuring reusable content may feel harder than
editing it directly, discouraging reuse despite possible future savings.

Hydragen's values below address these connected costs across setup, everyday
editing, and ongoing maintenance.

## Guiding values

These eight values guide Hydragen's design. They must work together to make it a
useful choice over existing approaches.

1. **DRY — Don't Repeat Yourself.** Each shared piece of code or project content
   must have one **[authoritative source](GLOSSARY.md#authoritative-source)**: the
   maintained definition that governs it and where shared improvements belong.
   Writing it once, copying it into projects, and keeping those copies updated
   does not satisfy this value, even when their origin is recorded.
   Shared work should avoid repeatedly solving the same problem, setting up the
   same capability, or implementing the same changes across repositories.

2. **DX — Developer Experience.** Make reuse feel as natural as editing code.
   Opting into reuse should not be harder than working on the code directly.
   Extra imports, configuration, or steps must not deter adoption. Reusable code
   should be easy to write, adopt, and maintain, reducing setup, cleanup, and
   maintenance effort. It must remain readable as customisation grows, without
   unnecessary layers of generation. Ease of use matters immediately, not only
   after long-term savings accumulate. Developers and agents should edit the
   layer result in a workspace; translating ordinary edits into contributions
   is the CLI's responsibility, not a burden on each edit.

   The CLI should be beautiful, enjoyable, functional, and easy to use, with each
   treated as an equally important design goal. This applies to help, prompts,
   validation feedback, progress, results, warnings, errors, and tips—not only
   guided flows. Use direct, natural wording: say what to do, what happened, or
   what needs attention, without ceremony, inflated language, or forced chatbot
   enthusiasm. Preserve precise meaning, useful qualifications, and uncertainty.
   The experience should feel intentionally designed, including when plain output
   is appropriate, without requiring a particular visual style.

   Help should support developers who are unsure what to run. Explain each
   command's purpose and each option's effect in clear, concise language, leading
   with the user's action and what it affects rather than internal mechanics.
   Supply enough context to act without prior design knowledge. Separate distinct
   ideas visibly with paragraphs or aligned lists, grouping related sentences
   together. Help should support the task, not reproduce a technical reference.
   Brevity should remove noise, not hide important consequences or leave essential
   terms unexplained.

   Keep routine interaction quiet. Do not front-load generic instructions for
   every developer to read before the first useful prompt. Make labels, defaults
   and controls understandable on their own, and offer concise help where it is
   needed—for example, beside an unfamiliar choice or when correcting invalid
   input. Keep necessary safety warnings visible; reducing noise must not hide
   meaningful consequences.

   Developers should not need to manage layer manifest formatting. When a
   successful operation creates or updates that file, Hydragen should give the
   whole configuration one consistent, readable layout in its chosen format.
   Existing hand-edited layout and comments are not a preservation requirement;
   configuration values are. Formatting must not silently change an answer or
   discard extra configuration.

   Errors should explain the actual known problem and a useful next action, with
   relevant context rather than unrelated rule lists. Preserve uncertainty when
   the cause is unknown, and retain useful locations, independent failures, and
   an accurate account of any work already completed.
   For a single failure, keep the failed action and concise known reason together
   so the headline explains the problem without requiring a second paragraph.
   Recovery should tell developers what to do in plain language, naming the
   relevant file or field when useful. Fit authored diagnostic prose to the
   available terminal width with readable continuation indentation, while
   preserving literal paths, commands and values even when they are too long to
   fit. Plain output deserves the same care as styled output.

   Make blocking validation depend on the requested operation. If an operation
   can be completed safely without the whole layer manifest being valid, proceed;
   warn only about relevant limitations or consequences of that work, not unrelated
   pre-existing configuration defects. If it depends on validity that cannot be
   established, explain why and stop. Developers should not have to repair
   unrelated configuration before performing a safe change,
   especially one that helps repair the configuration itself. Proceeding must not
   silently discard data, guess ambiguous relationships, or imply that the
   remaining configuration is valid. Comprehensive diagnosis is separate from
   routine operations; a dedicated checking command remains future work.
   Report primary success before relevant post-write warnings, while retaining
   truthful failures if reporting itself fails.

   Express filesystem locations in the established layer's context: prefer
   `layer.yaml` or another path relative to that layer's root over repeating its
   absolute directory. Running from a nested directory does not change that base.
   Make the base clear when needed, and retain absolute paths where necessary to
    distinguish an outside location or support recovery. Display must not change
    stored references, filesystem identity or metadata values.

    Identify the same dependency consistently across commands and guided work.
    Show its retained reference first, with an available local declared name as
    supplementary context: `../shared-ui (design-system)`. Keep destination names,
    answer keys and name-validation facts distinct; a useful label must not
    redefine their meaning.

   Introduce guided work with one concise sentence describing the operation,
    such as “Add ../layer-a (layer-a) to layer-b”, rather than a logo,
    product/version banner or generic instructions. Do not show branded openings
    for any command. Routine
   one-shot actions should report their result without an extra introduction;
   help and version remain available when explicitly requested.

   Keep developers moving rather than making them wait between every step. When
   preparation cannot finish before it is needed, show clear progress and keep
   cancellation available. Do not pretend optional suggestions are required work
   or let late-arriving information disrupt a choice already being made.

   Make suggestions reflect the strongest relevant evidence: explicit project
   declarations before inferred project context, and project context before
   developer-wide defaults. Explain their sources and keep alternatives available;
   a useful suggestion is not proof that an inferred answer is correct. Apply
   evidence only where it is relevant to the field being answered, and preserve
   explicit user choices rather than replacing them with inferred values.
   Suggestions are best-effort help, not prerequisites: an unavailable or unsuitable
   suggestion must not prevent entering a required answer in an otherwise eligible
   guided session. Keep real safety and system failures distinct from missing
   suggestions.

3. **Granular reuse — Take what you need.** Let projects share individual needs
   without adopting an entire set of technologies. This includes directory
   structures, configuration in any format, and Markdown skills and rules for
   coding agents—not only JavaScript or TypeScript modules. Reuse must work for
   needs shared by only a minority of projects, without unwanted material to
   remove. Legitimate differences must not prevent sharing common parts. Combining
   dependencies and extending their content through contributions must be supported
   directly, without developers inventing their own layering rules or templates
   that generate templates.

   Keep each layer's shared responsibility clear. Support expected variation
   through deliberate choices and extension interfaces—defined ways for a consumer
   to supply its own behaviour—rather than require repeated changes to shared
   internals. Layers can provide these interfaces just as packages can; neither
   approach has a blanket preference. Extensive local modification is a reason to
   reconsider the layer's design or suitability, not a ban on intentional changes.
   Seeing and editing the complete configuration in place can itself be a useful
   reason to use a layer, even where native overrides are available.

4. **Reuse beyond setup — Keep benefiting from improvements.** Reuse must remain
   useful as projects evolve. Keep the
   **[reuse relationship](GLOSSARY.md#reuse-relationship)**: the ongoing
   connection from a dependent layer to its dependencies and their selected
   versions, with a clear distinction between inherited content and the layer's
   own contributions. Preserve that connection rather than maintain independent
   copies through repeated copying or synchronisation. Developers must know which
   dependency versions their layer uses and choose when to adopt improvements.
   Adopting an incompatible change may still require work in the dependent layer.

   A layer must also make its supported Hydragen versions explicit. Unsupported
   processing should stop before interpreting version-sensitive content or making
   changes, rather than warn and continue. That declaration is a support commitment,
   not proof that every layer composition is correct, and it cannot make older
   binaries enforce a rule they never implemented.

   Before final 1.0.0, Hydragen can change intentionally without preserving or
   migrating historical development formats and behaviour. From final 1.0.0,
   patch and minor releases must preserve supported public contracts, including
   layer interpretation, persisted data, implemented behaviour, and documented
   CLI automation. Breaking those contracts requires a deliberate major release;
   a new major need not break existing layers or support every older major forever.

5. **Efficiency — Save time and mental effort.** Where projects share needs, make
   consistent technology choices, configuration, and code easy to reuse. Familiar
   approaches should reduce relearning when switching projects or returning after
   a break. Consider the wider set of projects: put common solutions in layers
   reused as dependencies and keep project-specific contributions in the relevant
   layer. This useful consistency should reduce implementation and maintenance
   effort while preserving legitimate differences.

6. **AI support — Native by design, optional in use.** Hydragen must work naturally
   without AI and offer purpose-built AI support when developers choose to use it.
   AI must not be required to write, adopt, understand, or maintain shared content.
   Developers may work manually, use AI selectively, or delegate substantial work
   to agents, mixing approaches and changing them over time. Each must be a
   first-class, efficient workflow. Native support means agents have direct ways
   to discover layers and use their content, with the same dependency and
   contribution visibility available to developers.

7. **Performance — Keep everyday operations fast.** Hydragen must start quickly
   and keep common operations responsive for developers and agents. Speed and
   efficient resource use must guide design decisions from the outset. Avoid
   unnecessary processing, file access, memory use, and repeated work, so the tool
   remains practical as projects and shared content grow.

   Where it is safe and likely to help, prepare information for later steps in
   the background while the developer completes an earlier step. This should
   reduce time spent waiting, not move the same delay to startup or guess the
   developer's decisions. Limit background resource use and lifetime separately
   from any wait after the information is needed; stop unnecessary work when the
   operation is cancelled or moves on. Earlier preparation must not bypass input,
   privacy, or filesystem safety rules.

8. **Visibility and traceability — Know the source and see the differences.**
   Developers and agents must be able to locate the authoritative source for shared
   content, identify each dependency's origin and selected version, and inspect a
   dependent layer's contributions relative to what it inherits.
   When several layers contribute, show where each contribution comes from and
   the order in which contributions take effect. Inherited content and local
   contributions must be clear during everyday work, not only reconstructable
   during updates.
   This should help developers spot drift, understand intentional exceptions, and
   recognise improvements that belong in a dependency.

## The layer model

Hydragen's layer model is intended to support these values by keeping inherited
content connected to its sources while letting developers edit ordinary project
files.

A **[layer](GLOSSARY.md#layer)** is Hydragen's building block for reuse. A
**[root layer](GLOSSARY.md#root-layer)** has no dependencies; a
**[dependent layer](GLOSSARY.md#dependent-layer)** depends on one or more other
layers. A **[dependency](GLOSSARY.md#dependency)** is a layer declared in another
layer's **[layer manifest](GLOSSARY.md#layer-manifest)** at its repository root as a
source of inherited content. The layer manifest uses one of five fixed filenames:
`layer.yaml`, `layer.yml`, `layer.toml`, `layer.json`, or `layer.jsonc`. Both root
and dependent layers can serve as dependencies, and dependency chains have no
fixed maximum depth.

Every layer manifest also requires a
**[compatibility declaration](GLOSSARY.md#layer-compatibility)** in the `hydragen`
field, stating which Hydragen CLI versions the layer supports. This is separate
from the layer's own release version or its dependency versions. Init supplies a
conservative default from the running CLI version: exact for development or
prerelease builds, or from a final stable release to the next major, exclusive.
Authors can deliberately
review and test broader support. Later compatible use keeps the declaration
unchanged; simply using a newer CLI does not mean the layer needs its features.
See [layer compatibility](docs/layer-compatibility.md) for syntax and maintenance.

Hydragen uses layers both for content maintained primarily for reuse and for
functioning projects. These are not separate kinds of layer: any layer can serve
as another layer's dependency.

A **[local dependency](GLOSSARY.md#local-dependency)** refers to a directory's
current contents rather than a selected version. Editing that shared directory
changes the source available to its dependent layers without choosing a new
version. A **[published dependency](GLOSSARY.md#published-dependency)** instead
selects a source by name and one exact version, making adoption of a different
version an explicit choice. Both retain the reuse relationship; a local path is
not a version pin. Recognising a published declaration does not itself verify
that its source exists or retrieve its content.

A layer's **[contributions](GLOSSARY.md#contribution)** are what it supplies itself
rather than inherits. The three
**[contribution types](GLOSSARY.md#contribution-type)** are additions,
modifications, and deletions.
**[Additions](GLOSSARY.md#addition)** introduce files and are committed as ordinary
files. **[Modifications](GLOSSARY.md#modification)** alter inherited files without
removing the files themselves; they use **[patches](GLOSSARY.md#patch)**, files
named after the inherited file with `.patch` appended.
**[Deletions](GLOSSARY.md#deletion)** remove inherited files entirely; they use empty
**[deletion markers](GLOSSARY.md#deletion-marker)** with `.delete` appended to the
inherited filename. Only dependent layers can have modification or deletion
contributions, because root layers have no inherited files. A dependent layer
commits its layer manifest and its own contributions, not unchanged inherited
content. See the [glossary](GLOSSARY.md) for the full definitions.

The **[layer result](GLOSSARY.md#layer-result)** is the files and directory
structure produced by applying the layer's contributions to its
**[inherited content](GLOSSARY.md#inherited-content)**: content supplied through its
dependencies' layer results. Added files are present, modified files contain the
resulting content, and deleted files are absent. The
**[workspace](GLOSSARY.md#workspace)** is the directory where developers and agents
edit that result as ordinary project files. This should feel like working directly
on a project, not continually managing contributions.

The workspace files are not committed. The Hydragen CLI handles translation in
both directions: it **[renders](GLOSSARY.md#rendering)** the layer result into the
workspace from the layer's contributions and its dependencies. In the other
direction, **[contribution capture](GLOSSARY.md#contribution-capture)** translates
workspace edits into the dependent layer's contribution files for committing.
Developers and agents should not have to write patches or deletion markers
themselves during ordinary editing.
The committed contributions describe the current differences from dependencies,
not a running history of edits; Git handles their history over time.

This separation keeps everyday editing familiar without losing the reuse
relationship. Dependencies and local contributions must remain available to
inspect during work, without requiring constant attention to how contributions
are stored.

### Questions and answers

A layer can define **[questions](GLOSSARY.md#layer-question)** for supported
variation. A consumer supplies and persists **[answers](GLOSSARY.md#layer-answer)**
as inputs to applying that layer. Answers configure what the dependency supplies;
they are distinct from contributions that add, modify, or delete content beyond
that configured result. For example, an answer could select a button variant
without requiring a local modification to the shared button definition.

Answers belong to a declared direct dependency through an
**[answer key](GLOSSARY.md#answer-key)**: the exact stored path for a local
dependency, or the versionless name including any scope for a published dependency.
This makes ownership understandable from the consumer's layer manifest alone,
even when the source is unavailable. A stable published key does not guarantee
that answers remain compatible when the selected version changes.

Stopping a declared direct relationship also removes saved answers proven to
belong only to the relationships being stopped: those choices are not an
independent store for later reuse. Shared or uncertain ownership requires
preserving the values, not guessing what to delete. Explain retained data only
when it represents a demonstrated limitation of cleanup for the selected
relationships; an unrelated preserved group is not itself a warning.
This is distinct from deleting source content or reconciling the consumer's
contributions and workspace; changing the declaration alone does neither.

The prototype supports declaring questions and recording answers in layer
manifests. When adding explicitly requested direct local dependencies, the CLI
reuses valid saved answers and collects missing values through terminal prompts
or the separate prompt-free `--answers` route, using inline JSON or an answer
file. References and new answers are saved together; cancelling collection saves
neither.

Questions are required by default; source authors can explicitly make a question
optional. Skipping an optional question records no answer, while every supplied
value still needs to be valid. Required answers cannot be empty strings.

Applying those answers to dependency content remains a future capability.
Collection across transitive dependencies and handling later question or answer
changes remain [open design questions](openspec/design-questions.md).
See the [question reference](docs/layer-questions.md) for the supported formats
and collection behaviour.

## Existing approaches

Each entry states a useful case, its main tradeoff, and Hydragen's intended
improvement. These are goals to demonstrate, not proven advantages.
The comparisons move from shared code and settings, through repository-based
sharing, to templates, generators, and configuration automation.

Maintenance entries are dated observations of the default branch and GitHub
releases, not all activity or package publishing. Gaps alone do not prove
abandonment; mature tools can remain useful with few changes.

### Shared packages and configuration

- **Good for:** Versioned reuse through library APIs—the functions and types a
  library exposes—or shared settings with local overrides. Examples include your
  own npm library, [ESLint configs][eslint-config], [TypeScript `extends`][typescript-extends],
  and [Prettier config packages][prettier-config]. These avoid independently
  maintaining the same implementation or settings in each project.
- **Core tradeoff:** The consuming tool controls what can be imported and how
  settings combine. Directory layouts, other configuration formats, and Markdown
  skills and rules need extra integration where tools expect actual project files.
  npm [can package those files][npm-package-files], but does not provide that
  integration by itself. Custom behaviour needs extension points or package changes.
- **Maintenance — checked 2026-10-15:** Not archived at review.
  - ESLint: commit [2026-10-14][eslint-reviewed-commit]; release
    [v10.12.0, 2026-10-02][eslint-reviewed-release].
  - TypeScript: commit [2026-10-14][typescript-reviewed-commit]; release
    [v7.0.2, 2026-08-20][typescript-reviewed-release].
  - Prettier: commit [2026-10-15][prettier-reviewed-commit]; release
    [3.9.10, 2026-10-10][prettier-reviewed-release].
- **Hydragen's goal:** Render layer results as files and structures in the form
  their tools need, while keeping inherited content tied to its source layers.
  Packages, native configuration inheritance, and layers are alternatives that can
  also work together. Choose based on clear responsibilities, supported variation,
  and the experience of understanding, editing, and maintaining the content—not
  an automatic preference for one mechanism.

### Software units and component reuse: bitx

- **Good for:** [bitx][bitx-intro], a
  [native reimplementation of the Bit CLI][bitx-migration], discovers apps,
  services, and libraries as [software units][bitx-units] with independent
  versions and a graph of dependencies. It supports [public API inspection][bitx-contracts]
  and change-impact analysis; [Bit Cloud][bitx-cloud] adds library sharing and
  cross-repository CI checks. Like [classic Bit][bit-classic], it supports component
  development, not just installing packages: developers can work on source and
  [fork an existing unit][bitx-fork] into a new one.
- **Core tradeoff:** Software-unit dependencies explain which code uses which APIs;
  they do not by themselves explain how several sources and local changes combine
  in one project file. Packages can contain configuration and Markdown too, but
  making those files available in the locations their tools read needs integration.
  A fork's recorded origin is not itself a model of inherited files and separately
  stored local contributions.
- **Maintenance — checked 2026-12-31:** [Repository][bitx-repository] not archived
  at review; latest default-branch commit [2026-12-30][bitx-reviewed-commit];
  GitHub release [v0.1.0-beta.7, 2026-12-29][bitx-reviewed-release].
- **Hydragen's goal:** Render shared project content, such as coding-agent rules,
  in its required locations and capture ordinary edits as additions, modifications,
  or deletions, without committing unchanged inherited content again. Rendering
  and contribution capture are not yet implemented. The tools are potentially
  complementary: Bit units could own a shared library while layers supply project
  configuration and agent instructions. That is one division of responsibility,
  not a restriction on layers sharing code. Their dependency graphs and versions
  describe different relationships and need not match. Giving both tools authority
  over the same implementation can make ownership unclear. A combined workflow
  would need to define which tracking files to keep and how to preserve edits
  made by either tool. Workspace integration remains unverified, not supported
  out of the box.

### Monorepos and workspaces: pnpm, Turborepo, and Nx

- **Good for:** Keeping several projects in one repository—a **monorepo**—and
  sharing local packages through a [pnpm workspace][pnpm-workspaces].
  [Turborepo][turbo-workspaces] and [Nx][nx-overview] coordinate work across projects.
- **Core tradeoff:** Sharing through co-location assumes projects can live together.
  Projects that remain in separate repositories still need a way to distribute
  shared content. This is a limit of that repository arrangement, not a claim that
  Nx or Turborepo cannot use published package dependencies or serve other
  workflows.
- **Maintenance — checked 2026-10-15:** Not archived at review.
  - pnpm: commit [2026-10-15][pnpm-reviewed-commit]; release
    [v12.11.2, 2026-10-09][pnpm-reviewed-release].
  - Turborepo: commit [2026-10-15][turbo-reviewed-commit]; release
    [v2.11.8, 2026-10-13][turbo-reviewed-release].
  - Nx: commit [2026-10-15][nx-reviewed-commit]; release
    [23.3.0, 2026-10-07][nx-reviewed-release].
- **Hydragen's goal:** Make shared parts easy to use across separate repositories,
  without requiring projects to move into a monorepo.

### Git submodules and subtrees

- **Good for:** Bringing a shared directory into a project using Git.
  A [submodule][git-submodules] references a separate repository at a chosen commit;
  a [subtree][git-subtrees] brings files into the project's own history and can
  merge changes back and forth.
- **Core tradeoff:** Submodules add repository setup and update steps. Subtrees
  make files ordinary local files, but keep copies that need merging. Both work
  at directory level; sharing selected fragments of existing files needs more work.
- **Maintenance — checked 2026-10-15:** Git mirror commit
  [2026-10-06][git-reviewed-commit]; [no GitHub releases][git-releases].
  Not archived at review. Git's [release tags][git-tags] are a separate publication channel.
- **Hydragen's goal:** Preserve clear dependency origins and chosen versions with
  less setup and a clearer boundary between inherited content and a dependent
  layer's contributions.

### Repository templates

- **Good for:** [Starting a project quickly][github-templates] from a known setup.
- **Core tradeoff:** You inherit the whole starting point, remove what does not fit,
  and maintain your own copy. Later template improvements do not flow back in.
- **Hydragen's goal:** Select the dependencies a layer needs and keep inherited
  content connected to its source layers.

### Configurable starting points: Cookiecutter

- **Good for:** [Generating a tailored starting point][cookiecutter] using prompts,
  template logic, and setup hooks.
- **Core tradeoff:** Choices customise the initial output, but you then maintain
  that code yourself. Template updates need another tool, such as cruft.
- **Maintenance — checked 2026-10-15:** Latest default-branch commit
  [2026-03-04][cookiecutter-reviewed-commit]; GitHub release
  [v2.7.1, 2026-03-04][cookiecutter-reviewed-release]. Not archived at review.
- **Hydragen's goal:** Keep reusing the selected parts as they evolve, rather than
  finish reuse when generation ends.

### Updatable templates: Copier

- **Good for:** Customisable templates with [saved answers][copier-creating], Jinja,
  a text-template language, [version selection through Git tags or commits][copier-versions],
  and [Git-based updates][copier]. Plain generated files do not require Copier
  itself to be installed.
- **Core tradeoff:** You maintain a copy and merge template updates.
  [Applying separate templates][copier-multiple] is supported; [extending a base template][copier-inheritance-lifecycle]
  adds coordination of parent versions, file overrides, and update scripts
  (**migrations**).
- **Maintenance — checked 2026-10-15:** Latest default-branch commit
  [2026-10-13][copier-reviewed-commit]; GitHub release
  [v9.19.1, 2026-10-13][copier-reviewed-release]. Not archived at review.
- **Hydragen's goal:** Combine and extend shared parts without building that
  inheritance machinery yourself. Keep one authoritative source and make dependency
  origins and local contributions visible while editing the layer result.

### Updatable templates: cruft

- **Good for:** Adding [template tracking and updates][cruft] to Cookiecutter projects.
- **Core tradeoff:** Automates updates to copies; it does not replace them with one
  shared implementation.
- **Maintenance — checked 2026-10-15:** Latest default-branch commit
  [2024-12-25][cruft-reviewed-commit]; GitHub release
  [2.16.0, 2024-12-25][cruft-reviewed-release]. Not archived at review.
- **Hydragen's goal:** Share the implementation itself instead of keeping separate
  implementations in sync.

### Incremental code generation: Hygen

- **Good for:** [Generating small pieces of boilerplate][hygen] inside an existing
  project, including additions to existing files.
- **Core tradeoff:** Improving a generator does not update code it already produced.
  Earlier output needs separate maintenance.
- **Maintenance — checked 2026-10-15:** Latest default-branch commit
  [2023-03-15][hygen-reviewed-commit]; GitHub release
  [v6.2.11, 2022-09-07][hygen-reviewed-release]. Not archived at review.
- **Hydragen's goal:** Make improvements in dependencies available to existing
  dependent layers, not just the next generation run.

### Updating existing code: Nx migrate and Angular ng update

- **Good for:** [Nx `migrate`][nx-migrate] and [Angular `ng update`][angular-update]
  can change existing configuration and source code when upgrading package
  dependencies. Generation does not always leave developers updating old output
  by hand.
- **Core tradeoff:** Someone must supply update instructions for the relevant
  versions. They change project-owned files rather than turn them into one shared
  implementation; project-specific edits still need review.
- **Maintenance — checked 2026-10-15:** Angular CLI commit
  [2026-10-15][angular-reviewed-commit]; release
  [v22.2.2, 2026-10-07][angular-reviewed-release]. Not archived at review.
  Nx's snapshot is in its
  [workspace comparison](#monorepos-and-workspaces-pnpm-turborepo-and-nx).
- **Hydragen's goal:** Keep inherited content tied to its dependency layers as
  those layers evolve. These tools offer examples of upgrades that modify project
  files.

### Configuration as code: projen

- **Good for:** [Managing project configuration as code][projen], with reusable
  components and a clear authoritative source.
- **Core tradeoff:** To change managed files, edit projen's definitions and
  regenerate them. Direct edits to generated files do not change the authoritative
  source.
- **Maintenance — checked 2026-10-15:** Latest default-branch commit
  [2026-10-15][projen-reviewed-commit]; GitHub release
  [v0.104.5, 2026-10-12][projen-reviewed-release]. Not archived at review.
- **Hydragen's goal:** Retain a clear authoritative source while letting developers
  edit configuration in the workspace as ordinary project files. The CLI renders
  the layer result and translates edits into contributions.

### Configuration update tasks: mrm

- **Good for:** [Reusable tasks][mrm] that make small updates to existing project
  configuration. Its helpers support JSON, YAML, INI, Markdown, and line-based
  files; tasks can be shared through npm and grouped into presets.
- **Core tradeoff:** Authors write and maintain the [editing tasks][mrm-tasks].
  Tasks preserve existing content where instructed, but that does not by itself
  identify which resulting settings belong to a shared source.
- **Maintenance — checked 2026-10-15:** Latest default-branch commit
  [2024-10-30][mrm-reviewed-commit]; GitHub release
  [mrm@4.1.22, 2023-09-14][mrm-reviewed-release]. Not archived at review.
  Policy observed 2026-10-15: the [README][mrm-policy] welcomes bug fixes but not new features.
- **Hydragen's goal:** Make continued sharing and ownership visible, rather than
  require a collection of editing tasks to be the entire reuse model.

## Scenarios

### Starting projects with overlapping needs

Consider setting up five projects with a similar foundation. Two require a particular
technology or configuration; the other three do not.

- **Include it in the base template:** the three projects that do not need it
  inherit unnecessary material and must remove it.
- **Exclude it from the base template:** the two projects that need it must each
  add it themselves, duplicating setup work and creating an immediate opportunity
  for their implementations to drift.

Optimising the template for the majority merely determines which projects bear
the additional work. It does not eliminate that work or enable the minority to
share their common setup.

Hydragen must enable those two projects to reuse their common setup as a layer
without imposing it on the other three or requiring each dependent layer to
recreate it independently. For each new project, the intended experience is to
select dependencies, know their sources and versions, and start editing the layer
result in the workspace without repeated setup or cleanup. The CLI records the
project's own additions, modifications, and deletions as contributions.

The project author's attempt to achieve this kind of layering in Copier involved
templates extending other templates, custom overlays—rules for putting one
template's changes over another—and a template receiving content in another
generation stage. This felt recursive and hard to reason about.

Copier's [documented multi-template workflow][copier-multiple] applies independent
templates with separate answers files and separate updates. Including YAML
settings or reusing Jinja content does not by itself manage a parent template and
a child that extends it. The [upstream hierarchy discussion][copier-hierarchies]
explores templates that generate other templates, and forks maintained through
Git. In [May 2025][copier-inheritance-lifecycle], a maintainer identified
complications around different parent/child versions and which update scripts
must run. The difficulty includes managing updates, not simply template syntax.

Hydragen must make combining and extending shared parts a straightforward supported
workflow rather than require developers to design that additional machinery
themselves.

### Sharing project files beyond library APIs

A developer wants one authoritative source for coding-agent skills and rules used
across many repositories. The agents need actual Markdown (`.md`) files in the
locations they read; importing a JavaScript or TypeScript library does not give
them those instructions.

Each project is a dependent layer that declares the layer supplying the shared
skills or rules as a dependency. Hydragen should render the resulting Markdown
files into its workspace for the agent, using the selected dependency version and
any local contributions. Inherited content must remain tied to the dependency,
not become separately maintained versions of the rules.

When the developer improves a rule for all projects, they change it once in the
layer supplying that rule. That improvement should be available to every
dependent layer. Adopting the updated dependency version should make the updated
Markdown content available in the layer result, subject to local contributions,
without someone manually editing or copying the change into each repository.
The agent still reads ordinary workspace files; the reuse comes from the declared
dependency, not a code import.

The same need applies to directory structures and configuration outside JavaScript
or TypeScript. Even a self-published npm package needs tool support or extra wiring
to expose these files where their tools expect them. Hydragen must support reuse
in those native forms while keeping the source and version clear.

### Choosing reuse during everyday development

A developer can edit code directly or opt into reuse. If using the shared code
requires cumbersome imports, configuration, or extra steps, the direct edit can
feel easier, even when reuse would benefit other projects later.
Slow startup and repeated waits can have the same effect, even when the steps
themselves are simple.

Consider running `hydragen init` in a directory named `HT001`. Init can offer
`ht001` as an editable layer-name default without renaming the directory; its
digits are already valid. Likewise, `café` can usefully suggest `cafe` by removing
the accent. A suggestion should save typing, not silently rewrite an explicitly
entered name. If unfamiliar text cannot be converted confidently, guided setup
should still open a required Name prompt without a default rather than guess or
discard part of the name. If an explicitly entered name is rejected for uppercase
letters alone, explain the lowercase correction, not unrelated naming rules.

Likewise, a developer in `hydragen-tests/HT001/layer-b` who runs `hydragen add .`
needs to understand that a layer cannot depend on itself. A long name-collision
report with identical current and requested paths obscures that simple cause.
When a local path confirms that it identifies the current layer directory,
explain the self-dependency directly. A different directory or a published
declaration sharing the layer's name is a name conflict, not proof that it is
the same source.

The same developer may instead add `layer-b` to `layer-a` when `layer-b` already
depends on `layer-a`, or add `layer-y` to `layer-x` when
`layer-y -> layer-z -> layer-x` is already declared. These chains return to the
starting layer rather than simply sharing a dependency. The intended inheritance
model needs a clear explanation of such circular relationships, not unbounded
processing or an arbitrary choice to ignore one of the declared dependencies.

An error while adding a dependency should concern the relationship being
introduced. If `layer-b` already leads back to `layer-a`, adding `layer-b` to
`layer-a` closes a loop and the diagnostic should explain that chain. A separate
pre-existing loop inside `layer-b` that never returns to `layer-a` is not caused
by the new relationship; adding a layer should not become an audit of every
existing problem in its sources.

The same guided layer initialisation flow offers author suggestions from
project files, local settings, or optional GitHub lookups. Preparing these while
the developer answers the earlier Name question can make the Author step ready
when they reach it. If preparation is unfinished, a short, clearly indicated wait
is preferable to an unexplained pause. Optional discovery must not hold the
developer indefinitely or change the choices after they start selecting one.

For example, a layer may be initialised in a Git repository whose configured
GitHub remote points to an organisation. If the project already credits an
individual in its author metadata, that direct attribution is a stronger
suggestion than the hosting organisation. Without a declared author, the
repository's organisation can be a more useful first suggestion than the
developer's general Git or account identity. An organisation can host code credited
to individuals or teams, so repository association should influence ordering,
not remove other authors or silently decide attribution.

The same author name can appear in a project declaration, Git settings, the system
account, and GitHub, while those sources have different work or personal email
addresses and websites—or no contact details at all. Selecting that name should
offer its associated contact details as choices, not silently choose an address
or website. Familiar author notation, such as npm's name with optional email and
URL, can also save re-entering information already supplied. Developers should be
able to omit contact details and understand that sharing the layer manifest may
make any included contact information public.

Presentation can add attention costs too. If Git, GitHub and the local account
all suggest the same author, listing every setting and account detail beside that
name can wrap across several lines even on a medium-width terminal. Keep enough
source context to explain the suggestion without making an optional convenience
harder to scan than typing the name directly.
Changing descriptions as focus moves can make that list harder to scan too. Keep
source context stable while the developer navigates the choices.

A developer moving from guided prompts to `hydragen --help` or command-specific help
can face a similar attention cost: the prompts use colour, bold text, and dimmed
context, but uniformly formatted help makes commands, options, and section
boundaries harder to find at a glance. Help should feel consistent with the rest
of the CLI while keeping a clear hierarchy when styling is disabled or its output
is redirected.

An opening description such as “Build projects from shared layers” can also give
an incomplete impression of the development system or suggest capabilities the
prototype does not yet provide. A short, accurate introduction and a clear link
to fuller documentation should orient developers without replacing the usage
guidance and safety information they need offline.

Command help can still be hard to use when every sentence is accurate. In the
project author's experience, init and add help became walls of closely packed
text: input choices sat alongside discovery internals and reference detail. A
generic warning that author contact details might become public added reading
without helping invoke init. Keep input routes and important effects easy to
find, separate distinct ideas, and leave detailed explanations in focused
references. Removing that generic help caveat does not change explicit contact
selection, permission limits, or the privacy information in usage documentation.

The same attention cost appears in formal or repetitive messages elsewhere.
“Please provide the desired layer name in order to proceed” makes a simple
request harder to read than “Enter a layer name.” Natural wording should make
the tool easier to use, not turn it into a chatbot or remove useful safety and
recovery information.

Likewise, describing `add` as “Declare verified local layer dependencies without
fetching or rendering” makes a reader understand verification and rendering
before learning that it adds layers to the current layer. Lead with that task,
then explain which layer is current and what relationship is recorded. Keep
relevant limitations in the detailed guidance rather than make them the
command's basic definition.

Even short summaries can imply the wrong operation: “create a layer in the current
directory” can sound like repeatedly creating layers inside it, and plural
“layers” can suggest that add requires several inputs. Describe setting up the
directory itself and accepting one or more layers, with focused detail explaining
the actual behaviour.

Presenting both a `help` command and a `--help` option can add another choice
without a distinct purpose. Even describing the former as “help for a command”
leaves readers unsure how to request general help. Prefer one convention:
`hydragen --help` for the overview and `hydragen add --help` for a command's details.
The option descriptions should reinforce that convention: “Show general help”
or “Show help for hydragen add” is clearer than “Print help” or “Show help for this
command”. Naming the command removes uncertainty about what “this” refers to.
Other options also need to explain their effect and expected input, not assume
the reader knows what to supply or how the option changes the operation.

The general usage overview should also make command-specific options and
arguments discoverable and show how to find their details, rather than leave
readers to assume that selecting a command is the whole invocation.

That understanding should carry between help and errors. A developer seeing
`hydragen --help` advertise command-specific arguments should not get a different
root overview after `hydragen notreal`. Likewise, switching from a guided command
to help or an error should not make output crowd the shell command when the
guided flow provides breathing room. Shared syntax and consistent opening
separation reduce these small surprises without adding decoration or changing
machine-readable output.

One developer changes a shared configuration without AI tools. Another uses their
own AI assistant for help and later delegates an update to an agent. Both need to
find the same dependency and selected version, understand local contributions,
and know whether an improvement belongs in the dependency or the dependent layer.

The authoring side matters too. In the project author's experience, Copier's saved
answers and Jinja enabled useful fine-grained choices. Version pinning and Git
merging also worked well. Files with complex customisation became difficult to
read, however. Supporting more choices must preserve the ability to understand
the code and its variations.

Hydragen must make opting into reuse natural and easy enough that the mechanism
itself does not deter adoption. Developers should be able to gain the benefits of
reuse without making their immediate work harder than editing code directly.

### Improving code used by multiple projects

A base implementation is copied into several projects. An update tool can record
its origin and propagate later changes, but each project still has a separate
copy. If a developer changes one of those copies, they need to know how it differs
from the shared implementation and whether the change belongs upstream or only to
that project.

In the project author's Copier workflow, only the final generated file was apparent
while editing. Copier's answers file recorded the source and version, and Copier
could reconstruct differences during updates. During everyday editing, however,
it was hard to tell unchanged base content apart from additions or modifications
made in the project. This hid both drift and opportunities to lift
an improvement into the shared template. Git history of the project's own edits
did not by itself show its differences from the template.

Hydragen must preserve one authoritative source for the shared implementation
and an explicit boundary for each layer's own contributions. While editing the
layer result in the workspace, developers must be able to tell where inherited
code is defined, which dependency and version govern it, and what the dependent
layer adds, modifies, or deletes. This must remain understandable across layers
so developers know where a shared improvement belongs. Local contributions must
be clear enough to recognise reusable improvements and contribute them to the
appropriate dependency. Keeping independent copies synchronised does not fulfil
this requirement.

### Returning to and switching between projects

A developer moves between projects maintained by the same person or team, or
returns to one after a break. Several use the same technology, but configure it
differently or organise similar code in different ways. Before making a change,
the developer must rebuild their understanding of how this particular project
works.

The same attention cost can arise within Hydragen itself. In an earlier CLI
version, the project author ran `hydragen init`, then `hydragen add ../shared`,
and found the YAML layer manifest's `name` below the newly added `dependencies`
section. Having to look past dependencies to identify the layer disrupted the
familiar layout created by init. More recently, after choosing YAML for `layer-b`
and adding `../layer-a`, the developer found the saved answer written as compact
JSON-shaped text: `"answers": {"layer-a":{"button_variant":"primary"}}`.
Although valid YAML, this made the file less readable and did not feel like the
chosen format.

Hydragen should keep the whole layer manifest consistently easy to scan, using
native pretty formatting rather than preserving hand-edited layout or older
generated styles. A successful operation can correct presentation even when a
dependency is already present. Existing answers and extra configuration retain
their values; developers do not have to format the file themselves.

Shared approaches should make matching parts familiar across projects, reducing
time spent rediscovering setup and rebuilding that understanding. When adding a
technology, configuration, or implementation, the developer should be able to
consider whether it belongs in a layer reused as a dependency by several projects
or only in the current layer's contributions. Improvements made in the dependency
can benefit the others. Project-specific needs must remain clear and supported;
consistency should make work easier rather than impose unnecessary uniformity.

Returning to a project may also mean using a different Hydragen version. In a
hypothetical stable example, a layer created with 1.4.2 declares
`>=1.4.2 <2.0.0`. Using 1.7.0 should not require editing that declaration or raise
the minimum automatically. If the layer adopts a capability introduced in 1.7.0,
its author should review and raise the minimum deliberately. A 2.0.0 CLI must
refuse processing until the developer uses a supported version or reviews and
tests a broader declaration; accepting extra fields is not enough to establish
that their meaning is understood.

During development, a layer created with 0.1.0 instead declares `=0.1.0` and may
need manual review for a later development release. This avoids carrying abandoned
development behaviour solely to keep old layers working. A declaration cannot
retroactively protect use with an older binary that ignores it—for example, one
that knows string authors but not newer object authors. Declared support and
tested behaviour remain distinct.

### Supported variation without rewriting a layer

An authentication layer could supply shared login behaviour while exposing an
interface for a consumer's session store or post-login action. A supported setup
choice could instead be a question whose answer configures the applied content.
Both preserve a coherent shared implementation without requiring consumers to
rewrite it for expected differences. A package can provide useful interfaces
too; separation of concerns is not exclusive to either distribution mechanism.

For a smaller example, a button layer could ask which variant to use. Consumers
would persist different answers and receive different configured content from
the same source. If consumers repeatedly replace most of the result, reconsider
the supported choices, extension interfaces, or whether they share the same need.

A developer adding only `ui` and answering its `variant` question has already
identified the layer through `hydragen add ../ui`. Requiring
`{"../ui":{"variant":"primary"}}` repeats that context; the proposed shorthand
`{"variant":"primary"}` would remove that extra step. Adding several layers still
needs answer-key groups to identify each answer's recipient. Such input
conveniences should preserve answer validation and the saved relationship, not
make attribution ambiguous or change what the layer manifest stores.

A consumer may declare `../shared-ui` while that source calls itself
`design-system`. Recording its button-variant answer under `../shared-ui` makes
the relationship visible without opening the shared directory. Re-adding the
same directory through another path should retain the existing reference and
answer association, not create a second set of choices. Manually changing the
stored path requires moving its answer group deliberately.

The same relationship should be recognizable in add and remove results,
already-present and saved-answer feedback, and question context:
`../shared-ui (design-system)`. A different argument spelling must not disguise
the reference actually retained in the consumer.

### Repairing configuration without unrelated blockers

A layer must first declare support for the running Hydragen CLI. The following
example assumes that compatibility prerequisite is satisfied; safe targeted
repair does not invent or override a layer author's support declaration.

A developer runs `hydragen remove layer-a` from `layer-b`, which declares
`../layer-a` but still has saved answers under the older `layer-a` key. The
prototype previously rejected removal because that answer group did not match
the new reference-based key, even though the developer was trying to end the relationship.
That unexpected validation error made a straightforward removal feel unrelated
to the task and could force manual edits before the tool would help.

Hydragen's agreed policy is to continue whenever the requested change can be
established safely without complete validity, preserving unrelated values.
Only issues that prevent safe interpretation, selection, preservation or execution
should block it. This refines the earlier warn-and-proceed direction: warnings
should explain actual limitations or consequences of the requested work, not turn
every operation into a report of unrelated configuration problems.

In this example, removing by the uniquely established name should leave the older
`layer-a` answer group unchanged and simply report
`Removed ../layer-a (layer-a) from layer-b.`
It should not infer ownership, migrate or discard that group, or warn merely that
it remains. A known shared answer group still used by a surviving dependency
likewise needs preservation, not a warning that cleanup was incomplete. Where an
existing selected canonical group cannot be deleted because a surviving
declaration's ownership is unknown, explain that specific limitation after success.
Success does not certify the rest of the layer manifest.

The same task can become noisy if output repeats the layer's absolute directory
beside `layer.yaml`, again beside its answer location, and again in a completed-work
sentence before the actual success. Prefer one clear layer context and relevant
locations, with success primary. For a command run in `layer-b/src`, a displayed
`layer.yaml` still refers to the layer-b root, not `src`; explain that base when
needed rather than changing it to match the invocation directory.

If the developer instead requests `layer-z`, which is not a dependency, the
headline should explain both the action and reason:
`Could not remove layer-z: it is not a dependency of this layer.` A useful next
action is to check the name or copy its entry from `dependencies` in the selected
`layer.yaml` (or the actual selected format's filename), not learn internal
selection terminology or read unrelated batch rules. On a narrow terminal,
recovery prose should wrap beneath its text rather than run across the screen or
restart at the left edge. Literal dependency entries must remain unchanged.

### Intentional local changes and partially shared files

A project uses a shared ESLint configuration but needs one rule to differ. That
exception should remain distinguishable from the shared settings; a developer
should also be able to recognise when it could benefit other projects.

In a dependent layer, the developer edits the complete ESLint configuration in
the workspace, not a patch file. The CLI reflects that exception as a
modification contribution represented by a patch. Likewise, adding a new project
file produces an addition, while removing an inherited file produces a deletion
represented by an empty deletion marker. The CLI renders the layer result into
the workspace; the repository records the layer's contributions instead of
committing that result again. An agent uses the same editing model.

ESLint's [native composition and overrides][eslint-overrides] are another valid
approach. The layer scenario values seeing existing settings and editing the
complete configuration in place while keeping local differences distinguishable;
the existence of a native override mechanism does not rule it out.

A related case is adopting a layer that adds an npm package dependency and script
to an existing `package.json`, or settings to `.gitignore` or `tsconfig.json`.
The file already contains the dependent layer's own choices, so whole-file
ownership does not explain which source governs each part.

The goal in both cases is to keep inherited content and the dependent layer's own
contributions clearly distinguishable, including when they affect the same file
in the layer result.

[github-templates]: https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-repository-from-a-template
[cookiecutter]: https://cookiecutter.readthedocs.io/en/stable/README.html
[copier]: https://copier.readthedocs.io/en/stable/updating/
[copier-creating]: https://copier.readthedocs.io/en/stable/creating/
[copier-versions]: https://copier.readthedocs.io/en/stable/generating/#templates-versions
[copier-multiple]: https://copier.readthedocs.io/en/stable/configuring/#applying-multiple-templates-to-the-same-subproject
[copier-hierarchies]: https://github.com/copier-org/copier/issues/934
[copier-inheritance-lifecycle]: https://github.com/copier-org/copier/issues/934#issuecomment-2899021408
[cruft]: https://cruft.github.io/cruft/
[hygen]: https://github.com/jondot/hygen#readme
[projen]: https://projen.io/docs/introduction/
[npm-package-files]: https://docs.npmjs.com/cli/v11/configuring-npm/package-json#files
[bitx-intro]: https://bit.dev/docs/intro
[bitx-units]: https://bit.dev/docs/units
[bitx-contracts]: https://bit.dev/docs/contracts
[bitx-cloud]: https://bit.dev/docs/ci
[bit-classic]: https://bit.dev/docs/classic/intro
[bitx-fork]: https://bit.dev/cli/fork
[bitx-migration]: https://github.com/Cocycles/bitx/blob/main/docs/migration-guide.md
[bitx-repository]: https://github.com/Cocycles/bitx
[bitx-reviewed-commit]: https://github.com/Cocycles/bitx/commit/bd9008f1f0b3d2a71b474dd0c53afb479a557b93
[bitx-reviewed-release]: https://github.com/Cocycles/bitx/releases/tag/v0.1.0-beta.7
[hygen-reviewed-commit]: https://github.com/jondot/hygen/commit/26f76d8dede565b2bf38d0b9e9f3009ee2c8f9ae
[hygen-reviewed-release]: https://github.com/jondot/hygen/releases/tag/v6.2.11
[cruft-reviewed-commit]: https://github.com/cruft/cruft/commit/33f6b722fc6fe4b5d26a351e487372e5e4375ab2
[cruft-reviewed-release]: https://github.com/cruft/cruft/releases/tag/2.16.0
[cookiecutter-reviewed-commit]: https://github.com/cookiecutter/cookiecutter/commit/c88fbe921c97c58b65f1883ba90a0ab53cc91b34
[cookiecutter-reviewed-release]: https://github.com/cookiecutter/cookiecutter/releases/tag/v2.7.1
[copier-reviewed-commit]: https://github.com/copier-org/copier/commit/5d95bfaa3dc585d1d8f6ecabddace634c2c41e29
[copier-reviewed-release]: https://github.com/copier-org/copier/releases/tag/v9.19.1
[projen-reviewed-commit]: https://github.com/projen/projen/commit/c638770dcffca28039ae7d52cba16e2f438e80d2
[projen-reviewed-release]: https://github.com/projen/projen/releases/tag/v0.104.5
[eslint-config]: https://eslint.org/docs/latest/extend/shareable-configs
[eslint-overrides]: https://eslint.org/docs/latest/use/configure/configuration-files#extending-configurations
[typescript-extends]: https://www.typescriptlang.org/tsconfig/extends.html
[prettier-config]: https://prettier.io/docs/sharing-configurations
[pnpm-workspaces]: https://pnpm.io/workspaces
[turbo-workspaces]: https://turborepo.com/docs/crafting-your-repository/structuring-a-repository
[nx-overview]: https://nx.dev/docs/getting-started/intro
[nx-migrate]: https://nx.dev/docs/features/automate-updating-dependencies
[angular-update]: https://angular.dev/cli/update
[git-submodules]: https://git-scm.com/docs/git-submodule
[git-subtrees]: https://github.com/git/git/blob/master/contrib/subtree/git-subtree.adoc
[git-tags]: https://github.com/git/git/tags
[git-releases]: https://github.com/git/git/releases
[mrm]: https://github.com/sapegin/mrm
[mrm-tasks]: https://mrm.js.org/docs/making-tasks
[mrm-policy]: https://github.com/sapegin/mrm/blob/7cf2eb7562696a6881330d001c5d9fdb610bf1ef/Readme.md#contributing
[eslint-reviewed-commit]: https://github.com/eslint/eslint/commit/95e51a0518b15015304eca9844b3f64c1fc167ca
[eslint-reviewed-release]: https://github.com/eslint/eslint/releases/tag/v10.12.0
[typescript-reviewed-commit]: https://github.com/microsoft/TypeScript/commit/257e87406c6a8be277cb8cd5ef8d7b458a650390
[typescript-reviewed-release]: https://github.com/microsoft/TypeScript/releases/tag/v7.0.2
[prettier-reviewed-commit]: https://github.com/prettier/prettier/commit/f40d16101b6bc75f1b3d820b31257a90a4c976fc
[prettier-reviewed-release]: https://github.com/prettier/prettier/releases/tag/3.9.10
[pnpm-reviewed-commit]: https://github.com/pnpm/pnpm/commit/3a1a9b17974cfb689f990a976bbda23acd73fcac
[pnpm-reviewed-release]: https://github.com/pnpm/pnpm/releases/tag/v12.11.2
[turbo-reviewed-commit]: https://github.com/vercel/turborepo/commit/d5aeac9b216d691e5f00938f0915794932f0ff93
[turbo-reviewed-release]: https://github.com/vercel/turborepo/releases/tag/v2.11.8
[nx-reviewed-commit]: https://github.com/nrwl/nx/commit/a1ca38828e991e7e58ca141c3babd536200d69e8
[nx-reviewed-release]: https://github.com/nrwl/nx/releases/tag/23.3.0
[git-reviewed-commit]: https://github.com/git/git/commit/6de20f6092dcf9bdb1c8efe03db4b70c82b423dd
[angular-reviewed-commit]: https://github.com/angular/angular-cli/commit/2b5a9a620495b4c85bf5cfa3db39b632d88e6ca5
[angular-reviewed-release]: https://github.com/angular/angular-cli/releases/tag/v22.2.2
[mrm-reviewed-commit]: https://github.com/sapegin/mrm/commit/7cf2eb7562696a6881330d001c5d9fdb610bf1ef
[mrm-reviewed-release]: https://github.com/sapegin/mrm/releases/tag/mrm%404.1.22
