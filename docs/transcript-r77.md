# Transcript (r77)

v1 judge: `4dcaca7` v0.5.8. Owed from
`docs/transcript-r76.md`: code leftovers (incl.
numbered tool rows), details leftovers, TableBlock
copy menu, retry countdown, structured tool bodies,
math/mermaid/svg, footer glyph wiring, send-failed
card.

## Gap fixed this lane

Numbered tool rows, the provider (OMP) tool-diff
form. Before this lane a tool diff in that form
painted through r76's patch body verbatim: every
row read `+123|code` / `-45|code` / ` 45|code`
with the prefix in the text, context rows plain
with no numbers, no sign column, no excerpt gaps.
Ported from v1 at `4dcaca7` (`numberedToolRows` in
`apps/gpuix/src/transcript/patchInfo.ts`, the
`single` paint in `DiffChunk.tsx`, `numberedDiff`
in `rows.tsx`, cases from `patchInfo.test.ts`):

- `numbered_tool_rows`: every line is a `diff `
  file line or `[ +-]<digits>|<text>`; anything
  else returns `None` and the caller paints the
  patch body as before (a unified patch, a bare
  `+line`). The prefix is stripped, table pipes in
  the text survive (`+51|| A | B |` paints
  `| A | B |`).
- Numbers: context and removals carry the old
  number, additions the new. A context row's new
  number is derived per excerpt — the base offset
  (new minus old at the excerpt start) is anchored
  by its first addition after a known old line, an
  unanchored excerpt reads as if nothing before it
  changed the count, and a jump in old numbers or
  a `diff ` line starts a new excerpt. The missing
  side is never inferred beyond that.
- Paint (tool diffs only, `numbered_tool` on
  `diff_block`; the git-diff preview and diff
  fences keep the patch body): both number columns
  at 7px per digit, at least 14px, sized once for
  the whole excerpt, gap5, pr5, then the 8px
  centred sign column (12px mono, `+` / U+2212 /
  blank, diff ink or textSecondary). An excerpt
  gap paints a 1px `borderLight` rule at mt4/mb4
  before its row. The gutter never drops for
  length (v1 provider rows bypass the 96-row
  batching); a `diff ` row carries no gutter.
- `DiffRow` gains `text`/`gap`/`sign` and its
  numbers become `i64` (the excerpt offset
  arithmetic is signed); patch rows fill them
  unset. No shared-file edit: the tool call site
  already lives in `src/transcript.rs`, and it
  passes `numbered_tool` only for `tool.diff`,
  never the git preview.

Not ported here, named not faked: v1 gates this
on `output.details.diff` being a string
(`numberedDiff`); Rune's `tool.diff` is the
closest existing field and the form check itself
rejects non-provider text, so no daemon call is
invented. Copy still copies the raw provider
text, as v1's Copy output does.

Base `21914ef`'s test build did not compile
(found by this lane's targeted test): a drafts
test borrowed `s` both ways and a `ThreadRow`
test initializer missed `child_started_at`. Both
fixed forward minimally in `src/main.rs` tests;
no behaviour change.

Test: `numbered_tool_rows_follow_v1` (both v1
`patchInfo.test.ts` excerpts verbatim: gutter
numbers, gap flags, stripped text, file-line
reset, and the two `None` fallbacks).

## Verification, honestly

- `rustfmt` on the touched file, then
  `cargo fmt --check` clean.
- Targeted test/clippy results are in the lane
  return; anything not finished there is not
  claimed here. CI is the final judge.
- No seeded parity frame contains a provider
  numbered tool diff (the seeded tool diff is a
  bare `-/+` edit, which still falls back), so no
  seeded frame moves and no parity number is
  claimed from this lane.

## Remaining, exactly

- Code leftovers: unwrapped horizontal scroll,
  Enter/Space + focus ring on the toggles,
  copied-check swap, run-in-terminal action, find
  jumping into a hidden chunk expanding it (v1
  `expandCode`), chunked paint in preview
  surfaces, diff full-patch dialog.
- Everything else from r76's remaining list
  stands: details mid-line lifting/streaming
  tag-strip + preview toggle + keyboard,
  TableBlock copy menu, retry live countdown,
  `ToolPreviewBody` structured bodies +
  result-card narrowing + View-raw/Terminal
  toggle + find re-windowing, math/mermaid/svg
  renderers, chat-link preview dialog width,
  footer fork/edit/pin/branch/regenerate wiring,
  send-failed card.
