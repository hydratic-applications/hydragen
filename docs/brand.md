# Hydragen: the name and icon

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

## Support badge artwork and styles

A [Hydragen support badge](badges.md) displays a layer manifest's declared
Hydragen support, not proof of tested compatibility. Use the original
[Hydragen icon](assets/hydragen-icon.svg), created by Leyton Blackler, with its
geometry, transparent cut-throughs, and cyan `#15C8EB` fill unchanged.

The default Shields style is `flat`. All five native styles are supported:
`flat`, `flat-square`, `plastic`, `for-the-badge`, and `social`. Use standard
Shields typography and the label **Hydragen**, with white text and `#20262e`
for both label and value backgrounds where the native style honours them.
Both `labelColor` and `color` are needed to set the two backgrounds.
Link the badge to the [Hydragen repository](https://github.com/hydratic-applications/hydragen)
and use descriptive alt text such as `Declared Hydragen support`. Do not
manually duplicate the declaration in alt text, where it could become stale.

Native `social` retains its light split layout. The original cyan icon has lower
contrast there; this is an accepted limitation, not a reason to recolour it.
Native `for-the-badge` uppercases the label and value: for example,
`=1.0.0-rc.1+build.7` appears as `=1.0.0-RC.1+BUILD.7`. Prerelease case can affect
meaning, so choose a case-preserving style when the declaration contains letters.
There is no casing override.

### Permission to use the icon in support badges

Leyton Blackler, the icon's author, approved this permission:

> Leyton Blackler permits copying, displaying, and redistributing the Hydragen
> icon as part of a Hydragen support badge in public or private projects,
> regardless of the project's licence. No attribution notice is required. The
> badge must not imply endorsement, certification, or tested compatibility.
> This permission does not relicense Hydragen's software or grant rights to use
> the icon for unrelated branding.

This narrow permission covers the original icon in support badges, not all
artwork in the repository. Hydragen's software remains
[GPL-3.0-or-later](../README.md#license); third-party icons retain their own
terms in the [third-party notices](../THIRD_PARTY_NOTICES.md#feather-badge-icons).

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
