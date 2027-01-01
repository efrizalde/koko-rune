# r89 transcript — setext headings

Gap vs koko v1 pin `4dcaca7` (v0.5.8): setext headings
painted as prose. `Title\n===` joined into one
paragraph ("Title ===") and `Title\n---` split into
paragraph + rule, because `parse_blocks` only knew
ATX (`#`) headings (r88) and the exact `---`/`***`
rule.

v1 evidence: `apps/gpuix/src/transcript/markdown.tsx`
at `4dcaca7` guards a line whose next line matches
`/^ {0,3}(?:=+|-+)[ \t]*$/` as "a setext heading"
(line 313), leaving it to the native markdown
renderer, which sizes h1/h2 off the same
`HEADING_SCALE` / `headingSizes` r88 ported
(`native/markdown.ts`). So `=` underlines are h1,
`-` underlines h2, at most 3 leading spaces.

Port (`src/transcript.rs` only): `setext_level`
mirrors that regex; `parse_blocks` lifts a pending
paragraph into the existing `Block::Heading` when
the underline arrives (multi-line titles join like
prose). A lone `---` still paints `Block::Rule`, a
lone `===` stays prose, and a 4-space indent is no
underline. No new paint code — the heading arm and
its v1 sizes already cover levels 1-2.

Test: `setext_headings_lift_like_v1` covers h1, h2
(multi-line), lone rule, lone `===`, 4-space indent,
and spaced/non-underline marks.
