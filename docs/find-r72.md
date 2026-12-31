# r72 find: terminal find bar kit shell (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`terminal/Terminal.tsx` (the scrollback search bar),
`terminal/screenReader.ts` (`terminalSearchSpoken`),
and the kit it composes (`kit/Field.tsx` `TextField`
md, `kit/controls.ts` `field` + `CONTROL.sm`). This
lane took the r71 remains naming the terminal find
field: it was the last find bar painting a bare
input with no shell at all.

## Gaps fixed

- **No field shell.** v1's field is a kit TextField
  md growing over the row: 28 high, radius 9,
  padding 10, kit `field.bg` (ink 0.04 light / 0.06
  dark) at rest, the 1.5px accent edge over the
  `acc(0.07)` focus wash when focused, a 1px
  `field.hover` ink(0.10) edge on hover at rest.
  Rune painted the raw text input on the pane fill
  in every state, so the bar read as loose text and
  the focused field was indistinguishable but for
  its caret. The field now sits in a shell row
  painted through the shared `field_shell` helper
  (r71), tracks focus (`on_focus_change`), and
  closing the bar drops the focus flag with it so a
  reopen never paints a stale edge.
- **Buttons a size up.** Previous/next/Close are
  kit ghost sm buttons (24 high, padX 8, font 12,
  radius 8); Rune painted them 28 high, px 10, font
  13, radius 7. Now sm geometry.
- **Bar chrome v1 does not paint.** v1's bar is 32
  high with padding-left 8 only and no rule under
  it; Rune added padding-right 8 (Close sat 8px
  short of the edge) and a 1px wash rule under the
  bar, pushing the screen a pixel down. Both gone.
- **Count never spoke.** v1's count is a polite
  status region labelled by `terminalSearchSpoken`:
  silent on an empty query, `Line N.` / `No match.`
  otherwise. Rune's count was a plain label. It now
  carries the status role, live region, and spoken
  label (`term_find_spoken`), visible text
  unchanged.

## Checked, already matching

- Open resets the query and focuses the field
  (v1 `setSearch('')` + autoFocus); typing searches
  from the top, Enter steps forward (v1's submit
  ignores Shift, Rune's does too), Escape closes
  back to the screen, count reads `No match` /
  `Line N` at 10px.
- No seeded scene opens the terminal find bar, so
  seeded frames paint as before; focus and hover
  are live states no seeded frame holds.

## Verification

- Unit assertions in
  `terminal_copy_find_select_all_chords`:
  `term_find_spoken` empty/match/no-match wording
  and focus-flag clearing on close.
- Targeted check/test and clippy results are in
  the lane report; no CI green claim (backlog,
  main clippy unverified at lane start).
- No parity re-measure; the bar is a live-only
  surface with no seeded frame.

## Remains

- The diff find field (dock `search()` helper,
  shared with the path filter) still lacks shell
  focus/hover states; that helper serves several
  dock fields, so it wants its own pass rather
  than a find-only fork.
- The invalid field's 3px red halo
  (`field.invalidRing` rgba(224,46,42,0.18)
  outline) still has no Rune outline primitive in
  the pinned rev; owed, not approximated.
- Other kit fields outside the find bars (secret
  forms, dialogs, settings) still lack shell
  states; `field_shell` is there for that kit-wide
  pass, other lanes' files.
- Replace toggle `expanded` state: pinned Rune
  exposes `a11y_selected` but no expanded
  equivalent yet.
- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Not release-ready: unsigned, Grope device test
  pending.
