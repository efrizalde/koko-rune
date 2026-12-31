# Terminal r71 (saved cursor tracks scrollback)

Lane `feat/r71-terminal` off main `5c0401f` (judge koko
`4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at `4dcaca7`
(`saveCursor`/`restoreCursor`, `base`, `remember`,
`eraseDisplay` 3, `softReset`, `leaveAlternate`, CSI
`L`/`M`). No paint change, so no parity snap.

## Gap fixed (`src/terminal.rs` only)

The saved cursor was a plain screen row; v1 saves an
absolute row in the normal buffer:

1. **`base` + absolute saved row.** v1 `saveCursor`
   stores `base + y` (normal buffer; plain `y` in the
   alternate), `restoreCursor` subtracts the current
   `base`, clamped at 0. So DECSC, output scrolling
   into history, then DECRC lands on the same line,
   shifted up — Rune restored the same screen row,
   i.e. a different line. Rune now carries v1's
   `base`: `remember` increments it up to the 24,000
   history cap, ED 3 and RIS zero it, resize re-syncs
   it to `history.len()` and shifts the saved row by
   the reflow's net row change and any history trim
   (v1 `savedY` adjustments). Soft reset's saved row
   is `base` (screen top), not 0, so a restore after
   `CSI !p` homes instead of clamping from a stale
   absolute row.
2. **47/1047 leave kept the wrong cursor.** Rune
   restored the cursor position from before the
   alternate screen opened; v1 `leaveAlternate`
   touches no cursor — only 1049 saves/restores. The
   cursor now stays where the alternate screen left
   it (the dead `normal_cursor` field is deleted).
3. **IL/DL kept the column.** v1 CSI `L`/`M`
   restricts the cursor, is inert outside the scroll
   margins, and homes `x` to 0 after inserting or
   deleting lines. Rune kept the column, so the next
   print landed mid-line. Both finals now share the
   v1 path.

Test: `saved_cursor_tracks_scrollback_and_alt_leave_keeps_cursor`
(history/base counts, save-scroll-restore landing row,
soft-reset home with scrollback standing, ED 3 base
clear, 47 cursor carry vs 1049 restore, IL/DL home
and outside-margin inertness).

## Verification

- Targeted fmt + test as reported in the lane return;
  full gates in CI. No parity snap: VT cursor state,
  no paint change.

## Left (named, not hidden)

- Mouse row clamp in `src/rest.rs` still caps at
  `terminal::ROWS` (24) instead of the session's
  fitted rows — outside this lane's file, left for a
  dock/rest lane (carried from r68-r70).
- Saved charset restores into the current G-level
  slot; v1 restores the active charset object itself
  (G2/G3 designates and single shifts are also not
  modelled — only DEC G0/G1).
- Dark glyph-weight AA (shared text); header icon
  fringe (dock paint). SGR blink/overline unpainted,
  as v1 paints neither.
- Not release-ready: unsigned, no device test.
