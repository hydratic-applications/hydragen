# Layer support badges

A Hydragen support badge displays the complete `hydragen` declaration from a
layer manifest, such as `>=1.0.0 <2.0.0`. This is the layer author's statement
about supported Hydragen versions—not the layer's release version,
certification, endorsement, or proof that a composition has been tested.

## What is available

**Local `repo check badge` and `repo refresh badge` are implemented.** They work
on an existing stored-text README badge. You can also construct a Shields URL
and insert it manually using the instructions below.

**Automatic installation is not available.** `hydragen repo install badge`
currently fails before repository inspection, writes, or remote changes.
Its install-only `--require-check` option does not activate enforcement.
The explicit-install and guided-init frontends are implemented and locally
verified. Production installation, reusable consistency CI, and optional
required-check configuration remain unavailable pending genuine published tooling
and a public tagged workflow identity; local verification does not establish
hosted CI execution or GitHub API acceptance.

There is no established exact published tool version or public tagged reusable
workflow SHA to install. Do not substitute a moving branch, an invented pin, or
an unpublished recipe. See the [distribution readiness record](../openspec/changes/add-layer-support-badges/distribution-readiness.md)
for dated observations and remaining evidence. Actual public/private image
rendering, production CI execution, and GitHub required-rule acceptance have not
been verified by the local implementation tests.

## Choose the image method

**Public source:** YAML (`layer.yaml`), YML (`layer.yml`), TOML (`layer.toml`),
and JSON (`layer.json`) can use Shields' respective `dynamic/yaml`,
`dynamic/yaml`, `dynamic/toml`, and `dynamic/json` routes with query
`$.hydragen`. Choose one explicit anonymously accessible raw file URL and branch
or ref. Shields does not discover the governing layer manifest, merge duplicate
files, validate Hydragen content, or follow whichever branch displays the README.

**Stored text:** Private/non-public repositories and public JSONC (`layer.jsonc`)
use `https://img.shields.io/static/v1`, with the complete decoded declaration in
the `message` parameter. General JSONC comments and trailing commas are not
strict JSON; do not advertise `dynamic/json` as a JSONC reader. Local
refresh/check decode all five filenames through Hydragen's shared validation.

Public source accessibility—not README visibility or the viewer's GitHub
login—determines whether Shields can fetch a file. A private README does not
forward the viewer's authentication to Shields.

Both methods need Shields when someone views the image. Stored-text URLs
disclose the declaration, icon, and presentation parameters to that service;
they need not identify the repository. Never include private source bytes or
URLs, credentials, signed tokens, or authenticated proxy URLs. These are not
offline private images, and no local badge SVG or renderer is needed.

### Manual Markdown setup

