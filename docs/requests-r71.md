# r71 requests: decline note field (v1 sendDecline)

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`requests/actions.ts` `chooseRow`/`sendDecline`/
`handleCardKey`, `Card.tsx` `NoteField`/`OptionRow`,
`ApprovalCard.tsx` rows+hints, `model.ts`
`forwardsDeclineReason`/`agentName`, `ui.ts` CardUi
`note`/`noteText`, `approvalOutcome.ts`
`stripFixedDenial`, `types.ts` `ApprovalDecision`).
Closes the r70 owed item "decline-note field (decline
still denies at once, no note/reason; next gap)".

Fixed (`src/settings.rs` requests sections; shared
files strictly needed: `src/daemon.rs` provider +
decision reason, `src/main.rs` outbox drain,
`src/rest.rs` note-field focus after card keys):

- Picking Decline on a row card (click, digit, engaged
  Return) opens the note field inside the decline row
  instead of denying at once: under the label, 7 above,
  30 high, radius 8, placeholder "Tell {agent} what to
  do instead", autofocused, `↵` suppressed while open,
  clicking the open row does nothing. Question/form
  cards still decline at once (typed answer returns to
  the composer); prompt cards keep their buttons. The
  750ms answer floor still gates opening.
- Return in the field sends the deny (v1 `sendDecline`):
  trimmed note rides as `{decision: "deny", reason}`,
  empty note is a plain deny. Esc goes back to the rows
  keeping the typed note (reopening shows it); it does
  not cancel the turn. While the note is open the field
  owns digits/arrows/Return (v1 `handleCardKey` stands
  down); cmd/ctrl-E still toggles a clamped well.
- A harness that drops a deny's `reason` also gets the
  note as the next message (v1 follow-up): daemon
  consent cards (computer/browser/notes-tasks) and
  Claude forward the reason, others get `queue.add`
  with the note minus any leading fixed denial
  sentence (`stripFixedDenial`). No thread, no
  follow-up faked. Hint line while open says which:
  "↵ to send your note" / "↵ to send it as your next
  message · esc to go back", no Cancel turn.
- The asking thread's harness now reaches the card
  (`/thread/provider/kind` in `fetch_transcript`, v1
  `threadProvider`): the decline row names that agent
  (v1 `agentName` map) instead of always Claude, and
  forwarding follows it. Seeded rows keep Claude.

Tests: `decline_note_matches_v1_send_decline` covers
digit-opens-note, field key ownership, Esc-back keeping
the note, reopen, deny+reason with stripped follow-up
for a non-forwarding harness, Claude forwarding with
no follow-up, Codex row rename, empty-note plain deny,
and question decline answering at once. Two existing
tests updated to the v1 flow (decline opens, Return
sends). Verification actually run is recorded in the
lane return; full test/clippy left to CI under
12-lane CPU starvation, stated plainly.

Still owed, named plainly: NotesWell checklist clamp,
StatusRow / sending / cancelling states (incl. the
send/cancel claim lock and its error line),
AccountCards / Activity / PlanStrip / ScheduleCard /
TypingHint / VisualAnswer surfaces, question-card
digit/Return routing for custom-answer cards, decline
note for summoned sign-in/permission/SSH cards
(choices.tsx; those cards are not row cards here yet).
Seeded requests scene unchanged until Decline is
picked; no parity % claimed. Not release-ready:
unsigned, no device test.
