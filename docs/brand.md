# Hydragen: the name, domain, and icon

## The name

The name **Hydragen** draws on **Hydratic**, the organisation namespace under which
the project is developed.

The **-gen** ending reflects the system's generative nature: combining reusable
[layers](../GLOSSARY.md#layer)—projects or collections of code, configuration, and
other files—with a layer's own additions, modifications, and deletions. This
produces the [layer result](../GLOSSARY.md#layer-result): the files and directories
a developer works with. It offers a starting point tailored to a project's
requirements rather than a static template, while keeping inherited content
connected to its sources as the project evolves.

The resemblance to **hydrogen**, the lightest and simplest chemical element,
expresses two [guiding values](../FOUNDATIONS.md#guiding-values): **performance**
through fast, resource-efficient operations, and **DX — Developer Experience**
through simplicity and ease of use.

## Project domain

The project maintainer registered `hydragen.dev` for Hydragen, as confirmed on
31 December 2026. It is a project-controlled domain, not an example or placeholder.

The compatibility-checking schemas and Python helper use
`https://hydragen.dev/schemas/…` as JSON Schema identifiers: names that let one
schema refer to another. The checker resolves these references to bundled local
schema files and refuses external retrieval. These identifiers do not require
DNS configuration or a running website.

Domain registration does not establish schema hosting. Publishing schemas at
those HTTPS addresses for editors or other external tools would require a
separate hosting setup; the current implementation does not depend on it.

## The molecule: connected layers

The icon depicts a stylised hydrogen molecule, **H₂**, with two circular atoms
joined by a diagonal bond. The atoms represent layers; the bond represents a
dependency, allowing one layer to build on another.

This expresses **granular reuse** and **reuse beyond setup**: combining the pieces
a project needs while preserving their connection to shared sources. The molecule
illustrates one relationship, not a two-layer limit or a requirement that layers
depend on each other in both directions.

## The inverted bond: seeing inside the result

The bond switches to the background colour inside each atom, creating a
cut-through appearance. It expresses **visibility and traceability**: seeing
inside the composed result to understand its dependency sources and versions,
and what the current layer adds, modifies, or deletes.

It also reflects **DRY — Don't Repeat Yourself**: shared content retains an
authoritative source rather than becoming independently maintained copies.

## Wordmark

The [Hydragen wordmark](assets/hydragen-wordmark.png) uses
[Allen Sans](https://www.1001fonts.com/allen-sans-font.html) by Ashani, a typeface
licensed under the SIL Open Font License 1.1. This repository includes the PNG
artwork, not font files. The font license applies to the font software; it does
not require artwork created with the font to use that license.

## Name and visual use

Use **Hydragen** for the product name in headings, branding, and prose, and
`hydragen` for the executable in commands such as `hydragen init`.

The CLI does not display logos or product/version banners. Guided sessions use
a concise operation sentence, such as `Add ../layer-a (layer-a) to layer-b`.
Ordinary one-shot commands report their result without an extra introduction. Explicit help and
version remain available. The artwork linked above remains the product's visual identity,
not a required terminal decoration.

The former braille banner is recorded in the historical
[CLI visual-identity design](../openspec/changes/archive/2026-10-19-define-cli-visual-identity/design.md).
