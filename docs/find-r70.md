# r70 find: editor find field shell + goto blur (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8). This lane took the
r69 remains that belong to the editor find bar
itself: kit field focus/hover edges and go-to-line
blur-to-close, audited against `dock/FileEditor.tsx`
and the kit it composes (`kit/Field.tsx`
`FieldShell`, `kit/SearchField.tsx`,
`kit/controls.ts` `field` tokens), all unchanged in
the 44e1640..4dcaca7 delta for these surfaces.

## Gaps fixed

- **No focus paint.** v1 fields are kit TextFields:
  focused, the shell paints a 1.5px accent edge
  over the accent wash `acc(0.07)`
  (`field.focusWash`); Rune's find, replace, and
  go-to-line fields painted the resting fill with
  no edge in every state, so the focused field was
  indistinguishable but for its caret. Each field
  now tracks focus (`on_focus_change`) and paints
  through one `find_field_shell` helper.
- **No hover edge.** At rest v1 adds a 1px
  `field.hover` ink(0.10) edge on hover; suppressed
  while focused or invalid, where hover keeps the
  state's own edge. Rune had no hover paint on
  these shells (`hover_border`, paint-only inside
  the box like v1's inset shadow, so no layout
  shift).
- **Invalid precedence.** A bad pattern or range
  error keeps the 1px `field.invalid` `#e02e2a`
  edge over the focus edge while the focus wash
  stays, exactly v1's shadow/fill split; r69's
  invalid edge alone now composes with focus
  instead of being the only state.
- **Go-to-line blur stranded the bar.** v1 goto
  `onBlur` dismisses the bar, entry and range
  error with it; Rune kept it open until Escape
  or a good submit, so clicking back into the
  editor left a stale bar over it. Blur now closes
  it (`blur_file_goto`); submit/Escape close first,
  so their focus hand-off blur is a no-op.

## Checked, already matching

- Resting fill stays the dock's ref-measured
  `field_fill` (dark `#232323`, light ink 0.04);
  the helper reuses it rather than repainting the
  resting state.
- Find/replace/goto behavior otherwise untouched:
  clear circle, disabled prev/next, option tints,
  count, replace, goto parse/hint from r69.

## Verification

- Unit tests: `editor_find_field_shell_matches_kit_states`
  (rest/focus/invalid/hover precedence, both
  variants) and goto blur assertions in
  `editor_find_replace_and_goto_follow_v1` (blur
  dismisses a range-error bar; second blur no-op).
- `cargo fmt --check` on the touched file; full
  clippy/test gated via CI (1.5 shared CPUs, 12
  lanes parallel), not run locally this lane.
- No parity re-measure; the seeded scenes do not
  paint the editor find bar, and focus/hover are
  live states no seeded frame holds.

## Remains

- The invalid field's 3px red halo
  (`field.invalidRing` rgba(224,46,42,0.18)
  outline) has no Rune outline primitive in the
  pinned rev; a blurred shadow would not be the
  solid ring v1 paints, so it stays owed rather
  than approximated.
- Thread and output find fields still lack the
  same shell states (kit-wide pass, other files);
  the editor bar is the first surface on the
  helper's terms.
- Replace toggle `expanded` state: pinned Rune
  exposes `a11y_selected` but no expanded
  equivalent yet.
- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Not release-ready: unsigned, Grope device test
  pending.
