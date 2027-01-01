# r80 find: Editor find Tip tooltips (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`apps/gpuix/src/dock/FileEditor.tsx` find bar. The
r79 remains named the editor find `Tip` tooltips as
absent, on the assumption no Rune tooltip primitive
was in use; one is — Rune `help`/`help_side`, already
carrying v1 Tips elsewhere (queue actions, machine
marks, project rows) — so the gap closes at the find
call sites, no hand-rolled overlay.

## Gap fixed

- **Four bottom Tips missing.** v1 wraps exactly
  four find-bar controls in `<Tip side="bottom">`:
  the replace toggle (label follows state,
  `Show replace` / `Hide replace`) and the three
  option toggles (`Match case`, `Whole word`,
  `Regex`). Ours painted the buttons with accessible
  labels only, so hover named nothing. The option
  toggles now carry `.help(name)` +
  `.help_side(Bottom)` in `find_option_btn` (the
  name already passed for the label is the Tip text,
  1:1), and the replace toggle carries the same
  state-following label as help at its call site.
- **Prev/next/close stay tipless.** v1 gives those
  three IconButtons no `Tip` wrapper, so none was
  added; `find_icon_btn` is unchanged and only the
  toggle call site opts in.

## Checked, already matching

- Accessible labels, pressed/expanded states, and
  keyboard stops from r77/r78 unchanged; help rides
  the same elements, so rest paint and seeded find
  frames are untouched (a tooltip paints on hover
  only, in neither seeded frame).
- Tip text equals the accessible label in all four
  cases, as in v1, where the same string feeds both
  `Tip label` and IconButton `label`.

## Verification

- `cargo fmt -- src/dock.rs` passed. Targeted
  check outcome recorded in the lane report; CI on
  the branch is the full gate.
- No parity re-measure; rest paint is unchanged and
  the change is hover-only, toward the v1 source.

## Remains

- Other dock `button` callers pair `Disabled`
  with an enabled `Ghost` (diff base pager, file
  table pager, artifacts refresh/publish, diff
  comment start): if each is a v1 ghost kit
  Button, its disabled state wants
  `GhostDisabled` too. That audit is the dock
  lane's surface; only the find caller is proven
  here (r79 remains).
- Kit IconButtons/Buttons outside dock still lack
  lit glyphs/labels where their helpers do not
  paint them; `kit_glyph_lights` and the dock
  helper pattern are there for that pass.
- Explorer search text mode and preview
  find-on-page still absent (r78 remains).
- Not release-ready: unsigned, Grope device test
  pending.
