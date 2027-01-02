# r94 dock-editor — syntax tint follows the file language

Judge: koko v1 `4dcaca7` (v0.5.8). Frame: dock-editor
93.56 dark / 94.23 light vs `reference-4dcaca7` (r81
measure; the dock region itself measured 96.25 in r82,
the transcript backdrop drags the whole frame). Eye
check of the ref editor crop vs the committed snap:
layout, gutter, tab, breadcrumb, and the Rust highlight
classes already land on the ref — the remaining editor
divergence is the one r82 named as owed: v1 parses a
syntax document per language, the port painted every
file with its Rust-shaped tint. A `.ts` file (koko's own
source, the likeliest file opened in this dock) showed
`const`/`await`/`class` plain, single-quoted and
template strings plain, `#` comments in Python/TOML/
shell plain, and JSON keys indistinguishable from
values.

v1 evidence (pin `4dcaca7`, read via `gh api`):
`apps/gpuix/src/dock/FileEditor.tsx` hands `path` to
`createSyntaxDocument` and reparses on edit;
`apps/gpuix/src/native/syntax.tsx` `SyntaxSource` is
`{ text, language?, path? }` — language from the path,
Primer semantic classes (keyword / variable / constant /
entity / comment / string) as the seeded Rust ref shows.

Port (`src/dock.rs` only): `code_lang(path)` picks a
family from the extension — Rust, C-like, TypeScript/
JavaScript, Python/Ruby, Go, JSON, TOML/YAML/INI config,
shell, plain — and `highlight` takes it: per-family
keyword and constant sets, `//` vs `#` comments
(including trailing comments, which the old tint missed
in every language), per-family string quotes with
escapes honoured (`'it\'s ok'` is one span; Rust/Go char
literals coloured, lifetimes not), JSON keys in the
constant ink, TOML `key =` keys with `=` plain, shell
`$VAR`, decorators, class/struct definition names, and
bare parameters (`def handle(self, event)`) in the
parameter ink. Plain-text files paint no tint instead of
Rust classes. The live editor passes `dock.file_path`;
the read-only rows do the same; the seeded webhook scene
stays Rust, so no seeded parity number vs `4dcaca7` is
claimed from this lane — the seeded frame is unchanged
by construction.

Named deviation: this is still a per-line tint, not
v1's parsed syntax document — multi-line strings/block
comments, JSX/CSS/HTML grammars, and type-aware classes
remain owed, as r82 named.

Test: `highlight_follows_the_file_language` covers the
extension map, TS keywords/call/string/trailing comment,
class definition name, Python hash comment/bare
params/escaped single-quote string, Go `nil`, JSON
keys, TOML key with plain `=`, shell variable, plain
text unpainted, and Rust trailing comment/char literal/
lifetime. Existing Rust class tests unchanged.

Not release-ready: unsigned, no device test.
