# r78 find: lit glyphs on hover/focus (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`kit/IconButton.tsx`
(`lit = (hover || focused) && !disabled`;
`fg = disabled ? disabled.fg : active ?
activeFg : color ? color : lit || secondary ?
text : iconSecondary`; text children leave `fg`
unused), `kit/Button.tsx` (ghost label
`hover ? text : ghost.fg` — hover only, never
focused), and the find callers
(`dock/FileEditor.tsx`, `find/FindBar.tsx`,
`transcript/OutputView.tsx`,
`terminal/Terminal.tsx`). The r77 remains named
this as the next find gap: glyphs never lit,
because Rune paints hover fill only and no
per-surface focused state was threaded.

## Gap fixed

- **No find glyph lit on hover or keyboard
  focus.** Rune already carries the mechanism:
  `hover_group` on the button lights for pointer
  hover and keyboard focus, `group_color` on the
  glyph paints the lit ink, and
  `hover_group_pointer` is the pointer-only form.
  No focused-button state needed. A shared
  `kit_glyph_lights(disabled, active, overridden)`
  in `src/main.rs`, beside `kit_keyboard_stop`,
  holds v1's precedence; each surface adds the
  group only while the glyph may light, so
  disabled/active/overridden glyphs cannot light
  under any pointer or focus state.
- **Editor find bar** (`src/dock.rs`):
  `find_icon_btn` lights prev/next/close and the
  closed replace toggle; the open toggle keeps
  its accent `color` override unlit. The
  Aa/ab/.* option toggles are v1 text children
  with fixed label ink and correctly stay unlit.
- **Thread find bar** (`src/rest.rs`): `find_btn`
  lights prev/next/close while enabled.
- **Terminal find bar** (`src/rest.rs`): the
  ghost previous/next/Close kit Buttons light
  their labels on hover only, via
  `hover_group_pointer`, as v1 `Button` does.
- **Output viewer** (`src/output_view.rs`): the
  shared header/find `icon_btn` lights while
  neither active nor disabled (active toggles
  and dead prev/next stay in their inks).

## Checked, already matching

- Rest inks, hover/press washes, active tint,
  and disabled ink unchanged; nothing paints
  differently at rest, so seeded frames hold.
- v1 lights on any focus (a click's focus keeps
  the glyph lit after the pointer leaves);
  Rune's group lights on keyboard focus. The
  click-then-leave residue is the one known
  delta, shared with the focus ring's
  keyboard-only paint.

## Verification

- `kit_glyph_lights_only_unoverridden_rest_ink`
  added beside the `kit_focus_ring` test:
  lights only when not disabled, active, or
  colour-overridden.
- `cargo fmt` on touched files, then `--check`:
  passed. No local cargo check/test claimed
  (1.5 shared CPUs, 12 lanes compiling); CI on
  the branch is the gate, including that the
  pinned Rune exposes `hover_group`/
  `hover_group_pointer`/`group_color` as read
  in its source (rev `8ed148e`,
  `crates/rune-el/src/el/visuals/interaction.rs`).
- No parity re-measure; nothing painted at rest
  changed.

## Remains

- Editor Replace all is a v1 ghost kit Button
  whose label lights on hover only; it rides
  the shared dock `button` helper, so lighting
  it belongs to a kit-wide Button pass, not a
  find-local edit. Kit IconButtons/Buttons
  outside the find bars likewise still lack lit
  glyphs, keyboard stops, and the focus ring;
  `kit_keyboard_stop`, `kit_focus_ring`, and
  `kit_glyph_lights` are there for that pass,
  other lanes' files.
- Explorer search text mode (v1 placeholder/label
  switch to "Search text…") still absent;
  explorer lane's surface.
- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Not release-ready: unsigned, Grope device test
  pending.
