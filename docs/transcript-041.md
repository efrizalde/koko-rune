# Transcript lane 041 — 8e4c057 framing + v1 12f9ba8 live work

Base: main `f527438`. Refs: `docs/refs-8e4c057.md`
(transcript 89.06, scene scroll framing). Delta source:
`docs/v1-12f9ba8-delta.md` (docs branch), verified against
v1 `cf90a56` / `eb888ba` patches + protocol `model.rs` at
`12f9ba8` via `gh api` (read-only, no clone).

## Framing (89.06 drop)

Eye-compare vs `rich-bottom-{light,dark}-1280x820.png`: the
8e4c057 ref is bottom-anchored — previous turn's
edited-files card rows 1..4 (top 59, 45px rows, bottom
194), its 9:15 footer, then the last turn whole (bubble
235, assistant ink 323, Edited 4 files card 371..610,
9:16 footer ink 623) and empty space to the composer.
The Rune snap framed the b482d8f tail (four plain turns,
no cards), so most of the frame disagreed.

- `Slice::Tail` now frames like the palette/dock tail at
  full column width: previous card rows 1..4 + footer +
  last turn with its edited-files card (seeded in
  `seed_transcript`).
- Edited-card header 54 -> 59 with hairline row dividers
  on the ref lines (371/430/475/520/565/610 in both
  transcript and dock refs), generated pill beside the
  file name (was right-aligned), Review chevron down.
  Tail geometry measured off the ref and iterated against
  CI snaps (prev card 59..194, bubble 235, assistant ink
  323, card 371..610, footer ink 623).
- Δ8 whole-frame vs 8e4c057 refs, CI snaps: transcript
  89.06 -> **92.90 light / 92.69 dark** (mean 92.80).
  Neighbours sharing the card: dock 7-tab mean 90.27 ->
  90.17, palette 92.72 -> 92.77, find 92.34 -> 91.98
  (find background card dividers cost more than they
  gain there; stated, not hidden). Eye: framing/geometry
  v1-like; remaining tells are glyph-pack colours
  (saturated sidebar/footer/card icons vs muted ref),
  the orange-ring file mark, and the missing Undo arrow
  — pre-existing, glyph lane territory.

## 12f9ba8 items

- **cf90a56 latest-turn working indicators** — fold now
  carries segment `running` (assistant `complete: false`),
  `end` (turn summary), `failed` (stop_reason error), and
  per-tool `complete`/`is_error`/name/input. Pure rule
  `turn_is_live`: only the latest turn paints working
  indicators, even when an older segment's end marker is
  missing; thread status names a latest turn whose user
  message scrolled off the loaded page. Older incomplete
  turns settle into the work fold (summary head), never
  live work. Live row paints in the work-fold slot:
  wrench + live label (or `Thinking` when nothing is in
  flight), `role="status"`.
- **eb888ba live work naming** — ported from shared
  `toolActivity.ts`/`workRun.ts`: present-tense verbs
  (Reading/Searching/Running/Editing/Writing/…), a queued
  read/search gives way to other work in flight so a slow
  command is named while it runs, `time`/`nice` wrappers
  are looked through (options, redirections, whole-strip
  bail on any unrecognized shape — the old label stands),
  interleaved with the older `sudo`/`rtk`/`command`/
  `timeout`/`env` strips, and a search limited to a file
  pattern names the pattern when there is no folder
  (structured `glob`/`include` and shell `-g`/`--glob`),
  folder scope rendered as basename. Tests carry the v1
  eb888ba cases.

## Owed, honestly

- Full v1 live surface is not this slice: `Working for
  {elapsed}` header with orbit loader, silence notice +
  Stop/interrupt, settled run-summary phrases
  (`Edited 2 files · read 3 files`), work hierarchy /
  disclosure density, and the rest of `toolActivity.ts`
  (2400 lines: approvals, chips, patch targets, native
  actions). The live row here names the running work;
  elapsed/stop/summary-phrase parity is owed with the
  live-work surface slice.
- Seeded checklist scene now paints the live `Thinking`
  row (running turn); no v1 ref for that scene, no Δ8
  claimed.
- Parity remains vs 8e4c057 refs, not 12f9ba8, until refs
  are re-captured at the new pin.
