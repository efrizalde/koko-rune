# Chat cards + output viewer (r67)

v1 judge: `feac857` "[desktop] feat(chat): edit pasted text and
unify chat cards and output viewers" + `95c64dd` "test(chat):
check Find ownership while viewing output", in the
`44e1640..4dcaca7` delta. Edit-pasted-text is the composer
lane; bubble/markdown surfaces are the transcript lane;
requests cards are the requests lane. This lane is the
desktop card/output half only.

## The pattern (recorded from the v1 patches)

One shell, applied file-by-file across ~40 transcript,
request, pal and coordinator cards:

- `CODE.radius` 10.4 -> **12**; every card/dialog radius
  converges on 12 (edited files, PR card, details block,
  suggestion block, MCP app, media cards, visual viewer
  16 -> 12, request tray 14 -> 12, dialogs).
- Card edge is **1px `borderLight`** in both variants —
  replaces `border`, dark-alpha-discounted hairlines
  (`alpha(borderLight, 0.55)`), and ink washes
  (`ink(t, 0.06..0.1)`).
- Card wells are **`codeSurface`** — replaces
  `buttonSecondary` and ink fills (thread audio/video,
  MCP stopped row, file/skill chips, send-failed card,
  page row, compaction bar).
- One header bar, **`codeBar(t)`**: flex, gap 6,
  min-height 38, padding 5/12/5/8, bottom `borderLight`
  hairline, no surface fill of its own. Adopted by code
  fences, inline diff, math, mermaid, svg, suggestion and
  tool-result headers (was min-height 40, gap 8, ad-hoc
  padding, sometimes a `surface` fill).
- Titles step up: dialog titles 15/600, card titles
  weight 600 (edited-files header, account card), header
  glyph 16px `textSecondary` (edited-files).
- Meta labels: 11px at 45% muted -> **12px
  `textSecondary`** (tool panel labels, messages label,
  turn footer meta with a left hairline divider).
- Disclosure tone: open = full `text`, closed =
  `textSecondary` (work run, history, idle compaction,
  rotation).
- Chips drop the pill: radius 999/10 -> 6/7, quieter
  fill, `focusVisible` 2px `link` outline offset 1
  (account notice, fork notice, pal turn cards, receipts,
  history/rotation rows, inline tokens, work-run row,
  file/skill chips). The Pal consultation chip becomes a
  plain 12px secondary label; its row becomes a card
  (padding 12, 1px border, radius 12) instead of a 2px
  left rule.
