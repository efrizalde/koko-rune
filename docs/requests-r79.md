# r79 requests: Pi select/confirm forms

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`packages/koko-client/src/userInput.ts` `isUserInput`,
`apps/gpuix/src/requests/Question.tsx` `UserInputPanel`
form half). Closes the r78 owed item "`ui_select`/
`ui_confirm` … still map generic here" (`ui_input`/
`ui_editor` already painted their form).

Fixed (`src/settings.rs` requests sections only):

- `ui_confirm` paints the confirm form — summary (or
  "Input needed") as title, Confirm / Do not confirm /
  Decline rows — instead of "Allow ui_confirm?" with
  Allow once/Decline-and-tell. Confirm submits
  `{confirmed: true}`, Do not confirm
  `{confirmed: false}`, Decline is a plain deny at
  once (no note field). Digits 1–3 choose, as in v1.
- `ui_select` paints the select form: options from
  `input.options` coerced as v1 `.map(String)`, then
  Submit and Decline rows. Picking an option only sets
  the value (its row paints highlighted, prefill
  included); Submit sends `{value}` and stays dead
  until a value stands; Return sends the standing
  value without engagement, as v1's form Enter does.
  Decline denies at once and returns nothing to the
  composer. Neither form paints a content well.
- Seeded rows carry no Pi tool, so the seeded scene is
  unchanged; no parity % claimed. Row adaptation named
  plainly: v1 paints Submit/Decline as hint-row buttons
  and takes no digits on select; here they are numbered
  rows like the existing `ui_input` Send/Decline rows,
  so arrows/digits also reach them.

Tests: new `pi_select_and_confirm_forms_answer_like_v1`
(confirm rows + `{confirmed: false}` + plain decline,
select title fallback + String coercion, dead Submit,
pick-then-submit `{value}`, prefilled Return submit).

Still owed, named plainly: StatusRow surfaces,
AccountCards / Activity / PlanStrip / ScheduleCard /
TypingHint (typing guard) / VisualAnswer surfaces,
decline note for summoned sign-in/permission/SSH
cards (choices.tsx; those cards are not row cards
here yet), non-connector `mcp_elicitation` forms
(multi-field schema form incl. secret fields and URL
mode; they still map generic here), and the question
card's fuller v1 shape (multi-question steps/review
— only the first question paints and answers, so a
multi-question submit carries that one answer and
the daemon may refuse it under the send-error line
rather than a partial answer being faked as
complete — multi-select Space toggling with an
explicit Send, free-row field open/close beside a
picked option, option descriptions/previews,
attachments in the payload). Not release-ready:
unsigned, no device test.
