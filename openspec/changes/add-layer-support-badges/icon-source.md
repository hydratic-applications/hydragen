# Supplied icon input

The user supplied `hydragen-icon.svg` during badge exploration on 2026-12-29.
The SVG below preserves that input for implementation review without depending
on the original Downloads path. This is planning reference material, not a build
asset: implementation must add a maintained copy outside `openspec/` and must
never load this document from code or tests.

The input uses transparent cut-throughs and fill `#15C8EB`. During the design
interview, Leyton Blackler confirmed original authorship and approved narrow
badge-display/redistribution permission. See the
[recorded permission](design.md#record-the-authors-narrow-badge-artwork-permission).
This does not relicense Hydragen's software or permit unrelated branding.

```svg
<svg width="1024" height="1024" viewBox="0 0 1024 1024" fill="none" xmlns="http://www.w3.org/2000/svg">
<path d="M768 512C909.385 512 1024 626.615 1024 768C1024 909.385 909.385 1024 768 1024C626.615 1024 512 909.385 512 768C512 726.44 521.903 687.192 539.479 652.489L711.499 824.509C742.741 855.75 793.394 855.75 824.636 824.509C855.878 793.267 855.878 742.613 824.636 711.371L652.658 539.394C687.32 521.871 726.507 512 768 512ZM652.658 539.394C603.931 564.027 564.148 603.782 539.479 652.489L371.51 484.52C420.217 459.851 459.972 420.069 484.605 371.341L652.658 539.394ZM256 0C397.385 0 512 114.615 512 256C512 297.493 502.128 336.68 484.605 371.341L312.635 199.37C281.393 168.128 230.739 168.128 199.497 199.37C168.255 230.612 168.255 281.265 199.497 312.507L371.51 484.52C336.807 502.095 297.56 512 256 512C114.615 512 0 397.385 0 256C0 114.615 114.615 0 256 0Z" fill="#15C8EB"/>
</svg>
```
