# Canonical whole-file output

## Direction

The user explicitly wants Hydragen to own presentation of the complete layer
manifest. Do not preserve hand-edited layout or create compatibility branches for
older generated output. Preserve configuration values, not whitespace, comments,
quoting or physical member order. The earlier section-preserving draft was
rejected before implementation.

## Draft implementation boundary

A shared encoder receives the validated complete decoded configuration and the
chosen destination format. It writes deterministic readable output, reparses it
with the established decoder, and proves exact decoded equality before any write.
Init and add share the policy. Arrays keep their meaningful order; extra fields
and source-authored schema aliases remain data, not normalized or discarded.

Use canonical LF and a final newline. JSON and JSONC use two-space pretty JSON;
JSON is a valid JSONC subset, so comments are not retained. YAML/YML use native
block collections with safe scalar serialization. TOML 1.1 uses the standard
document pretty serializer: native assignments, regular tables/arrays of tables
where applicable, and its standard pretty array policy (multiline arrays with
four-space indentation when there are at least two values; empty/singleton
arrays may remain compact). Its public value serializer
cannot pretty-print inline tables, so do not retain inline objects merely to
imitate other formats' physical field order. Existing representability limits remain.
Null or other unsupported TOML values fail before staging, not silently coerce.

Preferred root order is `$schema`, `name`, `author`, `description`, `dependencies`,
`questions`, `answers`, then additional fields in lexical order. Author known
fields use name/email/url then extras. Other object keys are deterministic
lexical order. For TOML, value assignments precede child table sections at every
object/table level: apply preferred or lexical order within each native syntax
group, rather than across value/table boundaries. Emit root author as a
table when it is an object. Root description/dependencies remain root values,
never fields accidentally placed inside author. Use standard serializer-owned
scope and quoting, not a handwritten TOML emitter. This is an output convention,
not an input validity restriction.
No array is sorted. Format choice is unchanged and is not inferred from a
dependency's source format or an answer file.

## Formatting-only operations and safety

After complete successful add verification and answer collection, prepare the
complete canonical candidate even for semantic repeats. If bytes differ, atomically
replace the selected destination layer manifest using the existing permission,
sync, cleanup and reporting rules. If bytes are already canonical and no values
changed, do not stage or write. A formatting-only update must be reported as a
real update, not as no changes needed. Existing dependency/answer additions keep
their accurate completion messages.

Help/version, parser failures, failed operational/content validation and deliberate
cancellation remain no-write paths. Read-only dependency loading does not acquire
formatting side effects. Do not rewrite dependency sources, answer-input files or
external demos. No standalone formatter command or validate/fix policy is introduced.

## Validation plan

Replace obsolete compact-output/source-preservation assertions with independent
full expected canonical output and exact data checks. Cover all five filenames,
extra fields, authored aliases, nested/falsy/empty/special-key/multiline values,
array order, comments discarded, CRLF normalization, canonical idempotence,
formatting-only updates, unchanged canonical repeats and safe representability
refusals. Preserve atomic replacement, permission, cancellation and truthful
post-write failure tests. No old-layout compatibility fixtures are required;
ordinary compact inputs remain useful normalization test cases.

The canonical whole-file strategy and two-lane implementation plan passed
independent review. The native TOML serializer mechanism and public editor API
were confirmed before implementation; no custom TOML pretty grammar is needed.
