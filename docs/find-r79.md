# r79 find: Replace all ghost states (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`kit/Button.tsx`, `kit/controls.ts`, and
`dock/FileEditor.tsx` (Replace is primary sm,
Replace all is ghost sm, both
`disabled={!find.count}`). The r78 remains named
Replace all as the next find gap: its ghost label
never lit, because it rides the shared dock
`button` helper. Eye-diff of the find frames
(`parity/r5/reference-4dcaca7/find-{light,dark}`
vs `parity/find{,-dark}.png`, cropped to the
panel) shows the thread panel itself matching;
the frame residual lives in the sidebar and
transcript scroll offset, other lanes' surfaces.

## Gap fixed

- **Ghost label never lit.** v1 `Button` fg for a
  plain ghost is `hover ? text : ghost.fg` —
  pointer hover only, never keyboard focus
  (danger/accent ghosts keep their ink; the dock
  helper has neither). The dock `button` helper
  now paints that for every ghost it builds:
  `hover_group_pointer` on the button,
  `group_color(text)` on the label, the same
  mechanism the terminal find bar got in r78.
  Replace all lights; so do the other dock ghost
  kit buttons, which is the kit-wide behaviour
  r78 deferred, landed at the shared root rather
  than forked for find.
- **Disabled Replace all painted a pill.** v1
  `rest` for a disabled button is `disabled.bg`
  only when filled; a disabled ghost is
  transparent. Ours switched Replace all to the
  filled `Disabled` kind at zero matches, painting
  the wash pill v1 never shows. New
  `ButtonKind::GhostDisabled`: transparent fill,
  disabled label ink, used by Replace all.
- **Disabled buttons washed on hover.** v1 gives
  a disabled Button no hover/active paint at all.
  The helper attached hover/press washes to every
  kind, so disabled Replace and Replace all both
  reacted under the pointer. Washes now attach
  only while enabled.

## Checked, already matching

- Rest inks and fills for enabled kinds
  unchanged; the only rest-paint change is the
  zero-match Replace all losing its pill, toward
  v1. Seeded frames with matches standing hold.
- Keyboard stops and focus rings from r77
  unchanged; lighting is pointer-only, so a
  keyboard-focused Replace all keeps its ghost
  ink under the ring, as v1 does.

## Verification

- `button_and_field_fills_match_the_52d4680_previews_refs`
  extended: `GhostDisabled` fill is transparent
  in both themes.
- `cargo fmt -- src/dock.rs` passed. Targeted
  test/clippy outcome recorded in the lane report;
  CI on the branch is the full gate.
- No parity re-measure; enabled rest paint is
  unchanged and the disabled change is toward the
  v1 source, not a seeded frame state.

## Remains

- Other dock `button` callers pair `Disabled`
  with an enabled `Ghost` (diff base pager, file
  table pager, artifacts refresh/publish, diff
  comment start): if each is a v1 ghost kit
  Button, its disabled state wants
  `GhostDisabled` too. That audit is the dock
  lane's surface; only the find caller is proven
  here.
- Kit IconButtons/Buttons outside dock still lack
  lit glyphs/labels where their helpers do not
  paint them; `kit_glyph_lights` and this helper
  pattern are there for that pass.
- Editor find Tip tooltips (replace toggle,
  Aa/ab/.*) still absent; no Rune tooltip
  primitive in use yet, and a hand-rolled overlay
  wants its own pass.
- Explorer search text mode and preview
  find-on-page still absent (r78 remains).
- Not release-ready: unsigned, Grope device test
  pending.