Use the [original icon](assets/hydragen-icon.svg), label `Hydragen`, and
alternative text `Declared Hydragen support`, linked to the Hydragen repository.
The icon is cyan `#15C8EB`, with unchanged geometry and transparent cut-throughs.
Use standard Shields typography and white text, with `20262e` for both `color`
and `labelColor` where the native style honours them.
See the [artwork permission](brand.md#permission-to-use-the-icon-in-support-badges);
adopting a badge does not change your project's software licence.

The following optional Python 3 helper prints complete, copyable Markdown;
it writes no files and makes no network requests. Run it from this Hydragen
checkout so it can read the maintained icon. Set the declaration exactly as
decoded from your layer manifest, or set a public raw source URL and its format.
The example declaration is illustrative, not a claim of tested support.

```sh
python3 - <<'PY'
import base64
from pathlib import Path
from urllib.parse import urlencode

declaration = ">=1.0.0 <2.0.0"  # Replace with your complete decoded declaration.
source = None                 # Or an anonymously accessible raw file URL.
format = "yaml"               # yaml, yml, toml, json, or jsonc
style = "flat"                # flat, flat-square, plastic, for-the-badge, social

icon = base64.b64encode(
    Path("docs/assets/hydragen-icon.svg").read_bytes()
).decode("ascii")
parameters = {
    "label": "Hydragen",
    "logo": "data:image/svg+xml;base64," + icon,
    "color": "20262e",
    "labelColor": "20262e",
    "style": style,
}
if source is None:
    route = "static/v1"
    parameters["message"] = declaration
else:
    routes = {"yaml": "yaml", "yml": "yaml", "toml": "toml", "json": "json"}
    if format not in routes:
        raise SystemExit("JSONC requires stored text: set source = None.")
    route = "dynamic/" + routes[format]
    parameters.update(url=source, query="$.hydragen")
image = "https://img.shields.io/" + route + "?" + urlencode(parameters)
print("[![Declared Hydragen support](" + image +
      ")](https://github.com/hydratic-applications/hydragen)")
PY
```

This helper assembles a URL, not a substitute for schema validation or evidence
that the source/ref exists. For stored text, run the local checker after pasting.
For dynamic delivery, review the exact public source/ref yourself; local
refresh/check do not validate dynamic badges.

Keep the printed query encoding intact: operators, spaces, and literal `+`
must survive decoding unchanged (`%2B` represents plus). In an HTML image
attribute, escape query separators as `&amp;`; ordinary Markdown uses `&`.
Do not manually repeat the declaration in alt text, where it could become stale.

### Styles and display limitations

Choose the helper's `style` value from these five native Shields styles:

- `flat`: the default, case-preserving presentation.
- `flat-square`: case-preserving, square corners.
- `plastic`: case-preserving, native raised/glossy presentation.
- `for-the-badge`: native uppercase label and value. For example,
  `=1.0.0-rc.1+build.7` displays as `=1.0.0-RC.1+BUILD.7`. Prerelease identifiers
  can be case-sensitive; prefer a case-preserving style when letters matter.
  There is no supported casing override.
- `social`: the native light split layout, with lower contrast for the original
  cyan icon. It does not promise the dark backgrounds of the other styles.

The helper can produce each style for your own preview. A successful local
check compares URL content, not rendered casing, contrast, or image availability.
This guide does not present unobserved remote images as verified previews.

### Public-source timing and failures

Use a raw URL with the intended owner, repository, explicit ref, and exact
filename. Do not assume the default branch is named `main`, or expect the README
branch to select the source. Publish that file yourself through your normal
commit/push workflow. A correctly selected future URL may show unavailable until
the file exists; its absence does not prove the repository is private.

Shields may cache images after source changes. Check the chosen source/ref and
anonymous accessibility before treating a stale or unavailable image as a
Hydragen problem. Do not replace an error with invented support text. Dynamic
badges need no copied-declaration checker or required-check rule.

## Check and refresh stored text locally

Run at the Git working-tree root containing the layer manifest. Ordinary
repositories and linked worktrees are supported; nested invocations do not
redirect to a parent.

```sh
hydragen repo check badge
hydragen repo refresh badge
hydragen repo check badge
```

Check compares one recognised stored-text README badge with the complete
declaration and never edits files. Stale, missing, ambiguous, or invalid targets
fail with a nonzero exit status. Refresh updates only the declaration in that
badge's URL, preserving its style, other parameters, and unrelated README bytes.
An already-current badge needs no rewrite. Neither command inserts a missing
badge, installs CI, checks enforcement, commits, or pushes.

Both commands are offline and prompt-free. Git only confirms the working-tree
root; no origin, credentials, visibility, or image service is inspected.
The layer manifest is fully validated, including source-defined question schemas,
but the reporting CLI need not fall within its declared supported versions.
Unknown content/schema features may still fail. Reporting is not permission to
bypass operational init/add compatibility checks.

After changing declared support, run refresh and check, then include the README
and layer manifest changes in the same PR. No automatic writer will repair them
after merge.

### Recognised targets and safety limits

A target is a real linked Markdown or supported HTML image with the maintained
Hydragen label, original icon, project link, and stored-text `static/v1` URL.
Code examples and comments are not targets; dynamic badges are not converted.
Equivalent URL encoding, query order, and HTML escaping do not themselves
make a declaration stale.

Discovery examines `.github/`, the repository root, then `docs/`, without
recursive scanning. Supported Markdown extensions are `md`, `markdown`,
`mdown`, `mkd`, `mkdn`, and `mdwn`, case-insensitively. GitHub's display-location
precedence does not hide a second real badge elsewhere: multiple candidates
can still be ambiguous. Unsupported occupied README formats prevent a unique
target claim rather than justify creating a competing README.

Correct unsupported nesting or a reference definition shared with unrelated
uses manually; refresh must not guess. The selected root layer manifest and
each README must be UTF-8 and at most 1 MiB. Discovery allows at most 512
immediate entries per location and 32 README candidates. URL/structural limits
can also cause explicit refusal. Unsafe paths and symlinked files or ancestors
are refused.

Before replacement, the operation rechecks the governing selection, candidates,
and observed bytes. Refresh preserves line endings and file permissions, using
a sibling staging file rather than in-place truncation. These observations
are not locks or an atomic transaction across files: a writer can still race the
last check, and abrupt termination can leave staging files. Bounded process
cleanup can report uncertainty, not a guarantee that every descendant exited.

## Installation design—production unavailable

**The installation frontends are implemented and locally verified, but the
production installation path remains unavailable.** This section describes their
behaviour once the distribution prerequisites are met, not commands you can use
for installation today. Do not rerun init to add a badge to an existing layer.
Once available, `hydragen repo install badge` provides later setup,
including after declining init's offer or adding an origin.

The implemented default-No guided-init offer follows Description and precedes
format. It applies only at a confirmed GitHub.com working-tree root with one safe
`origin`. The offer is omitted without Git or an origin, on other hosts
(including Enterprise, GitLab, and Azure DevOps), for flag-only init, or when
interaction is disabled.
Explicit installation instead reports an actionable error for ineligible context.
Visibility must have positive evidence; failed requests are not privacy evidence.
No login, account switch, extra permissions, or visibility change is authorised.

The shared installer can join an introductory Markdown/HTML badge
group, preserve alignment/title/presentation, or insert after a recognised title.
If no README exists, it may create root `README.md` with an evidenced title.
It must respect GitHub's `.github/`, root, then `docs/` display precedence.
Ambiguity must not produce filename/title/position menus or overwrite conflicts.

For uncertain placement, an explicit best-effort attempt may be offered where
supported, with duplicate-risk disclosure; it is not a force option. The manual
alternative completes disclosed managed setup first, then shows the snippet
and insertion intent. Clipboard copying is explicit and best effort, never
automatic or mandatory. Selectable text remains usable without desktop access.
Enter rechecks your edited README without overwriting it. Non-detection permits
retry or continuation with an unverified warning, not a claim of complete
insertion; a stored-text checker still fails until corrected. Cancellation after
writes must identify those writes and preserve manual edits.

Explicit install supplies installation intent, not blanket consent.
`--non-interactive`, CI, or a redirected standard stream disables questions,
not safety checks; unresolved required choices must fail before managed writes.
A complete plain repeat should be quiet, preserve recognised workflow pins, and
neither inspect nor claim remote enforcement health. Materially changed sources,
modes, or edited workflows require review, not silent migration.

## Planned read-only CI and optional enforcement

**No usable production recipe pin or installation is supplied here.** The
intended stored-text setup adds `.github/workflows/hydragen-badge.yml` calling
a public reusable recipe at a full SHA from a genuine tagged release. That
recipe selects an exact published Cargo tool version and runs
`hydragen repo check badge`. Packaged lockfile/toolchain behaviour needs actual
verification; `--locked` alone is not proof of reproducibility.

The planned checker is read-only: ordinary PR events without path-filter gaps,
default-branch pushes (all pushes are an acceptable superset), manual runs,
and merge-group events. It uses read-only contents permission, no inherited
secrets or persisted checkout credentials, and trusted tooling prepared outside
PR-controlled execution. It must not execute project scripts/actions or perform
corrective commits. Fork approvals, Actions allowlists, and organisation policies
still apply; installing YAML neither enables Actions nor proves execution.

Installing that caller is separate from making the check required on GitHub.
The planned install-only `--require-check`, or a separate default-No interactive
decision, authorises a narrow additive default-branch rule after local setup.
It does not mean force, disable questions, or grant administration.
Refresh/check reject this option. There is no `--refresh-only` mode.

Enforcement needs an eligible GitHub plan, existing repository-scoped `gh`
authority including Administration write, necessary policy read access, and
usable Actions policies. Authentication alone is insufficient. No embedded
tokens, permission expansion, login, account change, or automatic Actions
enablement is a remedy. Public dynamic delivery has no copied-text check to
require; it must not silently switch modes to satisfy the flag.

The intended context is `Hydragen badge / Check declaration`, bound to GitHub
Actions' app identity, not an arbitrary workflow title. That binding does not
uniquely identify a workflow file or SHA: another Actions workflow can emit the
same context. Existing protections remain; no bypass, extra review rule, or
strict up-to-date requirement is added. The narrow branch-creation exception
permits initial creation, not later unchecked updates.

Required checks can constrain direct pushes as well as merges, even for
administrators without a bypass. The design allows one onboarding PR and
immediate configuration without requiring a previous successful run or second
PR. GitHub can still refuse the request, and a never-run or policy-blocked
check can block subsequent updates. Empty-repository runtime support and actual
API acceptance remain unverified; the creation exception alone proves neither.

Readback of an accepted rule establishes configuration, not successful workflow
execution. Remote failure after local writes must report partial completion;
uncertain creation needs inspection before retry, never blind repeated creation.
Omitting `--require-check` must not remove, inspect, or assert the health of
existing enforcement.

### Future maintenance and removal

Once genuine releases exist, review the tagged recipe and deliberately update
its full-SHA caller pin in a normal PR. The recipe controls the exact CLI version.
Ordinary repeats must preserve pins; no latest-version query, upgrade offer,
Dependabot setup, or automatic pin updater is part of this feature.

Before removing an installed checker, remove its required rule through normal
authorised GitHub administration so updates are not left waiting for a missing
check. There is no automatic teardown command. Preserve unrelated protections
and distinguish local file removal from remote rule removal.
