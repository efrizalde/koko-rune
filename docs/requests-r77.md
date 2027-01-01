# r77 requests: question/form submit payload

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`requests/Question.tsx` `questionAnswers` + field Enter
-> `next`/`send`, `UserInputPanel` `submit({ value })`
for `ui_input`/`ui_editor` and `ui_input` field
`onSubmit`; `packages/koko-client/src/userInput.ts`
`questionsFor`/`normalizedResponse`/`questionResponse`;
`types.ts` `UserInputQuestion`/`NORMALIZED_ANSWERS_KEY`).
Closes the r76 owed item "typed custom answer in the
submit payload" — and the picked label with it: a
question pick and a form Send previously queued a bare
`allow_once` respond carrying neither.

Fixed (`src/settings.rs` requests sections only):

- A question row pick now sends `decision: "submit"`
  with the v1 response instead of `allow_once`.
  Normalized `questions` win over the harness input
  shape for title/options (v1 `questionsFor`) and the
  answer rides `koko_answers: [{ id, answers }]` under
  the normalized question id, picked label first and a
  typed note beside it where a written answer is
  accepted (`custom && !secret`, v1 `questionAnswers`).
  Without normalized questions the harness shape is
  built here: `answers` keyed by question title, the
  note in `annotations` (`{ notes }`), a multi-select
  answer as a list (never comma-joined). A secret
  question sends the pick alone; the typed field never
  rides it.
- Return in the typed-answer field sends the typed
  answer alone (v1 field Enter), trimmed, with no row
  picked; nothing typed sends nothing. The r76 send
  claim/settle wiring is reused unchanged, so a live
  card still stays until `approvals.respond` settles
  and a refusal keeps the typed text for the retry.
- A form's Send (`ui_input`/`ui_editor`) submits
  `{ value }` as typed, spaces kept (v1
  `submit({ value })`); Return in a `ui_input` field
  sends it too (v1 `onSubmit`), `ui_editor` keeps
  Return for its lines. Decline is unchanged (deny,
  typed answer returns to the composer on landing).
- Seeded rows carry no question/form tool, so the
  seeded requests scene is unchanged; no parity %
  claimed. Not release-ready: unsigned, no device
  test.
- Two r76-era tests asserted a live question answer
  recording at once; they now settle the claimed send
  before asserting (the claim itself is r76's, only
  the assertions lagged it).

Tests: new `question_and_form_submit_payloads_match_v1`
(normalized pick+note under the question id with a
stale harness shape ignored, harness pick+note
annotations, typed-only field answer, secret pick
alone, multi-select list encoding, form value as
typed); `question_keys_match_v1_custom_routing` now
expects `submit_answer` after the settle.
Verification actually run: `rustfmt --edition 2024` +
`--check` on `src/settings.rs` (passed) and
`ohmyrust audit --changed` — 0 errors, 9 warnings. In-crate test/clippy not run
locally under 12-lane CPU starvation; CI on the
pushed branch gates merge, stated plainly — not
claimed green here.

Still owed, named plainly: StatusRow surfaces,
AccountCards / Activity / PlanStrip / ScheduleCard /
TypingHint (typing guard) / VisualAnswer surfaces,
decline note for summoned sign-in/permission/SSH cards
(choices.tsx; those cards are not row cards here yet),
and the question card's fuller v1 shape
(multi-question steps/review — only the first question
paints and answers, so a multi-question submit carries
that one answer and the daemon may refuse it under the
send-error line rather than a partial answer being
faked as complete — multi-select Space toggling with
an explicit Send, free-row field open/close beside a
picked option, option descriptions/previews,
attachments in the payload). Question tools other
than `AskUserQuestion` (`request_user_input`,
`opencode_question`, `cursor_ask_question`) still map
as generic approvals; their normalized-question card
is owed with the multi-question shape.
