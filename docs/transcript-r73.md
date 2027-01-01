# Transcript (r73)

v1 judge: `4dcaca7` v0.5.8. Owed from
`docs/transcript-r72.md`: code leftovers (incl.
Show more/less chunking), details leftovers,
TableBlock copy menu, retry countdown, structured
tool bodies, math/mermaid/svg, footer glyph wiring,
send-failed card.

## Gap fixed this lane

Long code-fence chunking (`CodeMore`). Before this
lane a fence of any length painted every line; v1
paints only the first piece until the reader
expands it. Ported from v1 at `4dcaca7`
(`lineChunks`/`codeMoreLabel`/`CodeMore`/
`CodeHeader` in
`apps/gpuix/src/transcript/markdown.tsx`, the code
row in `apps/gpuix/src/Transcript.tsx`, limits in
`apps/gpuix/src/shared/lib/toolResultText.ts`):

- `line_chunks`: pieces of at most 32 lines or 8192
  UTF-16 units; a piece ends after its 32nd newline
  when that newline is inside the char bound, else
  at the bound, never splitting a surrogate pair
  (v1's high-surrogate `end++`). Empty body is one
  empty piece, as v1.
- A multi-piece fence paints only the first piece,
  with v1's header ghost toggle (`Show more` /
  `Show less`, before the wrap toggle) and the
  footer `CodeMore` row: borderLight rule over a
  padding-4 stretch ghost button reading
  `Show N more line(s)`, or `Show remaining code`
  when the char bound cut through one line. Ghost
  sm metrics are the kit ones already in the tree
  (h24, px8, radius 8, 12/500 dim ink, wash
  hover/press).
- Expand state is per-fence reader state keyed by
  content (the r72 `code_key`) in
  `State.code_expanded` (`src/main.rs`, additive
  field + default only), threaded through
  `block_el` from `turn_el` and through nested
  details bodies. Short fences paint exactly as
  before (no header toggle, no footer), so seeded
  frames are unchanged.
- Preview surfaces (`markdown_el`) carry no row
  state, so there the whole fence paints and no
  toggle shows, named here, not faked.
- Diff fences are untouched: v1 chunks them under
  their own header (`InlineDiffHeader`), which
  this port does not paint yet. Suggestion fences
  likewise paint whole, as v1's `SuggestionBlock`
  has no chunking.

Test: `line_chunks_and_code_more_label_follow_v1`
(short/empty single piece, 40 lines → 32 + 8 with
the footer count, exactly-32 stays whole, 33rd
line reads "Show 1 more line", char-bound cut
through one line with a surrogate pair at the cut
rejoins exactly and reads "Show remaining code").

## Verification, honestly

- `cargo fmt` on the touched files.
- Targeted test/clippy/ohmyrust results are in the
  lane return; anything not finished there is not
  claimed here. CI is the final judge.
- No seeded parity frame contains a fence longer
  than one piece, and short-fence paint is
  unchanged, so no parity number moves or is
  claimed.

## Remaining, exactly

- Code leftovers: unwrapped horizontal scroll,
  the 24px `IconButton` hit box (glyph 13, radius
  8) for wrap/copy, Enter/Space on the toggles,
  diff-fence header with wrap-on default and its
  chunking/collapse, run-in-terminal action, find
  jumping into a hidden chunk expanding it (v1
  `expandCode`), chunked paint in preview
  surfaces.
- Everything else from r72's remaining list
  stands: details mid-line lifting/streaming
  tag-strip + preview toggle + keyboard, TableBlock
  copy menu, retry live countdown, `ToolPreviewBody`
  structured bodies + result-card narrowing +
  View-raw/Terminal toggle + find re-windowing,
  math/mermaid/svg renderers, chat-link preview
  dialog width, footer fork/edit/pin/branch/
  regenerate wiring, send-failed card.
