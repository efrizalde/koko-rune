# Transcript (r81)

v1 judge: `4dcaca7` v0.5.8.

## Gap fixed this lane

Find jumping into a hidden code chunk: r80's
remaining list named "find jumping into a hidden
chunk expanding it (v1 `expandCode`)". In v1,
`findRowIndex` (`find/jump.ts`) returns the code
header row with `expand` when the active match sits
past the fence's shown first chunk, and
`useFindJump` calls `expandCode` before placing:
the fence opens `expanded: true, collapsed: false`
so the marked match exists to reveal. The port
painted only the first chunk regardless, so a jump
into lines past it landed on the `CodeMore` footer
with no active highlight to scroll to — and worse,
the hidden matches never counted in `FindPaint`, so
every later match in the turn painted one
occurrence off from the active index counted over
the whole answer.

Ported in `src/transcript.rs` only:

- `FindPaint::active_in_hidden` / `skip_hidden`:
  line-by-line match counting (as the body paints),
  whether the active occurrence sits in a fence's
  hidden part, and counting hidden matches
  unpainted so later occurrences keep their numbers.
- `code_block`: an active match past the first
  `line_chunks` piece opens the fence (header reads
  Show less, `CodeMore` footer gone, active match
  keyed for the reveal); otherwise the hidden
  chunk's matches are skipped-counted.
- `diff_block`: same for its hidden chunk, and a
  collapsed diff opens expanded + uncollapsed when
  the active match is anywhere in its body (v1's
  header row is all that exists while collapsed);
  a still-collapsed diff skip-counts its body.

One honest difference: v1 writes the expansion to
reader state, so the fence stays open after the
jump until Show less; the port derives it from the
active match, so stepping past the fence (or
closing find) folds it back to the reader's stored
state. Persisting it needs the reveal path
(`jump_to_target`, called from `rest.rs`) to carry
the code-state maps, which is outside this lane's
transcript-only surface. No paint changes at rest:
without an active match in a hidden chunk every
frame paints as before, so seeded parity frames
are untouched.

## Verification, honestly

- Targeted check/clippy/test results are in the
  lane return; CI is the final judge.
- No parity number is claimed from this lane.

## Remaining, exactly

- Details leftovers: preview toggle.
- Code leftovers: unwrapped horizontal scroll,
  copied-check swap, run-in-terminal action,
  chunked paint in preview surfaces, diff
  full-patch dialog, persisted `expandCode`
  expansion (above).
- Everything else from r80's remaining list
  stands: TableBlock copy menu, retry live
  countdown, `ToolPreviewBody` structured bodies +
  result-card narrowing + View-raw/Terminal
  toggle + find re-windowing, math/mermaid/svg
  renderers, chat-link preview dialog width,
  footer fork/edit/pin/branch/regenerate wiring,
  send-failed card.
