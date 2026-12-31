# Transcript (r68)

v1 judge: `4dcaca7` v0.5.8. Evidence:
`parity/transcript/reference-4dcaca7/` rich-bottom
frame, `docs/refs-4dcaca7.md` transcript/chatcards
sections, `docs/chat-cards-r67.md` (the unified-shell
pattern and its remaining list).

Already landed in r67, verified present on main
`ff431ce` and not redone: provider retry row clearing
once the retry lands (`clear_retry_notice`, tests at
`fold_retry_notice_clears_on_recovery_keeps_on_failure`),
limit-reset time named in thread (`TurnProblem` view
leading with the daemon-named reset), user bubble
px12/py9/r12/borderLight rim, code-fence `codeBar`
header, tool-result card on the unified shell,
OutputView.

## Gaps fixed this lane

The r67 remaining list named the bubble/markdown lane
for `diff_block` / `table` / `code_block` still
painting radius 8 / wash edges; the same wash-edge
residue sat on the other transcript cards. All now on
the feac857 unified shell (radius 12 via
`output_view::CARD_RADIUS`, 1px `borderLight` rim,
`codeSurface` well, clipped corners):

- `code_block`: rim + clip added (radius/fill/header
  were already converted); header copy glyph is now a
  real copy button copying the fence body (v1
  `CopyAction` unification), same 14px box, seeded
  paint unchanged.
- `diff_block`: radius 8 -> 12, rim + clip added.
- `table`: wash border/dividers -> `borderLight`,
  radius 12 + clip (header already `codeSurface`).
- Markdown rule and work-fold bottom rule: wash ->
  `borderLight`. Date separator: WavyLine metrics,
  gap 16 -> 12, rules `borderLight`.
- `TurnProblem` card: padding 14 -> 12, settings-card
  fill -> `codeSurface`, wash border -> `borderLight`.
- Attachment tile: radius 10 -> 12, wash border ->
  `borderLight` (media cards converge on 12).
- Footer copy actions wired: assistant footer copies
  the turn's answer, user hover footer copies the
  user's message (both were dead glyphs; v1 footers
  copy). Glyph boxes unchanged, so seeded geometry
  holds; the seeded previous-turn footer copies that
  turn's answer when present.

## Remaining, exactly

- Retry row live countdown: the daemon's settled
  words paint as-is; no deadline reaches `Turn`, so
  no ticking "retrying in Ns" yet.
- `ToolPreviewBody` structured bodies, result-card
  title/glyph narrowing by preview kind, View-raw /
  Terminal toggle, find re-windowing (`resultWindow`)
  — as recorded in `docs/chat-cards-r67.md`.
- Markdown suggestion/details blocks, math/mermaid/
  svg renderers, chat-link preview dialog width,
  TableBlock copy button: no Rune renderer/surface
  yet for the first three; table copy not added
  (no header bar to host it in the current table
  shape).
- Footer fork/edit/pin/branch/regenerate glyphs and
  the code-fence wrap toggle remain painted-only;
  wiring them needs the daemon calls / wrap state,
  not invented here.
- Send-failed card: no surface in Rune yet.
