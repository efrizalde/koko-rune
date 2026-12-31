# r69 find: editor find bar kit details (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8). The r68 lane closed
the output-viewer and thread bars; its remains were
kit-wide field shells. This lane audited the third
find bar, the file editor's (`dock/FileEditor.tsx`
find/replace/go-to-line over `dock/fileFind.ts`,
unchanged in the 44e1640..4dcaca7 delta), against
the kit it composes (`kit/SearchField.tsx`,
`kit/IconButton.tsx`, `kit/controls.ts`).

## Gaps fixed

- **No clear circle.** The editor field is a kit
  SearchField, so a non-empty query carries the
  trailing 16px clear circle ("Clear search"); the
  thread bar had it, the editor bar did not.
  Clicking clears the query and, as v1's
  `onChange('')` re-selects nothing, the count,
  index, and pattern error with it; options and
  replacement stand, focus stays in the field.
- **Prev/next never disabled.** v1:
  `disabled={!find.count}` — dead chevrons, no
  hover/press/tab stop, disabled ink. Rune painted
  them live and pressing re-ran the empty select.
  A labelled `find_icon_btn` (mirroring the thread
  bar's `find_btn`) now carries real disabled state
  for prev/next and the accessible names v1 sets on
  all four buttons (Previous/Next match, Close
  find, Show/Hide replace), which the dock's
  generic `icon_btn` never painted.
- **Close click stranded focus.** v1 `closeFind`
  hands focus back to the editor; Rune's Escape
  path did, the close button did not. It does now.
- **Option toggles had no active fill.** v1 kit
  IconButton `active` is accent ink on the
  accent-tint `iconButton.activeBg` (acc .11 light
  / .16 dark), kept under hover and press; Rune
  only recoloured the glyph. Off ink is now v1's:
  textTertiary for Aa/ab, textSecondary for `.*`
  (was one dim for all three), and `ab` carries
  its underline.
- **Invalid edges were theme red.** A bad pattern
  and a bad go-to-line entry paint kit
  `field.invalid` `#e02e2a` in both variants (the
  r68 date-field fix, same token), not `t.red`.
- **Go-to-line error stuck while editing.** v1
  goto `onChange` drops the range error, so the
  hint reads `Line {current} of {total}` again and
  the invalid edge clears; Rune kept both until
  the next submit. The tick now clears it on edit,
  like the find field's typing re-select.

## Checked, already matching

- Editor find vs `FileEditor.tsx`/`fileFind.ts`:
  selection-seeded query (<200, single line),
  typing/toggle re-select from the selection start,
  Enter/⇧Enter and ⌘G/⇧⌘G origins and wrapping,
  count incl. the 10000 "+", replace one/all as
  single buffer edits re-selecting after, replace
  row remembered across files (`replaceWasOpen`),
  read-only files get no bar, file switch closes
  both bars.
- Thread/output bars untouched this lane.

## Remains

- Kit field focus/hover edges and the invalid
  field's 3px red halo (r68 remains, kit-wide).
- Go-to-line blur-to-close and the replace
  toggle's expanded state have no Rune focus/
  disclosure equivalent yet.
- Preview find-on-page (`preview/FindBar.tsx`,
  #439) is still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- No parity re-measure this lane; the seeded
  scenes do not paint the editor find bar.
- Not release-ready: unsigned, Grope device test
  pending.
