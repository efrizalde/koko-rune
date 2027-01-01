# Terminal r74 (parser interruptions and C1)

Lane `feat/r74-terminal` off main `1f92ca2` (judge koko
`4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at
`4dcaca7` (`writeInner`, `c1`, `csi`, `escape`,
`oscCommand`, `param`). No paint change, so no parity
snap.

## Gap fixed (`src/terminal.rs` only)

Rune scanned a whole escape sequence out of the chunk
(`escape_len`) before dispatching it, so anything
inside a sequence was swallowed or misparsed. v1 is a
per-char state machine; `scan_input` now mirrors it
and hands `apply_escape` only complete sequences,
carrying an incomplete tail across chunks:

1. **Interruptions.** CAN/SUB cancel any sequence
   (OSC discarded, join cleared); a control inside
   CSI/escape executes in place and the sequence
   still completes after it; ESC inside CSI cancels
   it, ESC inside OSC executes the OSC first; DEL
   inside a sequence is ignored and it continues.
   Controls inside OSC are dropped, not executed.
2. **String sequences.** DCS/SOS/PM/APC ignore
   everything, BEL included, until ESC/CAN/SUB/ST
   (Rune ended them at BEL and printed the rest).
   OSC content caps at v1's 65536 units instead of
   the whole sequence being dropped past 64 KiB.
3. **C1 controls.** U+009B/U+009D start CSI/OSC,
   U+0090/U+0098/U+009E/U+009F start an ignored
   string, U+009C is ST, and any other C1 executes
   as a control, discarding an OSC in progress
   (Rune swallowed C1 starters and printed their
   parameters as text). Join width follows v1:
   BEL-ended OSC clears it, ESC/ST-ended OSC keeps
   it for a following CSI `b`.
4. **CSI dispatch key.** `apply_csi` now keys on
   v1's prefix+intermediates+final, so `?J`/`?K`
   erase, `!p` soft-resets with a parameter, DA
   (`c`/`>c`) answers only parameter 0, and `T`
   scrolls down with extra parameters. A malformed
   CSI (second prefix, parameter byte after an
   intermediate) is discarded whole with the join
   kept, parameters cap at 32 as v1 `param`, and
   ESC `Z` is inert as v1 `escape` (Rune moved to
   the previous tab stop).

Test: `parser_interruptions_and_c1_match_v1_write_inner`
(CAN/SUB cancel, in-CSI control order incl. DSR,
ESC-in-CSI/OSC, string BEL, split chunks, OSC control
drop, C1 starters/ST/discard, malformed CSI, DEL,
`?J`, `!p` with parameter, DA gate, ESC `Z`).

## Verification

- Targeted fmt + test and clippy as reported in the
  lane return; full gates in CI. No parity snap:
  parser state, no paint change.

## Left (named, not hidden)

- Mouse row clamp in `src/rest.rs` still caps at
  `terminal::ROWS` (24) instead of the session's
  fitted rows, outside this lane's file, left for a
  dock/rest lane (carried from r68-r73).
- DECALN (`ESC #8`) still fills by printing `E`
  with the current pen and leaves the scroll
  margins standing; v1 fills cells directly with
  style 0 and resets the margins.
- Dark glyph-weight AA (shared text); header icon
  fringe (dock paint). SGR blink/overline unpainted,
  as v1 paints neither.
- Not release-ready: unsigned, no device test.
