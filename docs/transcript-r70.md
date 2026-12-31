# Transcript (r70)

v1 judge: `4dcaca7` v0.5.8. Owed from
`docs/transcript-r69.md`: TableBlock copy menu,
retry countdown, structured tool bodies, suggestion/
details/math/mermaid/svg, footer glyph wiring, code
wrap toggle, send-failed card.

## Gap fixed this lane

The markdown `suggestion` fence, owed since r68 and
contained in `src/transcript.rs`. Before this lane a
` ```suggestion ` fence painted as an ordinary code
block headed `suggestion` (or `suggestion:12-14`),
body unprefixed on the plain code well. Ported 1:1
from v1 at `4dcaca7`
(`packages/koko-client/src/specialFences.ts`
`parseSuggestionTag`, `SuggestionBlock` in
`apps/gpuix/src/transcript/markdown.tsx`,
`diffTint`/`diffRunTheme` in `DiffChunk.tsx`,
`codeBar`/`CODE` in `kit.tsx`):

- `suggestion_range`: first whitespace token,
  case-insensitive; `suggestion` or
  `suggestion:<range>` (range kept as written,
  empty range is no range), anything else stays an
  ordinary fence.
- Header: the shared `codeBar` (38px, pl12/pr8,
  borderLight rule) naming `Suggested change` or
  `Suggested change (<range>)` in 12/18 mono 500,
  no wrap toggle (v1 has none here), copy button
  copying the raw code without the `+ ` prefixes.
- Body: every line prefixed `+ ` (empty body is
  one `+ ` line), px9.6/pt6/pb8 on the diff-add
  tint (green 0.16 dark / 0.12 light), green ink,
  13px mono at CODE line height 21.125,
  soft-wrapped as v1's `<code softWrap>`, on the
  unified shell (radius 12, borderLight rim,
  codeSurface well, clipped).

Test: `suggestion_fence_tag_title_and_lines`
(tag variants incl. case/range/empty/non-match,
title words, `+ ` lines incl. empty body, fence
reaching `parse_blocks` with its tag).

## Verification, honestly

- `cargo fmt -- --check src/transcript.rs` passes
  locally. No local clippy/test run: the box is
  1.5 shared CPUs with 12 lanes parallel, so
  clippy/test (incl. the new test) gate via CI,
  per the r70 landing rule. Other local checking
  was source-level: v1 files read at `4dcaca7`,
  diff reviewed against the existing `code_block`
  shell it mirrors.
- No seeded parity frame contains a suggestion
  fence, so no parity number moves or is claimed;
  the paint follows the v1 source metrics above.

## Remaining, exactly

- TableBlock copy menu (r69's remaining list):
  hover/focus-revealed 26px trigger, Markdown/CSV/
  HTML/Spreadsheet menu (`tableCopyPayload`
  serializers), copied-check swap, failure problem
  row. Needs hover/menu/copied state in `State`
  (`src/main.rs`), outside this lane's file scope.
- Everything else from r69's remaining list stands:
  retry live countdown, `ToolPreviewBody`
  structured bodies + result-card narrowing +
  View-raw/Terminal toggle + find re-windowing,
  markdown details blocks, math/mermaid/svg
  renderers, chat-link preview dialog width,
  footer fork/edit/pin/branch/regenerate wiring,
  code-fence wrap toggle, send-failed card.
