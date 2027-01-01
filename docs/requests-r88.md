# r88 requests: the free-answer row opens in place

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`apps/gpuix/src/requests/Question.tsx` `QuestionCard`
`fieldRow` / `editing` / `openField` / `closeField` /
`choose` / `onKey`, the free `OptionRow`). Next gap
after r87's bare-question field, from the owed
"free-row field open/close beside a picked option":
a question's written answer painted as an always-open
"Your answer" field above the option rows. v1 never
paints that: the last row, "Something else…", becomes
the answer field in place when chosen.

Port (this lane, `src/settings.rs` requests plus one
focus hook in `src/rest.rs`):

- The free row stands after the option rows, before
  this card's Decline row (v1 `fieldRow`), closed and
  muted under its digit tile (`+` on a multi-select,
  checked while a typed draft stands, highlighted
  while a draft stands on a single choice). A standing
  draft reads as the closed row's label. The
  always-open field above the rows now paints only on
  form/prompt cards (`ui_input` / `koko_askpass`).
- Choosing it — click, its digit, Return or Space on
  the cursor row, or typing while the cursor stands
  on it (the typed key starts the answer, v1 `onKey`)
  — opens the field in place ("Type your answer"),
  focused; Return sends the typed answer (with any
  multi-select picks, as before), Esc goes back to
  the rows keeping the text (v1 `closeField`). A
  question with no options keeps its field open from
  the start (r87) and Esc does not close it.
- Highlight, digits, arrows and the footer count now
  count visual rows including the free row, so
  Decline's digit stands past it; answering maps back
  to the option. The preview pane on the free row
  says "Your own answer has no preview" (v1
  `PreviewWell` `own`).
- Seeded scene unchanged (seeded cards carry no
  question tool), so no parity % is claimed.

Honest limit: a single-choice pick still submits at
once here, so v1's "Add a note…" beside an explicitly
picked option (pick first, note second, one Send)
still has no surface; that half of the owed item
needs the single-choice select-then-Send shape.

Tests: `question_keys_match_v1_custom_routing` now
walks A / B / free row / Decline, opens the field by
its digit, Esc-closes it, reopens by typing (the key
seeds the answer), Esc keeps the text, and Decline's
digit past the free row still declines.

Verification: see commit history on the branch —
scoped fmt/test results recorded there and in the lane
report; nothing claimed beyond what ran.

Still owed, named plainly (carried from r87):
StatusRow surfaces, AccountCards / Activity /
PlanStrip / ScheduleCard / TypingHint (typing guard)
/ VisualAnswer surfaces, decline note for summoned
sign-in/permission/SSH cards (choices.tsx; those
cards are not row cards here yet), the question
card's fuller v1 shape (multi-question steps/review,
"Add a note…" beside a picked option with
select-then-Send, attachments in the payload),
Markdown rendering + syntax highlighting inside the
preview well and the question body, and the
glass-material well fill (v1 `rgba(0,0,0,0.16)` under
glass; the card paints solid popover in every
material here).
Not release-ready: unsigned, no device test.
