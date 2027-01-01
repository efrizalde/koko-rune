# r87 requests: a question with no options is its field

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`apps/gpuix/src/requests/Question.tsx` `UserInputPanel`
/ `QuestionCard`, `packages/koko-client/src/userInput.ts`
`questionsFor`). Next gap after r86's title/body split,
from the question card's fuller v1 shape: a question
whose spec carries no options mapped here with the
typed-answer field closed whenever the spec also closed
a written answer — normalized `allow_custom: false`,
harness `custom: false` / `isOther: false`, or Cursor's
harness shape at all — leaving Decline as the only row
and no way to answer. v1 never paints that card:
`UserInputPanel` builds the spec as
`custom: q.custom || !q.options.length`, and
`QuestionCard` opens `editing` from the start when
there are no options, so the field is the card.

Port (this lane, `src/settings.rs` requests only):

- `request_from_approval`'s question `custom` flag now
  opens when no `submit_answer` row stands, whatever
  the normalized/harness spec said, Cursor included —
  the exact v1 `|| !q.options.length`. The existing
  typed field then paints and its Return sends the
  typed answer alone (`answer_typed` /
  `question_submit_response`, already v1-shaped), so
  no new surface or payload code was needed.
- A secret question still paints no field: v1's spec
  `custom` may be true there, but `hasField` is
  `custom && !secret`, and this card's `custom` is the
  field flag, so `!secret` still gates it.
- Seeded scene unchanged (seeded cards carry no
  question tool), so no parity % is claimed.

Tests: `other_question_tools_map_and_answer_like_v1`
gains the bare-question cases — normalized
`allow_custom: false` with `options: []` opens the
field and its typed answer rides `koko_answers` alone,
Cursor and harness `custom: false` bare questions open
it too, and a secret bare question stays fieldless.

Verification: see commit history on the branch —
scoped fmt/test results recorded there and in the lane
report; nothing claimed beyond what ran.

Still owed, named plainly (carried from r86):
StatusRow surfaces, AccountCards / Activity /
PlanStrip / ScheduleCard / TypingHint (typing guard)
/ VisualAnswer surfaces, decline note for summoned
sign-in/permission/SSH cards (choices.tsx; those
cards are not row cards here yet), the question
card's fuller v1 shape (multi-question steps/review,
free-row field open/close beside a picked option,
attachments in the payload), Markdown rendering +
syntax highlighting inside the preview well and the
question body, and the glass-material well fill
(v1 `rgba(0,0,0,0.16)` under glass; the card paints
solid popover in every material here).
Not release-ready: unsigned, no device test.
