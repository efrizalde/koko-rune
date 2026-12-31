# Terminal r72 (G0-G3 charsets and locking shifts)

Lane `feat/r72-terminal` off main `ea26ffd` (judge koko
`4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` and
`apps/gpuix/src/terminal/charsets.ts` read as text at
`4dcaca7` (`charsets`/`glevel`/`charset`, `escape`
designate + locking shifts, `privateMode` 2,
`softReset`, `saveCursor`/`restoreCursor`, `print`).
No paint change, so no parity snap.

## Gap fixed (`src/terminal.rs` only)

Rune modelled only DEC graphics in G0/G1 with a boolean
per slot; v1 carries four designated charsets, a locked
G-level, and a separate active charset:

1. **All `charsets.ts` tables.** `0` DEC (now including
   `b`/`c`/`d`/`e`/`h`/`i`, which Rune printed raw),
   `A`, `4`, `C`/`5`, `R`, `Q`, `K`, `Y`, `E`/`6`, `Z`,
   `H`/`7`, `=`; `B` is the identity set. A designate
   final with no table is ignored whole (Rune cleared
   the slot for any final but `0`). Mapping applies
   below DEL only, and a two-char mapping (`4` maps
   `[` to `ij`) is one cell of the first char's width,
   as v1 `print`.
2. **G2/G3 designate and locking shifts.** ESC `*`/`+`
   designate G2/G3, ESC `-`/`.`/`/` designate G1/G2/G3;
   ESC `n`/`}` lock G2, ESC `o`/`|` lock G3, ESC `~`
   locks G1, SO/SI lock G1/G0. Designating a slot
   updates the active charset only when that slot is
   the locked level. v1 has no single shifts (ESC
   `N`/`O` do nothing there), so none were added.
3. **Saved charset is the active set.** DECSC saves
   v1's `charset` itself and DECRC restores it without
   touching the G-level or slots; Rune wrote it back
   into the current slot, so a later SI/SO kept a
   charset v1 would have dropped (and vice versa).
   DECANM (`CSI ?2h`) clears every slot and re-reads
   the locked one, `CSI ?2l` re-reads it too; soft
   reset clears slots, level and active together.

Test: `charsets_g2_g3_locking_shifts_and_saved_active`
(G2/G3 designate + non-locked designate inertness,
locking shifts, `-`/`./` groups, unknown final ignored,
DEC `b`/`h`/`i`, Dutch `ij` cell, saved-active vs slot
restore with SI re-read, DECANM and soft-reset clears).

## Verification

- Targeted fmt + test and clippy as reported in the
  lane return; full gates in CI. No parity snap: VT
  charset state, no paint change.

## Left (named, not hidden)

- Mouse row clamp in `src/rest.rs` still caps at
  `terminal::ROWS` (24) instead of the session's
  fitted rows, outside this lane's file, left for a
  dock/rest lane (carried from r68-r71).
- CSI `b` repeats the raw last char through the
  current charset; v1 `repeatPreceding` reprints the
  cell text, so a charset change between the print
  and the repeat (or a two-char `ij` cell) differs.
- Dark glyph-weight AA (shared text); header icon
  fringe (dock paint). SGR blink/overline unpainted,
  as v1 paints neither.
- Not release-ready: unsigned, no device test.