- Copy actions unify on `CopyAction` (labelled "Copy
  output" / "Copy diff" / "Copy all"); "Show full output"
  footer swaps its chevron for the expand glyph in
  `textSecondary`.
- Alert callout becomes a card: 1px alpha(color, .24)
  border, alpha(color, .05) fill, radius 12, padding 12,
  theme colors (`warning`, `prMerged`, `link`) instead of
  hardcoded hex; hook notice glyph takes `warning`,
  title full text weight 500. Request-record glyph takes
  tone colors (done green / pending warning); its code
  chips go `codeSurface`, h20, radius 6, 12px mono.
- Wavy line: row gap 16 -> 12, stroke 1.5 -> 1.25,
  rules `borderLight`. Conversation loading: column
  750 -> 736, skeleton bubble h54/r20 -> h44/r12.

## OutputView (new in v1, ported)

`transcript/OutputView.tsx` replaces the code arm of
`TextDetail`: tool output (rows.tsx expand + "Show full
output") and changed-file lists (Messages.tsx "Show all
N files") open a dialog instead of a chunked markdown
detail.

- Panel: radius 12, width `min(window-32, full ? window
  : 860)`; body height `min(window-86 (130 with find),
  full ? window : 540)`, floor 80, `codeSurface`.
- Header h48: title 15/600 truncated, meta
  "N line(s) · bytes" 12px secondary (hidden under a
  460px panel), find / wrap / copy-all / expand-restore
  / close icon buttons (active state on toggles).
- Find bar h44: autofocus field, "i of n" / "n+" at the
  10000 cap / "No matches", prev/next; Enter steps
  forward (wrapping), Escape closes find only. Matches
  are case-insensitive plain text over the original
  string (CRs kept, so Windows line endings never shift
  a hit); the active occurrence paints stronger and the
  list scrolls to its line.
- Body: one numbered list, gutter `26 + digits*8`
  right-aligned (active line full ink, rest tertiary),
  mono 13/21.125, wrap on by default; no-wrap sizes the
  list to gutter + 32 + columns*13*mono-advance and
  scrolls sideways. Only a bounded window mounts (100
  lines, 16 overscan) however long the output is.
- Find ownership (`95c64dd`): while the viewer is open
  it owns the thread's Find shortcut — the press
  opens/refocuses the viewer's find bar and the thread
  find bar never opens under it; closing hands the
  shortcut back.

Rune port: `src/output_view.rs` (model + overlay +
`code_bar` + `CARD_RADIUS`), `State.output_view`, root
Escape claim (find first, then viewer), Find ownership
in the `find-in-thread` arm (`src/rest.rs`), and the
tool-result card in member rows (`src/transcript.rs`):
codeBar header (glyph, "Tool output" 12/600, copy,
expand), 32-line/8192-char mono preview on the unified
shell, "Show full output" footer when more is hidden.
Unit tests mirror v1's `OutputView.test.tsx` model cases
(gutter counting, CRLF/emoji hit placement, bounded
window, find stepping) plus `formatBytes`.

Named deltas inside the port:

- No window size reaches `view`, so the panel is
  `w_full` capped at 860 (full = uncapped) inside 16px
  scrim padding, body h540 shrinking with an 80 floor
  (full = grow). The under-460px meta hide has no
  signal; the meta truncates with the title instead.
- The mounted window is spacer-based at the estimated
  21.125 line height (v1 `estimatedItemHeight`); wrapped
  lines can outgrow the estimate, so the scroll range
  is approximate while wrap is on.
- Syntax highlighting inside the viewer (v1 `<code>`
  with the cached code theme) is not ported; lines
  paint plain mono with find washes.
- The changed-files entry (Messages.tsx "Show all N
  files" -> viewer titled "Changed files") has no Rune
  surface yet: the edited-files card is still the seeded
  fixture card, with no real file list to expand.
- Tool-result card title/glyph are the generic
  "Tool output" + terminal/file glyph; v1 narrows both
  by structured preview kind (`previewTitle`, list /
  tests / command glyphs), and the card has no
  View-raw / Terminal toggle and no structured
  `ToolPreviewBody` body yet. Find-in-thread does not
  yet re-window the preview around an active match
  (`resultWindow` find arm).

## Converted in Rune this lane

- OutputView dialog + Find ownership (above).
- Tool-result card (rows.tsx) on the unified shell.
- Pal consultation row -> card, Pal chip -> plain label
  (`src/pal_consult.rs`).
- Edited-files card edge -> `borderLight`, header glyph
  16px secondary, title weight 600.
- Live work-run disclosure tone (open = full ink).

## Remaining, exactly

No distinct Rune renderer exists yet for these v1 card
types, so there was nothing to convert; each lands with
its own surface, on this shell:

- AccountNotice, AlertCallout, Compaction /
  IdleCompaction, ConversationLoading, ForkNotice,
  HistoryBlock, HookNotice, McpAppCard /
  McpAppFullscreen, OutsideChange, PageRow, PrCard,
  RequestRecord, Rotation, ThreadAudio, ThreadVideo,
  TurnProblem, Visual, WavyLine, ImageGallery,
  ThreadImage failure card, EditFromHere / ForkFromTurn
  dialogs, OutsideFileDialog, QuoteToolbar,
  ShareImageDialog, TableBlock copy button, Messages
  agent-result / sent-message cards, ToolPreviewBody
  structured bodies, coordinator AgentItem, pals
  PalTurnCards / Receipts chips.
- Send-failed card (Turn.tsx) and the turn-footer meta
  divider: no send-failed surface in Rune yet; footer
  is bubble-lane territory.

Owned by other lanes in this delta (not touched here):

- bubble.tsx / markdown.tsx equivalents: code-fence
  header on `codeBar`, CodeMore border, suggestion /
  details blocks, chat-link preview dialog 720 -> 820,
  MarkdownDetail radius, user bubble + footer.
  `diff_block` / `table` / `code_block` in
  `src/transcript.rs` still paint radius 8 / wash edges
  until that lane lands.
- requests/*: Card, CollapsedBar, AccountCards,
  Activity, ComposerTray, PlanStrip, Question,
  ScheduleCard, TypingHint, VisualAnswer, tray radius
  14 -> 12 + `ApprovalHide`.
- composer: edit-pasted-text and attachment preview.
- MathBlock / MermaidBlock / SvgBlock / InlineDiff
  headers adopt `codeBar` in v1; Rune has no math /
  mermaid / svg block renderer, and its inline diff is
  the shared `diff_block` above.
