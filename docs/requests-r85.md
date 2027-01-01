# r85 requests: multi-select toggling with explicit Send

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`apps/gpuix/src/requests/Question.tsx` `QuestionCard`
`choose` / `onKey` / `questionAnswers` / footer primary).
Closes the "multi-select Space toggling with an explicit
Send" slice of the r84 owed item "the question card's
fuller v1 shape" — before this, a multi-select pick
submitted at once with that one label, so several picks
were impossible here.

Fixed (`src/settings.rs` requests sections only; no
shared files touched):

- Picks live in `request_selected` (toggle order, keyed
  by request id like the other card state). A click,
  digit, or Space on a `submit_answer` row of a
  multi-select question only toggles it (v1 `choose`);
  the Decline row still declines at once. A kept
  draft's `selected` labels reopen checked on their
  rows, and declining returns the picks as draft words
  beside any typed note.
- The explicit Send is real: footer primary `Send`
  (disabled until answered, v1 `canContinue`), Return
  on an engaged card sends once answered and toggles
  the cursor row before that (v1 `enter`), and the
  typed field's Return sends picks with the note last
  (v1 field Enter). `question_submit_response` now
  takes every pick, so normalized / Codex / OpenCode /
  Cursor / Claude-list shapes all carry the full set;
  single-choice payloads are unchanged.
- Painting: "Select all that apply." above the rows
  (v1 body), checkbox lead + `checkbox` role +
  selected state on option rows instead of digit tiles
  (cursor highlight stays apart from checked), footer
  hints read move / space-to-toggle beside Cancel turn
  and Send. The Decline row keeps its digit tile: its
  digit still declines in this card shape.
- Seeded scene unchanged (no seeded multi-select), so
  no parity % is claimed.

Tests: new `multi_select_toggles_until_explicit_send`
(Send disabled unanswered, toggles never submit,
untoggle, field Return sends picks in toggle order
with note last, picks clear with the send, decline
returns picks, draft picks reopen checked); existing
`question_submit_response` call sites updated to the
slice form.

Verification: see commit history on the branch —
scoped fmt/test results recorded there and in the lane
report; nothing claimed beyond what ran.

Still owed, named plainly (carried from r84):
StatusRow surfaces, AccountCards / Activity /
PlanStrip / ScheduleCard / TypingHint (typing guard)
/ VisualAnswer surfaces, decline note for summoned
sign-in/permission/SSH cards (choices.tsx; those
cards are not row cards here yet), the question
card's fuller v1 shape (multi-question steps/review,
free-row field open/close beside a picked option,
attachments in the payload), Markdown rendering +
syntax highlighting inside the preview well, and the
glass-material well fill (v1 `rgba(0,0,0,0.16)` under
glass; the card paints solid popover in every
material here).
Not release-ready: unsigned, no device test.
