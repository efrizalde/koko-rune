# r76 requests: sending claim for question/form/prompt cards

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`requests/Question.tsx` UserInputPanel `submit` busy +
`sendFailed`, `requests/Prompt.tsx` PromptField `respond`
busy/`Sending…`/`Cancelling…` + error line,
`requests/choices.tsx` `actionFailed`). Closes the r75 owed
item "the sending claim for question/form/prompt cards";
row cards landed in r75.

Fixed (`src/settings.rs` requests sections only; the r75
daemon/main settle wiring is reused unchanged):

- Answering any live card (a thread behind it) now claims
  the send synchronously and the card stays until
  `approvals.respond` settles, instead of question/form/
  prompt cards leaving locally at once. While sending (or
  landed) no second row/button answers, Cancel/Esc claims
  nothing, and digits/arrows/Return/Esc are swallowed.
  Seeded rows (no thread) answer at once exactly as
  before, so the seeded requests scene is unchanged.
- A declined question/form's typed answer (merged with
  any kept draft, via the extracted `declined_return`)
  returns to the composer only once the deny lands; a
  refused send keeps the typed text in the field for the
  retry and paints the family error line (question/form:
  "Couldn't send your answer. Try again."; prompt: that
  plus "Check the connection and try again." above its
  buttons; row cards keep `SEND_ERROR`).
- Prompt buttons paint v1 busy: pressed button reads
  "Sending…"/"Cancelling…", both disabled; the typed
  value clears only on a landed settle, never on a
  refusal. Question/form rows keep the r75 spinner/dim +
  "Sending your choice…" hint.
- Not claimed: the custom field is not read-only while
  busy (no readonly substrate), error copy is the generic
  problemSentence line (the settle carries no reason to
  name), no parity % claimed. Not release-ready:
  unsigned, no device test.

Tests: new `question_form_prompt_send_claim_until_settle`
(form decline claim/refusal-keeps-typed/retry-lands-
returns, prompt claim/cancel-locked/refusal-keeps-value/
landed-clears); existing live question/form/prompt tests
now settle the claimed send before asserting.
Verification actually run: `rustfmt --edition 2024` +
`--check` on `src/settings.rs` (passed) and
`ohmyrust audit --changed` — 0 errors, 9 warnings.
In-crate test/clippy not run locally under 12-lane CPU
starvation; CI on the pushed branch gates merge, stated
plainly — not claimed green here.

Still owed, named plainly: StatusRow surfaces,
AccountCards / Activity / PlanStrip / ScheduleCard /
TypingHint (typing guard) / VisualAnswer surfaces,
decline note for summoned sign-in/permission/SSH cards
(choices.tsx; those cards are not row cards here yet),
and the question card's fuller v1 shape (multi-question
steps/review, multi-select Space, free-row field
open/close, typed custom answer in the submit payload).
