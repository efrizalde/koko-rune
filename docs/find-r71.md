# r71 find: thread + output field shells (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`find/FindBar.tsx` (query is a kit `SearchField`
md 220, From/To are kit `TextField` sm 104 mono
with `invalid`), `transcript/OutputView.tsx`
(find is a kit `TextField` md), and the kit they
compose (`kit/Field.tsx` `FieldShell`,
`kit/controls.ts` `field`). This lane took the
r70 remains: thread and output find fields still
lacked the shell states the editor bar got in r70.

## Gaps fixed

- **Thread query/date fields had no focus or
  hover paint.** Focused, v1 paints the 1.5px
  accent edge over the `acc(0.07)` focus wash; at
  rest, hover adds the 1px `field.hover`
  ink(0.10) edge. Rune's three fields painted the
  resting popover fill in every state (dates only
  gained the invalid edge), so the focused field
  was indistinguishable but for its caret. Each
  field now tracks focus (`on_focus_change`) and
  paints through the shared shell helper.
- **Invalid date precedence.** A bad date keeps
  the 1px `field.invalid` `#e02e2a` edge over the
  focus edge while the focus wash stays, and
  hover keeps the invalid edge — v1's
  shadow/fill split, same as the editor bar.
- **Output find field likewise.** Its rest fill
  already matched kit `field.bg` (ink 0.04 light
  / 0.06 dark, r68); it now gains focus/hover
  shell paint, and closing find (toggle, Escape,
  `close_find`) drops the focus flag with the bar
  so a reopen never paints a stale focus edge.
- **One helper, caller's rest tone.** r70's
  dock-private `find_field_shell` moved to the
  crate root as `field_shell(t, resting_fill, …)`:
  the editor keeps its ref-measured `field_fill`,
  the thread bar its popover tone (dark `#3a3a3a`
  / light `popover_field`), the output viewer kit
  `field.bg`. Focus wash replaces the rest tone
  on every surface, as v1 does. Editor paint is
  byte-identical to r70 (same values, new home).

## Checked, already matching

- Thread bar behavior untouched: count/Showing,
  clear circle, disabled chevrons, date commit
  rules (invalid text never commits), Escape.
- Output find untouched: count cap, Enter steps
  forward, Escape closes find only, wrap reveal.
- Resting fills unchanged on all three bars, so
  the seeded find frame paints as before; focus
  and hover are live states no seeded frame holds.

## Verification

- Unit tests: `field_shell_matches_kit_states`
  (r70's, plus a caller's popover rest tone
  standing at rest/invalid and yielding to the
  focus wash) and focus-flag clearing in
  `find_steps_wrap_and_claim_opens_once`.
- Targeted check/test results are in the lane
  report; full clippy/test gated via CI (1.5
  shared CPUs, lanes parallel).
- No parity re-measure; seeded scenes do not
  paint focused/hovered find fields.

## Remains

- The invalid field's 3px red halo
  (`field.invalidRing` rgba(224,46,42,0.18)
  outline) still has no Rune outline primitive
  in the pinned rev; it stays owed rather than
  approximated (now owed on the date fields too).
- Other kit fields outside the find bars
  (secret forms, dialogs, settings) still lack
  shell states; `field_shell` is there for that
  kit-wide pass, other lanes' files.
- Terminal and diff find fields were not in the
  r70 remains and belong to their lanes; audit
  them against the same helper when they run.
- Replace toggle `expanded` state: pinned Rune
  exposes `a11y_selected` but no expanded
  equivalent yet.
- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Not release-ready: unsigned, Grope device test
  pending.
