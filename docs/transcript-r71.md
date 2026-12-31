# Transcript (r71)

v1 judge: `4dcaca7` v0.5.8. Owed from
`docs/transcript-r70.md`: TableBlock copy menu,
retry countdown, structured tool bodies, details/
math/mermaid/svg, footer glyph wiring, code wrap
toggle, send-failed card.

## Gap fixed this lane

Markdown `<details>` disclosures, owed since r68.
Before this lane a closed details block painted as
raw prose lines (`<details>`, `<summary>…`, body,
`</details>` all visible, nothing collapsible).
Ported from v1 at `4dcaca7`
(`packages/koko-client/src/specialFences.ts`
`splitSpecialBlocks`/`findDetailsClose`/
`parseDetailsInner`/`cleanSummary`, `DetailsBlock`
in `apps/gpuix/src/transcript/markdown.tsx`):

- Parse (`src/transcript.rs`): a closed top-level
  line-start `<details>` (≤3 leading spaces,
  case-insensitive) lifts to `Block::Details`;
  nested details deepen and literal close tags
  inside fenced examples are ignored
  (`details_close`/`fence_marker`); an unclosed
  block stays prose so streaming text renders until
  it closes. Summary is the first `<summary>` with
  tags stripped, the five named entities decoded in
  one pass, whitespace collapsed, empty/absent
  reading "Details"; body is the rest with blank
  edge lines trimmed; the `open` attribute (bare or
  valued) is the default. Text after the close tag
  re-parses as markdown, as v1's prose tail.
- Paint: CODE-radius shell, borderLight rim, ink
  0.025 well; toggle row pl10/pr12/py7/gap6 with a
  14px muted chevron (right closed, down open) and
  the summary at 14/500 full ink; open body
  pl/pr12, pt2/pb10, re-parsed as markdown at the
  10.4 block margin.
- Toggle: reader state keyed by content
  (summary/body lengths + FNV hash, v1's row-state
  key shape) in `State.details_open`
  (`src/main.rs`, additive field + default only),
  threaded through `block_el` from `turn_el`.
  Preview surfaces (`markdown_el`: dock file
  preview, Pal consult) carry no row state, so
  there a block paints its `open` default and the
  toggle has no press — named here, not faked.

Test: `details_blocks_parse_summary_body_and_open`
(summary cleaning + one-pass entities, open
attribute, empty-summary default, same-line close
+ tail, nesting, fence-literal close, unclosed
stays prose, lookalike/indented tags, `open`
word-boundary).

## Verification, honestly

- `cargo fmt` on the touched files; targeted
  check/test results are in the lane return. Full
  clippy/test gates run in CI: the box is 1.5
  shared CPUs with 12 lanes parallel.
- No seeded parity frame contains a details block,
  so no parity number moves or is claimed; the
  paint follows the v1 source metrics above.

## Remaining, exactly

- Details leftovers: mid-line `<details>`/`<div>`
  lifting and the streaming tag-strip (v1
  `midLineHtmlOpen`/`stripHtmlBlockTags`), toggle
  press + keyboard in preview surfaces, Enter/Space
  key handling on the toggle (v1 `onKeyDown`).
- Everything else from r70's remaining list stands:
  TableBlock copy menu, retry live countdown,
  `ToolPreviewBody` structured bodies + result-card
  narrowing + View-raw/Terminal toggle + find
  re-windowing, math/mermaid/svg renderers,
  chat-link preview dialog width, footer
  fork/edit/pin/branch/regenerate wiring,
  code-fence wrap toggle, send-failed card.
