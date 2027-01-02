# Terminal r92 (backslash is no word separator)

Lane `feat/r92-terminal` off `8d5cb0b` (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/selection.ts` read as
text at `4dcaca7`. Selection only, no paint
change, so no parity snap; terminal was 94.89
at r81.

## Gap fixed (`src/terminal.rs` only)

The residual r90 named: r89 misread v1's
`WORD_SEPARATORS = ' ()[]{}\',"`'` — the `\'`
is an escaped quote, there is no backslash in
the set (xterm.js's default `wordSeparator`,
as v1's own comment says). Rune had added a
backslash separator, so double-clicking a
Windows path such as `C:\Users\grope\koko-rune`
selected one segment (`Users`, `grope`) where
v1 takes the whole run, backslashes included,
and a double click on a backslash itself
selected just it where v1 takes the run. The
constant now matches v1 character for
character; `word_range` needed no other change.

Test: `word_selection_backslash_is_no_separator_like_v1`
(whole path from a segment and from a
backslash, a real separator `'` still alone),
replacing r89's inverted test.

## Verification

- `rustfmt --edition 2024` on the touched file,
  clean. Committed and pushed before the test
  run, per lane rule.
- Targeted test after push (result recorded in
  the lane report; CI is the heavy gate).

## Left (named, not hidden)

- The suggested-command bar (v1 `suggestion.ts`
  + `terminal-suggestion`) is still absent: no
  marker registry, no bar, no key-ends clearing.
  It needs the transcript insert path threaded
  through, so it is its own slice.
- Notice naming has no machine name to append
  (r85). Dark glyph-weight AA (shared text);
  header icon fringe (dock paint). SGR
  blink/overline unpainted, as v1 paints neither.
- Not release-ready: unsigned, no device test.
