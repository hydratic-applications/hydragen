# Author attribution and repository ownership

## Question and conclusion

Does an organisation-owned GitHub repository normally name the organisation as
`package.json` author, so that ownership should override existing author metadata?

The checked primary sources do not establish such a rule. Explicit individual,
team and organisation attribution are all established practice. Repository
ownership is useful context but is not a substitute for project attribution.
The selected ranking is a Hydragen relevance policy, not a claimed industry-wide
majority or an npm requirement to use organisations.

## Primary-source convention and tooling

Checked on 2026-10-22:

- [npm package.json: people fields](https://docs.npmjs.com/cli/v11/configuring-npm/package-json/#people-fields-author-contributors)
  describes author as one person and contributors as an array, separately from
  repository and maintainers. This explains the attribution distinction; actual
  team-name usage below means it is not evidence that organisation authors are
  forbidden.
- [npm initializer source](https://github.com/npm/init-package-json/blob/main/lib/default-input.js)
  prefers an existing package author, then configured author defaults. Remote
  inspection supplies the repository field, not the author. This is tooling
  precedent for respecting an explicit author before inferring one from hosting.
- [npm package creation guidance](https://docs.npmjs.com/creating-a-package-json-file/)
  documents optional author input/default configuration, not a rule equating
  GitHub ownership with author attribution.
- [npm registry metadata documentation](https://github.com/npm/registry/blob/main/docs/responses/package-metadata.md)
  distinguishes author metadata from maintainers with publishing permission and
  explains the version metadata used below.

These are dated observations of the linked sources, not a promise that their
default-branch content or current npm behaviour will never change.

## Illustrative public-project spot-check

Checked on 2026-10-22. Twelve established projects were selected by recognition
across libraries, frameworks and tools, not through a random or population-ranked
sampling method. Familiar open-source projects may overrepresent retained founder
attribution. Do not infer percentages for all npm packages, private company
repositories, or all GitHub organisations from these rows.

GitHub's public repository API (`GET /repos/{owner}/{repo}`, using the returned
`owner.type`) identified every listed owner as `Organization`.
Repository package files and the latest published metadata were inspected. The
table consistently uses exact-version **published package metadata**, because a
monorepo's private root package is not necessarily the published package. For
example, the [TypeScript root inspected](https://github.com/microsoft/TypeScript/blob/main/package.json)
had no author, while its published package names Microsoft. Author text below omits
contact details where only the name is relevant; it is not a proposal to normalize
stored author values.

| Package | GitHub repository | Published version | Author name / attribution | Primary metadata |
| --- | --- | --- | --- | --- |
| eslint | eslint/eslint | 10.13.0 | Nicholas C. Zakas — individual | [version](https://registry.npmjs.org/eslint/10.13.0) |
| webpack | webpack/webpack | 5.112.0 | Tobias Koppers @sokra — individual | [version](https://registry.npmjs.org/webpack/5.112.0) |
| rollup | rollup/rollup | 4.64.12 | Rich Harris — individual | [version](https://registry.npmjs.org/rollup/4.64.12) |
| vite | vitejs/vite | 8.3.5 | Evan You — individual | [version](https://registry.npmjs.org/vite/8.3.5) |
| vue | vuejs/core | 3.5.44 | Evan You — individual | [version](https://registry.npmjs.org/vue/3.5.44) |
| express | expressjs/express | 5.3.0 | TJ Holowaychuk — individual | [version](https://registry.npmjs.org/express/5.3.0) |
| axios | axios/axios | 1.20.0 | Matt Zabriskie — individual | [version](https://registry.npmjs.org/axios/1.20.0) |
| prettier | prettier/prettier | 3.9.10 | James Long — individual | [version](https://registry.npmjs.org/prettier/3.9.10) |
| @babel/core | babel/babel | 8.0.7 | The Babel Team — team | [version](https://registry.npmjs.org/%40babel%2Fcore/8.0.7) |
| typescript | microsoft/TypeScript | 7.0.2 | Microsoft Corp. — organisation | [version](https://registry.npmjs.org/typescript/7.0.2) |
| @angular/core | angular/angular | 22.2.3 | angular — project/team | [version](https://registry.npmjs.org/%40angular%2Fcore/22.2.3) |
| react | react/react | 19.3.1 | Author omitted | [version](https://registry.npmjs.org/react/19.3.1) |

This sample contains eight individual-named authors, three organisation/team-named
authors and one omission. It demonstrates several legitimate conventions; it does
not establish which is most common across the industry. React's repository URL
resolved to `react/react` when checked, rather than assuming its earlier location.

## Product reasoning

1. A directly declared author is evidence of a project's chosen attribution,
   whether it credits a person or organisation. Preserve it first.
2. Without that declaration, the repository's organisation is more specific to
   this project than the identity configured for whichever developer runs init.
   Offer it first when existing evidence corroborates that association.
3. Preserve alternatives and explicit acceptance of the prompt choice: hosting
   context does not prove who authored the layer, nor does npm package attribution
   necessarily settle who should be credited for a newly created layer.
4. Keep inference bounded to its field. A repository URL is not an author's
   website, membership is not proof of authorship, and a person's global email
   must not be silently reassigned to an organisation.

This reasoning supports the foundations' DX and performance values without
requiring a new statistical claim, semantic redefinition of author, API dependency,
or speculative framework for ranking every kind of metadata.
