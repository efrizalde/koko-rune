# Terminal r89 (word-selection backslash separator)

Lane `feat/r89-terminal` off `9a15932` (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/selection.ts` read as
text at `4dcaca7` (`WORD_SEPARATORS`,
`wordRange`). Selection only, no paint change,
so no parity snap; terminal was 94.89 at r81.

## Gap fixed (`src/terminal.rs` only)

Rune's `WORD_SEPARATORS` dropped the backslash
from v1's set (`' ()[]{}\\',"` + backtick in
TS, the `\\` being one backslash character).
Double-clicking a Windows path such as
`C:\Users\grope\koko-rune` therefore selected
the whole path as one word; v1 stops at each
backslash and selects one segment (`Users`,
`grope`), and a double click on the backslash
itself selects just it, like any other
separator. The constant now matches v1
character for character; `word_range` needed
no other change.

Test: `word_selection_backslash_separator_matches_v1`
(segment either side of a backslash, the
backslash alone).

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
- Write-failure notice (v1 `writeNotice.ts`):
  one toast per write outage, replacing the
  inline error line for writes. Rune still sets
  the inline `Terminal input failed: …` line on
  every settled failure; the toast surface
  lives outside this lane's ownership.
- Notice naming has no machine name to append
  (r85). Dark glyph-weight AA (shared text);
  header icon fringe (dock paint). SGR
  blink/overline unpainted, as v1 paints neither.
- Not release-ready: unsigned, no device test.
