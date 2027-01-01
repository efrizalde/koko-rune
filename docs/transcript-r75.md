# Transcript (r75)

v1 judge: `4dcaca7` v0.5.8. Owed from
`docs/transcript-r74.md`: code leftovers (incl.
diff-fence header), details leftovers, TableBlock
copy menu, retry countdown, structured tool bodies,
math/mermaid/svg, footer glyph wiring, send-failed
card.

## Gap fixed this lane

The diff-fence header with wrap-on default and its
chunking/collapse. Before this lane a `diff` fence
painted bare rows — no header, no copy, no wrap
toggle, every line however long — and a `patch`
fence painted as ordinary code. Ported from v1 at
`4dcaca7` (`DiffFence` in
`apps/gpuix/src/transcript/markdown.tsx`,
`InlineDiffHeader` in
`apps/gpuix/src/transcript/InlineDiff.tsx`,
`patchSummary` in
`apps/gpuix/src/transcript/patchInfo.ts`,
`isDiffLanguage` in
`packages/koko-client/src/diffFence.ts`):

- `is_diff_language`: first whitespace token,
  case-insensitive, `diff` or `patch`.
- `patch_summary`: `+`/`-` counts with paired
  `--- `/`+++ ` headers excluded (an unpaired
  `--- ` stays a removal), the one touched file's
  basename + directory (`a/`/`b/` prefixes and tab
  stamps dropped, `/dev/null` naming the other
  side), `N files` for several, `Patch` for none.
- Header over the existing shell at `codeBar`
  metrics with pl6: collapse toggle row (chevron
  13 textSecondary, file glyph 15 link, name
  13/500, directory 12 tertiary, gap8, radius 6,
  hover wash, `Expand`/`Collapse <name>` label),
  green `+N` and red `−N` (U+2212) counts at 12,
  wrap `IconButton` (r74 box, active while
  wrapped) starting **on**, and Copy diff
  (13.5 glyph). Collapsed leaves the header
  alone: no rule, no body, no wrap button, copy
  stays.
- Chunking reuses r73's `line_chunks`/`CodeMore`:
  a multi-piece fence paints the first piece with
  the footer expand row; once expanded the header
  carries Show less (v1 has no header Show more
  on a diff). Wrap/expanded state rides the
  existing content-keyed maps; collapse is a new
  additive `State.diff_collapsed` field
  (`src/main.rs`, field + default + threading
  only), threaded through `block_el` from
  `turn_el` and nested details bodies. Preview
  surfaces (`markdown_el`) carry no row state, so
  there the fence paints whole, wrapped, open,
  toggles inert, as with code fences.
- Wrapped rows soft-wrap and grow; unwrapped rows
  keep the seeded fixed 19px truncate.

Not ported here, named not faked: the full-patch
dialog behind v1's expand (`diff-full`) button
with its hunk navigation, `DiffChunk` body
metrics/ink/gutters (13/21.125, green/red/muted
ink, tint 0.16/0.12 with the 2px edge, line-number
gutters — rows keep the seeded 12.5/19 paint),
copied-check swap, Enter/Space + focus ring on
the toggles, unwrapped horizontal scroll.

Test: `diff_fence_tag_and_patch_summary_follow_v1`
(tag forms, one-file counts/name/directory,
`/dev/null` deletion with tab stamp and unpaired
`---` removal, multi-file, bare patch).

## Verification, honestly

- `cargo fmt` on the touched files, then
  `cargo fmt --check` clean.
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
  surfaces, diff full-patch dialog + `DiffChunk`
  body metrics/ink/gutters.
- Everything else from r74's remaining list
  stands: details mid-line lifting/streaming
  tag-strip + preview toggle + keyboard,
  TableBlock copy menu, retry live countdown,
  `ToolPreviewBody` structured bodies +
  result-card narrowing + View-raw/Terminal
  toggle + find re-windowing, math/mermaid/svg
  renderers, chat-link preview dialog width,
  footer fork/edit/pin/branch/regenerate wiring,
  send-failed card.
