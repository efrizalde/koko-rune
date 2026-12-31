# r70 requests: card keys answer (arrows/digits/Return/Esc/cmd-E)

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`requests/choices.tsx` `useChoices.onKey`, `ui.ts`
CardUi/routing, `model.ts` `stepHighlight`,
`keys.verify.ts`). Closes the r69 owed items "cmd/ctrl-E
expand shortcut" and "narrow-key highlight movement and
digit/Enter answering (hint paints, rows are click-only;
highlight is always row 1)".

Fixed (`src/settings.rs` requests sections +
one dispatch call in `src/rest.rs` `key`):

- Highlight is state, keyed by front request id (v1
  CardUi `highlight`, starts row 0, new front card resets);
  the painted highlight, digit chip and `↵` follow it.
  Row click sets it too (v1 ChoiceRows onClick).
- `↑`/`↓` from the empty composer move it with v1
  `stepHighlight` wrap at both ends, and engage the card
  (v1 arrows move focus to the card); Return then chooses
  the highlighted row. Return before any arrow passes
  through untouched — Return in the composer never
  approves (keys.verify case 2). Port has no card-focus
  substrate, so engagement is the keyed flag; a typed
  composer draft disengages by guard.
- Digits `1`–`9` from the empty composer choose the
  visible row (Decline last, as painted); out-of-range
  digits and any key while the composer holds text pass
  through (v1 `someoneIsTyping`), so typed text is never
  an answer. Typed-answer (`custom`) cards keep their
  digits/arrows for the field; prompt cards (password /
  browser consent) keep their own field and buttons.
- `Esc` cancels the turn via the existing `cancel_turn`
  (`threads.interrupt` on the front thread); seeded rows
  with no thread claim nothing, nothing faked. Was: Esc
  with a card open did nothing (`escape_stops_turn`
  excludes an open request), only the Cancel-turn click
  worked.
- Cmd/ctrl-E toggles the clamped well, only when an
  ExpandLink paints (command clamp / text-plan clamp /
  already expanded; notes previews never), matching the
  "or press ⌘ E" chips already painted.
- Guards: home page only, no settings/palette/dialog/
  find/terminal/sessions overlay claiming the keys first;
  modified arrows/digits/Return pass through.

Tests: `request_keys_match_v1_choices` covers unengaged
Return inert, arrow wrap + engaged Return choosing,
new-front reset, out-of-range digit, typed-composer
guard, digit choosing, Esc with/without a thread, and
cmd/ctrl-E toggling only a clamped well. Local:
`cargo fmt` on the touched files; full test/clippy left
to CI (12 lanes on 1.5 shared CPUs), stated plainly —
not run locally at commit time.

Still owed, named plainly: decline-note field (decline
still denies at once, no note/reason; next gap),
NotesWell checklist clamp, StatusRow / sending /
cancelling states, AccountCards / Activity / PlanStrip /
ScheduleCard / TypingHint / VisualAnswer surfaces,
question-card digit/Return routing for custom-answer
cards. Seeded requests scene unchanged by construction
(highlight starts row 0 as before); no parity % claimed.
Not release-ready: unsigned, no device test.
