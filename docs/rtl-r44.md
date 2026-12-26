# r44 RTL transcript prose (v1 9f61367 P2#8, #1875)

Lane `feat/rtl-r44` off origin/main b5e628e. Judge: v1
9f61367 — `packages/koko-client/src/textDirection.ts`
`majorityDirection`, `apps/gpuix/src/ui.tsx`
`proseDirectionStyle`, `transcript/kit.tsx` `Para`
(06c36bdd, PR #1875), delta docs/v1-9f61367-delta.md P2.8.

## What landed

- `src/transcript.rs::majority_rtl` — faithful port of v1
  `majorityDirection`: strong-letter majority over v1's
  exact RTL/LTR script ranges, weak digits (incl.
  Arabic-Indic) never decide, fenced code (backtick/tilde,
  unclosed runs to end, #1733), inline code, `$$…$$`
  display math, link targets, and bare URLs excluded.
  No letters / even split decides nothing.
- `prose()` (transcript paragraphs, list items, quotes —
  the rune `Para` analog): majority-RTL aligns
  `Align::End` (right edge of its own box, column never
  flips); LTR/undecided gets no added style, byte-identical
  layout to before. Headings, code, tables, user bubble,
  composer, requests cards untouched (v1 #1875 touched
  unclamped `Para` only; clamped/first-strong and requests
  RTL are separate owed slices).
- Seeded scene `transcript-rtl{,-dark}` (`seed_rtl`):
  Latin-led mostly-Arabic paragraph, Hebrew paragraph,
  mostly-English paragraph naming مرحبا (stays LTR),
  Arabic paragraph with a long inline-code command.
  No v1 ref captured for it yet — regression snap only,
  no parity % claimed; existing scenes unchanged (all-LTR
  seed prose).

## Tests

- `majority_rtl_follows_most_words_like_v1`: v1
  textDirection.test.ts majority cases verbatim (Arabic,
  Hebrew, Latin-led, code/URL/link/math/fence exclusions,
  tie/no-letter).
- `seed_rtl_paragraphs_classify_arabic_hebrew_latin`:
  [rtl, rtl, ltr, rtl].
- Scene paint asserted in
  `transcript_scenes_paint_turns_and_work_fold_toggles`.

## Owed / honest gaps

- Bidi glyph ordering/shaping is Rune's text engine, not
  this lane; snap judged by eye, font fallback for
  Arabic/Hebrew under Geist is whatever Rune picks.
- Clamped-paragraph first-strong RTL (v1
  `truncatedDirectionStyle`), requests-card prose RTL
  (#1484), composer-draft RTL: not in this slice.
- v1 ref capture for transcript-rtl at 9f61367 before any
  parity number.
