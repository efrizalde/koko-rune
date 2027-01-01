# r75 requests: send claim lock (sending state)

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`requests/ui.ts` CardUi `sending`/`sent`/`error` +
`claimCardSend`/`settleCardSend`, `requests/actions.ts`
`send`/`SEND_ERROR`/`chooseRow`/`sendDecline`/
`handleCardKey`, `requests/ApprovalCard.tsx` rows+hints,
`requests/Card.tsx` `OptionRow` dim/spinner + `Hints`
error line). Closes the sending half of the r73/r74 owed
item "StatusRow / sending / cancelling states (incl. the
send/cancel claim lock and its error line)" for live row
cards; with r74's cancel half the claim lock is whole.

Fixed (`src/settings.rs` requests sections; shared files
strictly needed: `src/daemon.rs` respond settle event,
`src/main.rs` settle + never-reaches-daemon settle):

- Picking a row (click, digit, Return) or sending the
  decline note on a live row card now claims the send
  synchronously (v1 `claimCardSend`) and the card stays
  until `approvals.respond` settles, instead of leaving
  locally at once. While sending (or landed/`sent`) no
  second row answers, Decline does not open its note,
  Cancel turn/Esc claims nothing, and digits/arrows/
  Return/Esc are swallowed (v1 `handleCardKey`); the
  clamped well stays expandable with cmd/ctrl-E.
- The sending row paints the 14px spinner in place of
  `↵`, the other rows dim at v1 `OptionRow` opacity
  0.38, and the hint line is "Sending your choice…"
  alone with no Cancel turn link (v1 ApprovalCard).
- The claim settles with the respond (new daemon
  `RespondSettled`, incl. connection-lost in flight):
  landed keeps the lock while the card leaves, records
  the answer, and only then queues the decline-note
  follow-up / returns a declined draft (v1 `send`'s
  `then`); refused releases the claim, paints the exact
  v1 `SEND_ERROR` line above the hints, keeps the typed
  note, and the rows re-offer for the retry. Opening
  Decline or re-picking clears the error. Another
  card's settle releases nothing. A respond that never
  reaches the daemon (no client, or the command channel
  is dead) settles as refused instead of locking the
  card forever.
- Seeded rows (no thread) and question/form/prompt
  cards answer at once exactly as before, so the seeded
  requests scene is unchanged; no parity % claimed.
  Not release-ready: unsigned, no device test.

Tests: new `send_claim_locks_card_until_respond_settles`
(claim keeps card, one respond, rows/note/cancel locked,
other settle releases nothing, refusal re-offers under
the error, retry clears it, landed records + stays
locked); the decline-note test now settles the claimed
send before asserting the follow-up message.
Verification actually run: `rustfmt --edition 2024` on
the three touched files, then `rustfmt --check` on them
(passed), and `ohmyrust audit --changed` — 0 errors,
196 warnings repo-wide. In-crate test/clippy not run
locally under 12-lane CPU starvation; CI on the pushed
branch gates merge, stated plainly — not claimed green
here.

Still owed, named plainly: StatusRow surfaces,
AccountCards / Activity / PlanStrip / ScheduleCard /
TypingHint / VisualAnswer surfaces, decline note for
summoned sign-in/permission/SSH cards (choices.tsx;
those cards are not row cards here yet), the question
card's fuller v1 shape (multi-question steps/review,
multi-select Space, free-row field open/close, typed
custom answer in the submit payload), and the sending
claim for question/form/prompt cards (their own v1
send paths; row cards are done).
