# YAML layer manifests: migrating explicit tags

Hydragen's YAML parser refresh changes which explicit type tags are accepted in
`layer.yaml` and `layer.yml`. **Former local and legacy type aliases are now
rejected.** Ordinary untagged YAML does not need tags added.

A tag selects the type of a YAML value. Use standard tags such as `!!str` for a
string and `!!int` for an integer, or their expanded forms
`!<tag:yaml.org,2002:str>` and `!<tag:yaml.org,2002:int>`. These forms retain the
same meaning for quoted payloads: `!!int "42"` is a number, not a string.
The layer manifest's content rules still apply: for example, `name` must be a
valid string, not a number.

## Replace former aliases deliberately

Without custom tag directives, this formerly accepted input now fails:

```yaml
name: example
author: !str 123
hydragen: =0.0.1
extra: !int "0x2a"
```

Change it to:

```yaml
name: example
author: !!str 123
hydragen: =0.0.1
extra: !!int "0x2a"
```

The author stays the string `"123"` and `extra` stays the number `42`. Make the
same correction for local aliases such as `!bool`, `!float`, `!null`, `!seq`,
`!map`, and `!timestamp`. Legacy expanded identities such as
`!<tag:yaml.org,2002:!str>` also need correction: remove the extra `!` inside the
identity, producing `!<tag:yaml.org,2002:str>`.

Hydragen reports the rejected identity and its source location. Loading does not
rewrite the file; edit the tag yourself before retrying. A tag on an anchor
definition or mapping key follows the same rules as a tag on any other value.

## Custom handles: resolution determines meaning

A `%TAG` directive changes what a tag handle means. Hydragen checks the resulting
identity, not whether the source happens to start with `!` or `!!`. For example,
this is valid because `!int` resolves to the standard integer identity:

```yaml
%TAG ! tag:yaml.org,2002:
---
name: example
hydragen: =0.0.1
extra: !int "42"
```

Conversely, rebinding `!!` to a custom or legacy namespace does not make `!!int`
a standard integer tag. In a document with custom directives, the safest
correction is the expanded form:

```yaml
%TAG !! tag:example.invalid,2026:
---
name: example
hydragen: =0.0.1
extra: !<tag:yaml.org,2002:int> "42"
```

Expanded forms do not depend on the handle bindings. Other unsupported custom
tags remain rejected.

## Binary data and ordinary text

Binary tags remain unsupported, including standard `!!binary`, its expanded
identity, and former aliases such as `!binary`. If you intend to store text,
remove the binary tag and quote the intended text or use
`!<tag:yaml.org,2002:str>`. This stores that text literally; it does not decode
Base64.

Tag-like text inside quotes or block strings is not a tag and needs no migration:

```yaml
name: example
hydragen: =0.0.1
extra: "!int 42"
notes: |-
  !!str and !str are ordinary text here.
```

The migration does not relax integer bounds, duplicate-key checks, string-only
mapping keys, parser resource limits, or the shared
[layer manifest schema](../schemas/layer-manifest.schema.json).
