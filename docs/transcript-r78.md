# Transcript (r78)

v1 judge: `4dcaca7` v0.5.8. Owed from
`docs/transcript-r77.md`: code leftovers, details
leftovers (mid-line lifting/streaming tag-strip +
preview toggle + keyboard), TableBlock copy menu,
retry countdown, structured tool bodies,
math/mermaid/svg, footer glyph wiring, send-failed
card.

## Gap fixed this lane

Mid-line `<details>`/`<div>` lifting and the
streaming tag-strip, the first half of the details
leftovers. Before this lane only a line-start
`<details>` lifted (r71); one opened after prose
painted its tags as literal paragraph text, and an
unclosed one streaming in showed raw
`<details><summary>…` markup. Ported from v1 at
`4dcaca7` (`midLineHtmlOpen`, `stripHtmlBlockTags`,
and the mid-line branch of `splitSpecialBlocks` in
`packages/koko-client/src/specialFences.ts`), all
in `src/transcript.rs`:

- `mid_line_html_open`: the first `<details>`/`<div>`
  tag on a line lifts only with prose before it, not
  when escaped (`\<`) and not inside a code span
  (odd unescaped backtick count before it). A
  line-start or indented tag stays the r71 path.
- Closed mid-line details lifts exactly like a
  line-start one (summary/body/`open` via the
  existing parse, nested details deepen, fenced
  literal closes ignored); prose before it joins the
  paragraph it opened in, the tail after the close
  continues as prose.
- Closed mid-line div unwraps: before + inner +
  tail rejoin the prose segment they opened in and
  re-parse, so inner markdown blocks lift without
  splitting the paragraph before it; nested divs
  deepen (`details_close` generalized to the tag).
- Unclosed mid-line details/div (still streaming)
  drops its tags so arrived text stays visible:
  `strip_html_block_tags` removes
  details/div/summary tags, a `</summary>` reads as
  `: ` (its words stay a label), and later lines
  carrying those tags strip too until the block
  settles (`strippingHtmlTags`). A line-start
  unclosed details still stays prose with tags, as
  v1 and r71 have it.

Test: `mid_line_details_and_div_follow_v1`
(same-line and multi-line lift with before/tail,
div unwrap with inner list and nesting, unclosed
strip with summary colon across lines, code-span
and escaped no-lift, line-start/indented not
mid-line).

## Verification, honestly

- `rustfmt` on the touched file.
- Targeted test/clippy results are in the lane
  return; anything not finished there is not
  claimed here. CI is the final judge.
- No seeded parity frame contains a mid-line
  details/div, so no seeded frame moves and no
  parity number is claimed from this lane.

## Remaining, exactly

- Details leftovers: preview toggle + keyboard on
  the disclosure.
- Code leftovers: unwrapped horizontal scroll,
  Enter/Space + focus ring on the toggles,
  copied-check swap, run-in-terminal action, find
  jumping into a hidden chunk expanding it (v1
  `expandCode`), chunked paint in preview
  surfaces, diff full-patch dialog.
- Everything else from r77's remaining list
  stands: TableBlock copy menu, retry live
  countdown, `ToolPreviewBody` structured bodies +
  result-card narrowing + View-raw/Terminal
  toggle + find re-windowing, math/mermaid/svg
  renderers, chat-link preview dialog width,
  footer fork/edit/pin/branch/regenerate wiring,
  send-failed card.
