# Round 59 dock parity: shell edge painted the wrong token

Lane `feat/dockpar-r59`, base main `2d39651` (pin
`74e7be7`; refs `parity/dock/reference-a29d4c6`, app
code identical). Judge: CI `52266874120` snaps vs the
a29d4c6 dock refs, all 14 frames (7 panes x light/
dark), eye + pixel audit. Whole-frame dock stays the
worst surface (95.3293, editor-dark 94.48); dock-only
(x>=730) Δ8 is 96.28-99.40, editor-dark worst.

## Audit

- No geometry defect: dx/dy shift search over the dock
  region peaks at (0,0) on every frame checked; row
  diff spikes are text rows, not dividers.
- No flat paint-token mismatch >40px anywhere in the
  dock (locally-flat pixel pairs differing >8/255).
- Ink coverage snap/ref is within ~3% per frame
  (history-dark +10% is the selected-row fill crossing
  the ink threshold, eye-identical). Residual is the
  glyph phase/weight text-AA floor, as recorded.
- One real paint defect, under the Δ8 threshold: the
  dock shell edge (top y46, bottom y811, right x1271;
  left edge is the borderLight divider, already exact)
  painted `t.dim(0.10)` = #2c2c2c dark / #dad9d4 light
  where every ref paints #272727 / #d8d8d2 — the same
  `card_edge` the sidebar and content shells already
  use, exact on those panels in the same frames.
  1794 px/frame dark, 1802 px/frame light, all 14
  frames, Δ5 dark / Δ2 light. A visibly brighter frame
  edge than v1, invisible to the Δ8 metric.

## Landed

- `Tokens::card_edge()` accessor (like `border_light`
  / `page_edge`); dock shell border_sides now paints
  `t.card_edge()` instead of `t.dim(0.10)`. One line
  in `src/dock.rs`, accessor + guard test in
  `src/main.rs`.
- Test `card_edge_is_the_measured_shell_edge_not_dim_ten`:
  white 20/255 dark, black 26/255 light, neither equal
  to `dim(0.10)`.

## Honest measure

Δ5/Δ2 is inside the Δ8/255 tolerance, so the parity
percentage does not move: dock stays 95.3293 whole-
frame / editor-dark 94.48 vs a29d4c6 until a CI snap
run re-measures, and even then this fix claims no
points — it removes a wrong-token edge the metric
cannot see. Local gate: rustfmt clean on changed
files; no local build (memory-bound swarm), CI on
push is the compile/clippy/test gate.

## Owed still

- Text-AA floor is the dock residual (editor code
  densest). Front-matter internal dividers still paint
  `dim(0.10)` (dock.rs fm header/rows) — no seeded
  frame shows them, no evidence either way, left alone.
- Artifact preview webview, Notes page/gallery, dock
  resize (behaviors-left §5).

Not release-ready: unsigned, no device test.
