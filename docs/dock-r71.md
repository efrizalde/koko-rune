# Round 71 dock: archive/binary empty glyphs

Lane `feat/r71-dock`, base `5c0401f`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r70.md`
owed list ("Archive entry tooltip + empty glyph"),
v1 source at `4dcaca7` read as text via gh api
(`dock/Explorer.tsx` ArchiveListingView + binary arm,
`dock/parts.tsx` DockEmpty, `nav/glyphs.ts`).
No parity number vs `4dcaca7` claimed here.

## Gap

The empty-archive state painted a bare top-aligned
title ("Rune's binary pane paints no glyph yet"), and
the binary-file note painted a hand-rolled centred
column (px 20, body dim 0.62, not centre-aligned).
v1 paints both as `DockEmpty`: 20px glyph at muted
0.5, 13/500 title, optional 12px muted-0.65 centred
body, gap 8, px 32 — archive glyph (`N.archive`,
archive-02) with title only for an empty archive,
document glyph (`N.file`, file-02) with title + body
for a binary file ("the document glyph stays for a
file Koko could not list"). The port already had
`dock_empty` matching that geometry for other panes;
these two surfaces just never used it, and
`dock_empty` always painted a body label, so a
title-only state would have carried an empty row.

Archive entry rows also exposed only their
middle-truncated painted name; v1's `Tip` carries the
full breakable path (`breakablePath`: ZWSP after
`/` and `-`).

## Landed

- `dock_empty` skips the body child when empty (v1
  body is optional); existing callers all pass a body
  and are unchanged.
- Empty archive: `dock_empty("dock-archive-empty",
  &ARCHIVE, "This archive is empty", "")` — the
  existing crate `ARCHIVE` box glyph (same artwork
  family as archive-02), key unchanged.
- Binary note: `dock_empty("dock-file-binary",
  &DIFF, title, body)` — `DIFF` is the port's
  document glyph, key and copy unchanged; geometry
  now v1's (px 32, centred body at dim 0.65).
- Entry rows carry the full shown name as their
  accessible label, so a reader does not inherit the
  middle-truncation cut. This is not the visual
  hover `Tip`: Rune still has no tooltip substrate,
  so the hover itself remains owed, named below.
- Both surfaces paint only from live file data
  (no seeded archive/binary scene), so seeded parity
  frames are unchanged by construction.

## Owed still (named, not started)

- Archive entry visual hover tooltip (`Tip` +
  `breakablePath`, align start): needs a tooltip
  substrate; accessible label landed above.
- Tab menu Duplicate/Mute and Open in main, dock
  resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line (no content-search mode), group label in
  the files header (r68-r70 list, unchanged).
- Held-file "Open outside Koko" action on the
  binary note (v1 `openOutsideAction`): owed with
  the outside-open arm, noted at the call site.

Gate: `cargo fmt` applied to touched files;
targeted check/test result in the lane report.
CI on push is the full compile/clippy/test gate.
Not release-ready: unsigned, no device test.
