# Third-party notices

Hydragen's project license does not replace the applicable terms for third-party
material. This file preserves notices for OpenSpec content and Feather icons
included in this repository, plus the targeted Unicode dependency notice below;
it is not a complete notice bundle for compiled Hydragen releases.

The original [Hydragen icon](docs/assets/hydragen-icon.svg) is Leyton Blackler's
artwork, not third-party material. Its narrow
[support-badge permission](docs/brand.md#permission-to-use-the-icon-in-support-badges)
is separate from the third-party terms below and does not relicense Hydragen's
[GPL-3.0-or-later software](README.md#license).

## OpenSpec commands and skills

The OpenSpec-derived commands in `.opencode/commands/opsx-*.md` and skills in
`.opencode/skills/openspec-*/SKILL.md` are provided under the MIT License. Their
existing license metadata remains in place. The notice below comes from
[OpenSpec](https://github.com/Fission-AI/OpenSpec/blob/main/LICENSE) and matches
the installed OpenSpec 1.5.0 package used to generate these files.

```text
MIT License

Copyright (c) 2024 OpenSpec Contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Feather badge icons

The README's stars and sponsors badges use the star and heart icons from
Feather v4.29.2, pinned to commit
[`1b002399e8758fb2bccea4d07312dc9e0f43dcb8`](https://github.com/feathericons/feather/tree/1b002399e8758fb2bccea4d07312dc9e0f43dcb8).
The readable sources are retained in
[`docs/assets/feather/star.svg`](docs/assets/feather/star.svg) and
[`docs/assets/feather/heart.svg`](docs/assets/feather/heart.svg), from upstream
[`icons/star.svg`](https://github.com/feathericons/feather/blob/1b002399e8758fb2bccea4d07312dc9e0f43dcb8/icons/star.svg)
and
[`icons/heart.svg`](https://github.com/feathericons/feather/blob/1b002399e8758fb2bccea4d07312dc9e0f43dcb8/icons/heart.svg).

For each badge, the SVG's `fill="none"` is changed to `fill="white"` and
`stroke="currentColor"` to `stroke="white"`, without changing its geometry or
other attributes. The resulting SVG is Base64 encoded as a
`data:image/svg+xml;base64,` URI, then URL encoded for the badge's `logo` query
parameter.

The complete notice from the pinned upstream
[`LICENSE`](https://github.com/feathericons/feather/blob/1b002399e8758fb2bccea4d07312dc9e0f43dcb8/LICENSE)
follows:

```text
The MIT License (MIT)

Copyright (c) 2013-2023 Cole Bemis

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Cargo dependencies and compiled releases

Cargo downloads dependencies separately; their sources are not vendored in this
repository. Each dependency retains its own copyright and license terms. See
`Cargo.lock` for selected versions and the downloaded packages' license files
for their notices. A dependency's SPDX expression (its standardised license
identifier) can contain choices joined by `OR` and simultaneous obligations
joined by `AND`; choosing one branch does not remove other required notices.

Before distributing a compiled Hydragen release, review the dependencies actually
included for that release's targets and features, preserve their required notices,
and meet the GPL's corresponding-source requirements. Adding the project license
and this source-repository notice is not a substitute for that release review.

### Unicode data for directory-name suggestions

Directory-name suggestions use `unicode-normalization` **0.1.26**, whose
[package metadata](https://docs.rs/crate/unicode-normalization/0.1.26/source/Cargo.toml.orig)
declares `(MIT OR Apache-2.0) AND Unicode-3.0` and minimum Rust 1.36.
Its code offers the [MIT](https://docs.rs/crate/unicode-normalization/0.1.26/source/LICENSE-MIT)
or [Apache-2.0](https://docs.rs/crate/unicode-normalization/0.1.26/source/LICENSE-APACHE)
alternative; the Unicode notice is an additional obligation, not an alternative
to those code licenses.

The selected transitive dependency `tinyvec` **1.13.3** offers
`Zlib OR Apache-2.0 OR MIT` in its
[package metadata](https://docs.rs/crate/tinyvec/1.13.3/source/Cargo.toml.orig);
its [README](https://docs.rs/crate/tinyvec/1.13.3/source/README.md) states minimum
Rust 1.47. Its license texts are
[Zlib](https://docs.rs/crate/tinyvec/1.13.3/source/LICENSE-ZLIB.md),
[Apache-2.0](https://docs.rs/crate/tinyvec/1.13.3/source/LICENSE-APACHE.md), and
[MIT](https://docs.rs/crate/tinyvec/1.13.3/source/LICENSE-MIT.md).
Both packages are downloaded by Cargo, not vendored here. These targeted notices
do not complete the target- and feature-specific compiled-release review above.

The complete notice from `unicode-normalization` 0.1.26's
[`LICENSE-UNICODE`](https://docs.rs/crate/unicode-normalization/0.1.26/source/LICENSE-UNICODE)
follows:

```text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2023 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
```
