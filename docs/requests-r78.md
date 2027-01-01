# r78 requests: Codex/OpenCode/Cursor question tools

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`packages/koko-client/src/userInput.ts`
`isUserInput`/`questionsFor`/`questionResponse`/
`normalizedResponse`, `types.ts` `UserInputQuestion`,
`apps/gpuix/src/requests/Question.tsx` submit choice,
`userInput.test.mjs` encodings). Closes the r77 owed
item "question tools other than `AskUserQuestion`
still map as generic approvals".

Fixed (`src/settings.rs` requests sections only):

- `request_user_input` (Codex), `opencode_question`
  and `cursor_ask_question` now paint the question
  card — first question as title, its options as
  `submit_answer` rows, typed-answer field where v1
  accepts one — instead of "Allow <tool>?" with
  Allow once/Decline. A bare string option is its
  own label (v1 `option`). Seeded rows carry no
  question tool, so the seeded scene is unchanged;
  no parity % claimed.
- Spec flags read exactly as v1 `questionsFor`:
  normalized `secret`/`multi_select`/`allow_custom`
  (allow_custom false closes the field), harness
  `isSecret`/`multiSelect`|`multiple`/
  `custom`|`isOther`, and Cursor's harness shape
  takes no written answer. The question id is the
  spec id or the index `"0"`, and a declined draft
  now keeps that id.
- Submit payload per tool (v1 `questionResponse`):
  normalized questions still ride `koko_answers`
  for every tool; harness Codex keys
  `{answers: {id: {answers: [...]}}}`, OpenCode
  sends ordered `{answers: [[...]]}`, Cursor sends
  `{answers: [{questionId, selectedOptionIds}]}`
  (label where no normalized value map rode along,
  as in v1). Claude's title/annotations shape is
  unchanged.
- The typed-field Return, engaged-question keys and
  decline-at-once (no note field) routing now cover
  all four question tools, not only Claude's.

Tests: new `other_question_tools_map_and_answer_like_v1`
(Codex id-keyed + note + string option, index key
with `custom: false`, OpenCode ordered lists,
Cursor no-custom/decline-at-once/option ids,
normalized Cursor `koko_answers` +
`allow_custom: false`).

Still owed, named plainly: StatusRow surfaces,
AccountCards / Activity / PlanStrip / ScheduleCard /
TypingHint (typing guard) / VisualAnswer surfaces,
decline note for summoned sign-in/permission/SSH
cards (choices.tsx; those cards are not row cards
here yet), `ui_select`/`ui_confirm` and non-connector
`mcp_elicitation` forms (v1 `isUserInput` includes
them; they still map generic here), and the question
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
