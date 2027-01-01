# Transcript (r76)

v1 judge: `4dcaca7` v0.5.8. Owed from
`docs/transcript-r75.md`: code leftovers (incl.
`DiffChunk` body metrics/ink/gutters), details
leftovers, TableBlock copy menu, retry countdown,
structured tool bodies, math/mermaid/svg, footer
glyph wiring, send-failed card.

## Gap fixed this lane

The `DiffChunk` body under r75's diff-fence
header. Before this lane rows kept the seeded
12.5/19 paint: px10, py6, add rows on a fixed
`#00BC7D` wash at 0.13 with plain text ink,
remove rows red at 0.11, everything else dimmed
0.78, no line numbers, `---`/`+++` headers and
`@@` lines painted as removals/additions/context.
Ported from v1 at `4dcaca7` (`DiffChunk` in
`apps/gpuix/src/transcript/DiffChunk.tsx`,
`diffKinds` in
`packages/koko-client/src/diffFence.ts`,
`patchLines` in
`apps/gpuix/src/transcript/patchInfo.ts`):

- `diff_kind`: `@@` headers and git metadata
  (`diff `, `index <hex>`, file-mode/rename/copy
  lines, `Binary files `, `\ `) are hunk;
  `--- `/`+++ ` are hunk only as a pair, an
  unpaired `--- comment` stays a removal.
- `patch_rows`: a `@@ -a[,n] +b[,n] @@` header
  opens the old/new cursors, other metadata
  closes them (the `\ No newline` marker keeps
  them); context takes both numbers, a removal
  only the old, an addition only the new. The
  shown text paints whole or as the first chunk,
  so one pass numbers it (v1's per-chunk
  `patchOffsets` start cursors are not needed
  until chunks paint separately).
- Body paint: pt8, pb8 (pb0 on a chunked preview,
  which is not v1's last piece), rows 13/21.125
  mono at pl9.6/pr9.6; added/removed rows on the
  green/red tint at 0.16 dark / 0.12 light with
  matching ink and the 2px left edge inside
  pl7.6; hunk rows muted; context plain text
  ink. An empty fence still paints one blank row.
- Number gutters while the fence is at most 96
  rows and some row is numbered: two 35px
  right-aligned 11px mono columns (lh22,
  textSecondary), gap5, pr10. Past 96 rows v1
  batches unnumbered runs, so the gutter drops.

Not ported here, named not faked: the full-patch
dialog behind v1's expand (`diff-full`) button
with its hunk navigation, copied-check swap,
Enter/Space + focus ring on the toggles,
unwrapped horizontal scroll, numbered tool rows
(`numberedToolRows`, the `+123|` provider form —
tool diffs still paint through this same body
without the single-gutter sign column).

Test: `diff_rows_kinds_and_gutters_follow_v1`
(metadata/pair kinds, both/one-side numbers,
`\ No newline` keeping the cursors, metadata
closing them, unpaired `---` removal, hunk
cursor forms).

Base `a44d9e3` did not compile (found by this
lane's CI): r75's new `diff_block` signature
missed the tool-diff call site, a handoff-dialog
local named `row` shadowed `rune::row` in
`src/main.rs`, and a drafts test borrowed `s`
both ways. All three fixed forward minimally
here; the tool diff paints whole/wrapped/open
with inert toggles, as preview surfaces do.

## Verification, honestly

- `rustfmt` on the touched file.
- Targeted test/clippy/ohmyrust results are in
  the lane return; anything not finished there is
  not claimed here. CI is the final judge.
- No seeded parity frame contains a diff fence,
  so no seeded frame moves and no parity number
  is claimed from this lane.

## Remaining, exactly

- Code leftovers: unwrapped horizontal scroll,
  Enter/Space + focus ring on the toggles,
  copied-check swap, run-in-terminal action, find
  jumping into a hidden chunk expanding it (v1
  `expandCode`), chunked paint in preview
  surfaces, diff full-patch dialog, numbered
  tool rows.
- Everything else from r75's remaining list
  stands: details mid-line lifting/streaming
  tag-strip + preview toggle + keyboard,
  TableBlock copy menu, retry live countdown,
  `ToolPreviewBody` structured bodies +
  result-card narrowing + View-raw/Terminal
  toggle + find re-windowing, math/mermaid/svg
  renderers, chat-link preview dialog width,
  footer fork/edit/pin/branch/regenerate wiring,
  send-failed card.
