# Terminal r84 (PTY bytes decode as v1 Utf8ToUtf32)

Lane `feat/r84-terminal` off `03dc0db` (judge
koko `4dcaca7` v0.5.8 = pin). r83 left no named
terminal gap (shared glyph AA, dock fringe, and
blink/overline unpainted as in v1), so this picks
the next real divergence found auditing the
surface against v1. Evidence: v1
`apps/gpuix/src/terminal/utf8.ts` +
`utf8.test.ts` and `Terminal.tsx` (decoder
lifecycle) read as text at `4dcaca7`. Seeded
scenes feed no raw bytes, so no parity snap;
terminal was 94.89 at r81.

## Gap fixed (`src/terminal.rs` only)

Rune decoded PTY bytes lossily: every invalid
sequence painted U+FFFD, and a split sequence
was carried as a raw byte tail re-decoded with
the next chunk. v1 runs xterm.js's
`Utf8ToUtf32`, which drops instead of replacing:

- New `Utf8Decoder` ports v1 `decodeString`/
  `decode` exactly: a complete valid chunk takes
  the fast path with U+FEFF stripped; otherwise
  the stateful decoder drops invalid starters,
  stray continuations, overlong forms,
  surrogates, U+FEFF and code points past
  U+10FFFF, re-reading the byte after a dropped
  starter as its own start (v1's `i--` rewinds).
  A sequence split across chunks waits in the
  3-byte `interim`, including bytes consumed
  toward a completion that a short chunk leaves
  unfinished.
- The decoder is the session's, as in v1
  `Terminal.tsx` (one per pane effect, RIS on
  lag/reconnect written straight to the model):
  `reset_for_replay` no longer clears it and
  folds RIS through `push_text`, so a split
  sequence survives the reset and meets the
  replay's first bytes.

Test: `utf8_decoder_drops_invalid_like_v1`
(v1's invalid-byte cases, BOM in a valid chunk,
byte-at-a-time split, dropped bytes never
reaching the grid, interim surviving the replay
reset).

## Verification

- `rustfmt --edition 2024` on the touched file,
  clean. Committed and pushed before the test
  run, per lane rule.
- Targeted test and clippy after push (results
  recorded in the lane report; CI is the heavy
  gate).

## Left (named, not hidden)

- Dark glyph-weight AA (shared text); header
  icon fringe (dock paint). SGR blink/overline
  unpainted, as v1 paints neither.
- Not release-ready: unsigned, no device test.
