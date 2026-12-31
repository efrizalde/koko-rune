# r68 find: output-viewer find + thread bar details (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8). Reference frames
`parity/r5/reference-4dcaca7/find-{dark,light}-1280x820.png`
(440 top-trailing card, "1 of 2", From/To date row,
"Showing 2 of 2", two result rows, first active) match
the seeded scene the bar already paints; no frame
change was needed this lane. Recent surface movement
is the r67 output viewer (`8f345f0`, `12218ad`,
`f1f7246`): `transcript/OutputView.tsx` is new in the
44e1640..4dcaca7 delta and owns Find while open
(`find/keys.ts` `registerOutputFind`, +8 lines, the
only `find/` change in the delta besides tests).
Thread find itself (`FindBar.tsx`, `store.ts`,
`model.ts`) is unchanged in the delta, so this lane
audited it against the current v1 source and the kit
it composes (`kit/Field.tsx`, `kit/SearchField.tsx`,
`kit/IconButton.tsx`, `kit/controls.ts`), plus
`dock/fileFind.ts` `findMatches` for the viewer.

## Gaps fixed

- **Output find prev/next never disabled.** v1:
  `disabled={!active}` — with an empty query or no
  matches the chevrons are dead (`textTertiary` fg,
  no hover, out of the tab order). Rune painted them
  enabled and hoverable; pressing did nothing.
  `icon_btn` now takes `disabled`, prev/next pass
  `active.is_none()`, glyph dims to the thread bar's
  dead-chevron ink.
- **Output find field geometry.** v1 is a kit
  `TextField` md: 28 high, radius 9, padding 10, ink
  field fill (light .04 / dark .06), no resting edge.
  Rune had 30 high, radius 8, `code_bg` fill and a
  permanent `borderLight` edge. Now md-exact.
- **Wrap toggle lost the active match.** v1's reveal
  effect depends on `wrap`, so flipping wrap
  re-scrolls to the active line (wrapped heights move
  it). Rune only flipped the flag. The toggle now
  re-reveals `active_line()`; unit test covers the
  helper (present and absent query).
- **Thread bar kit details.** Clear circle's label is
  v1 SearchField's "Clear search" (was "Clear find
  query"); the active result row keeps its fill under
  the pointer (v1 hovers only non-active rows; Rune
  lightened the active row to the hover wash); an
  invalid date's edge is kit `field.invalid`
  `#e02e2a` in both variants (was theme red
  `#ba2623`/`#fa423e`).

## Checked, already matching

- Thread bar vs `FindBar.tsx`/`store.ts`: count and
  "Showing" rules, held count through criteria edits,
  render cap 50 + Show more paging, step wrapping and
  page-boundary steps, close deletes the session,
  ⌘F focus+select, Enter/⇧Enter, Escape from query
  and date fields, role/when/snippet rows.
- Output find vs `OutputView.tsx`: count incl. the
  10000 cap "+", Enter steps forward (Shift+Enter too
  — v1 `onSubmit` ignores shift; not "fixed" to step
  back), Escape closes find only, query edit resets
  selection, ⌘F ownership and refocus, case-insensitive
  plain-text matches with CR-safe offsets.
- Find frames at 4dcaca7 differ from 44e1640 only
  outside the bar (chat-card metrics); the bar's own
  paint is unchanged.

## Remains

- Kit field focus/hover edges (1.5px accent edge +
  focus wash, hover ink edge) and the invalid date
  field's 3px red halo have no Rune field-shell
  equivalent yet; they belong to a kit-wide field
  pass, not this lane.
- No parity re-measure this lane; seeded find frame
  is unchanged by these fixes (all are live/hover/
  disabled states the frame does not paint).
- Not release-ready: unsigned, Grope device test
  pending.
