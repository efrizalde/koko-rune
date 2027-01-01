# r76 find: invalid field halo (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), `kit/Field.tsx`
FieldShell + `kit/controls.ts` `field`, read via
`gh api`. The r75 remains listed the invalid
field's 3px red halo (`field.invalidRing`
rgba(224,46,42,0.18), outline width 3, offset 0)
as owed for lack of a Rune outline primitive.
The pinned Rune rev does expose one —
`El::outline(width, offset, color)`, a ring
outside the border box with CSS outline
semantics — so this lane closed it.

## Gap fixed

- **Invalid fields painted the red edge with no
  halo.** `field_shell` now carries `halo`:
  `hue(0xE02E2A).alpha(0.18)` while invalid,
  transparent while valid (v1 omits the outline
  then). The three invalid-capable find fields
  apply `.outline(3.0, 0.0, shell.halo)` on the
  shell row: the editor find field (bad pattern),
  the go-to-line field (range error), and the
  thread bar's From/To date fields (non-day) —
  the same condition that already painted the
  edge and, since r75, `aria-invalid`.

## Checked, already matching

- Halo color is theme-independent in v1
  (`invalidRing` is one rgba in both variants);
  the shell does not branch on dark/light.
- Valid fields paint as before (transparent
  outline), so seeded frames are untouched; no
  seeded frame holds an invalid find field.

## Verification

- `field_shell_matches_kit_states` extended:
  halo is the invalidRing color while invalid,
  transparent at rest and focused.
- `cargo fmt --check` on the touched files
  passed. No local cargo check/test claimed
  (1.5 shared CPUs, 12 lanes); CI on the branch
  is the gate, including that the pinned Rune
  exposes `outline` as read in its source.
- No parity re-measure; nothing valid-state
  painted changed.

## Remains

- Find controls are not keyboard stops: v1 kit
  IconButtons are `tabIndex 0` unless disabled
  (Enter/Space activate, `focusVisible` 2px
  accent outline, glyph lights on focus) and
  thread result/more rows are `tabIndex 0`
  Enter/Space buttons, but the app sets no
  `Cx::web_focus` and the find buttons/rows carry
  no `focusable(true)`/`press_on_return()`/
  `focus_ring(..)`. Next find lane.
- Other kit fields outside the find/search bars
  still lack shell states, `aria-invalid`, and
  now the halo; `field_shell` carries all three
  for that kit-wide pass, other lanes' files.
  Kit IconButtons outside the find bars likewise
  still lack pressed/expanded and keyboard stops.
- Explorer search text mode (v1 placeholder/label
  switch to "Search text…") still absent;
  explorer lane's surface.
- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Not release-ready: unsigned, Grope device test
  pending.
