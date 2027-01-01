# Transcript (r88)

v1 judge: `4dcaca7` v0.5.8.

## Gap fixed this lane

Heading levels: the port lifted only `# ` and
`## `, painting both at one 22/28 size, so a
`###` (or deeper) heading — the level assistant
answers reach for most — painted its hashes as
literal prose at 14px, and an h1 read smaller
than v1's. In v1 the native GFM renderer sizes
h1..h6 off the 14px chat text (`HEADING_SCALE`
[1.75, 1.55, 1.35, 1.2, 1.1, 1] in
`transcript/markdown.tsx`; `headingSizes` /
`headingLineHeights` in `native/markdown.ts`,
line height the size at 1.25, and the kit
metrics [24.5, 21.7, 18.9, 16.8] /
[30.6, 27.1, 23.6, 21] in `transcript/kit.tsx`).

Ported in `src/transcript.rs` only:

- `Block::Heading` carries its level; `atx_heading`
  reads CommonMark ATX (1-6 `#`, then space/tab or
  end of line, optional closing `#` run stripped),
  so `#5 bolt` and `####### x` stay prose and
  `## C#` keeps its hash.
- `heading_size` is v1's scale over 14px; paint
  uses size / size*1.25 at weight 700 as before.
  The seeded `## Root cause` moves 22/28 ->
  21.7/27.125, v1's own metrics.

Preview surfaces share `block_el`, so dock/PR/Pal
markdown headings size the same way, as in v1.

Test: `heading_levels_size_like_v1` (h1/h3/h6
lift, closing hashes strip, `#5`/`#######`/`C#`
stay prose, scale values exact); the existing
blocks test now pins level 2.

## Verification, honestly

- Targeted check/test results are in the lane
  return; CI is the final judge.
- No parity number is claimed from this lane.

## Remaining, exactly

- Setext (`===`/`---` underline) headings still
  stay prose; heading edge margins (1.1em above,
  .35em below, collapsed) still ride the uniform
  block gap.
- Everything else from r87's remaining list
  stands: code leftovers (unwrapped horizontal
  scroll, run-in-terminal action, diff full-patch
  dialog), TableBlock copy menu, `ToolPreviewBody`
  structured bodies + result-card narrowing +
  View-raw/Terminal toggle + find re-windowing,
  math/mermaid/svg renderers, chat-link preview
  dialog width, footer fork/edit/pin/branch/
  regenerate wiring, send-failed card.
