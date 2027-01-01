# r75 find: toggle/field a11y states (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`kit/IconButton.tsx` (`aria-pressed={active ||
undefined}`, `aria-expanded={expanded}`),
`kit/Field.tsx` (`aria-invalid={invalid ||
undefined}`), and the find callers
(`dock/FileEditor.tsx`, `find/FindBar.tsx`,
`transcript/OutputView.tsx`). The r74 remains said
the replace toggle's `expanded` state had no Rune
equivalent; the pinned Rune rev does expose it
(`El::expanded`, plus `checked` — pressed on a
button — and `invalid`), so this lane closed that
remain and the same states on the other find bars,
which painted the visuals with none of the states.

## Gaps fixed

- **Replace toggle never said expanded.** v1 passes
  `expanded={replaceOpen}` (both states); Rune only
  swapped the chevron and the Show/Hide label. The
  toggle now carries `.expanded(file_replace_open)`.
- **Option toggles never said pressed.** Match
  case / whole word / regex are v1 IconButtons with
  `active`, so a screen reader hears pressed while
  on and nothing while off. Rune painted the tint
  only. They now carry `.checked(true)` while on
  (absent while off, as v1 omits it).
- **Output toggles likewise.** Find-in-text, wrap,
  and expand are v1 `active` IconButtons; Rune's
  header helper painted the wash only. It takes a
  `toggle` flag now and presses only those three —
  the copy button's copied fill is not a pressed
  state in v1 and stays unpressed.
- **Invalid fields never said invalid.** The kit
  field exposes `aria-invalid` while invalid: the
  editor find field on a bad pattern, the go-to-line
  field on a range error, and the thread bar's
  From/To date fields on a non-day. Rune painted
  the red edge only. All three now carry
  `.invalid(..)` on the same condition that paints
  the edge (false clears it, matching v1's omission).

## Checked, already matching

- Prev/next/close on every find bar carry no
  pressed/expanded state in v1 (`active` unset) and
  still carry none; the replace toggle's label and
  chevron already tracked the row.
- No paint changes: seeded frames are untouched
  (these are accessibility states; the seeded find
  frame's fields are valid and its toggles off).

## Verification

- `cargo fmt --check` on the touched files passed.
- No local cargo check/test claimed (1.5 shared
  CPUs, 12 lanes; a fresh worktree target would
  starve the round); CI on the branch is the gate,
  including that the pinned Rune exposes
  `expanded`/`checked`/`invalid` as read in its
  source.
- No parity re-measure; nothing painted changed.

## Remains

- The invalid field's 3px red halo
  (`field.invalidRing` rgba(224,46,42,0.18)
  outline) still has no Rune outline primitive in
  the pinned rev; owed, not approximated.
- Other kit fields outside the find/search bars
  (secret forms, dialogs, settings) still lack shell
  states and `aria-invalid`; `field_shell` and now
  `.invalid(..)` are there for that kit-wide pass,
  other lanes' files. Kit IconButtons outside the
  find bars likewise still lack pressed/expanded.
- Explorer search text mode (v1 placeholder/label
  switch to "Search text…") still absent; explorer
  lane's surface.
- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Not release-ready: unsigned, Grope device test
  pending.
