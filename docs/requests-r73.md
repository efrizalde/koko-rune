# r73 requests: question-card digit/Return routing

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`requests/Question.tsx` `QuestionCard.onKey` +
`UserInputPanel`, `requests/ui.ts` `someoneIsTyping` /
card-focus routing, `requests/choices.tsx` `onKey`).
Closes the r72 owed item "question-card digit/Return
routing for custom-answer cards".

Fixed (`src/settings.rs` requests sections only):

- A custom-answer question card (`AskUserQuestion`,
  `custom`) no longer swallows every card key: its
  painted `1`–N / Enter hint was dead, because
  `request_key` returned false for any `custom` card.
  Arrows now engage it and move the highlight with
  v1 QuestionCard clamping at both ends
  (`Math.min(total - 1, Math.max(0, cursor ± 1))`),
  unlike row cards, which keep v1 `stepHighlight`
  wrap. Engaged Return answers the highlighted row
  (v1 Enter runs the primary); an engaged digit
  chooses its painted row at once, as a click does,
  Decline last and answering at once with no note
  field (question cards keep that r71 behavior).
- Before engagement, digits and Return pass through:
  they are typed-answer text, never a pick (v1 field
  editing; Return in the composer never approves,
  r70). Typing a non-digit while engaged disengages,
  handing the keys back to the answer field (v1
  typing on the free row starts the answer there);
  digits then type again. A typed composer draft
  still guards every key, Esc still cancels the
  turn, cmd/ctrl-E still toggles a clamped well.
- Form cards (`ui_input`/`ui_editor`/secret) keep
  their field keys exactly as before; prompt cards
  are untouched. Seeded requests scene unchanged
  (no seeded question card); no parity % claimed.
  Not release-ready: unsigned, no device test.

Tests: `question_keys_match_v1_custom_routing`
covers unengaged digit/Return passing through,
arrow clamp at both ends, letter disengaging,
engaged Return and digit answering (incl. Decline
at once), and a `ui_input` form keeping its keys.
Verification actually run: `cargo fmt` (touched
file; an unrelated fmt drift in `src/transcript.rs`
reverted, not shipped) and `ohmyrust audit
--changed` — 1 error, pre-existing on base
(`src/settings.rs:9732` PROD_UNWRAP in
`answer_row`, untouched by this lane), 192 warnings
repo-wide, none in the touched lines. In-crate
test/clippy not run locally under 12-lane CPU
starvation (load ~19 at commit time); CI gates
merge, stated plainly — not claimed green here.

Still owed, named plainly: StatusRow / sending /
cancelling states (incl. the send/cancel claim lock
and its error line), AccountCards / Activity /
PlanStrip / ScheduleCard / TypingHint / VisualAnswer
surfaces, decline note for summoned
sign-in/permission/SSH cards (choices.tsx; those
cards are not row cards here yet), and the question
card's fuller v1 shape this collapsed model lacks
(multi-question steps/review, multi-select Space,
free-row field open/close, typed custom answer in
the submit payload — picking a row still sends the
row decision only, as clicks already did).
