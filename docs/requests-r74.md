# r74 requests: cancel claim lock (cancelling state)

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`requests/ui.ts` CardUi `cancelling`/`cancelled` +
`claimCardCancel`/`settleCardCancel`, `requests/actions.ts`
`cancelApprovalTurn`/`chooseRow`/`handleCardKey`,
`requests/ApprovalCard.tsx` rows+hints, `requests/Card.tsx`
`OptionRow` dim). Closes the cancel half of the r73 owed
item "StatusRow / sending / cancelling states (incl. the
send/cancel claim lock and its error line)".

Fixed (`src/settings.rs` requests sections; shared file
strictly needed: `src/main.rs` interrupt settle):

- "Cancel turn" / Esc now claims the card synchronously
  (v1 `claimCardCancel`): a second press queues no second
  `threads.interrupt`, and while the cancel runs no row
  answers, Decline does not open its note, the note's Esc
  does not go back, and digits/arrows/Return/Esc are
  swallowed (v1 `handleCardKey`) — the clamped well stays
  expandable with cmd/ctrl-E for reading. Was: repeated
  cancels queued repeated interrupts and rows/keys stayed
  live over the interrupt.
- Rows paint dim at v1 `OptionRow` opacity 0.38 with no
  `↵` glyph, and the hint line is "Cancelling turn…" alone
  with no Cancel turn link (v1 ApprovalCard hints).
- The claim settles with the interrupt (v1
  `settleCardCancel`): landed keeps the lock while the
  card leaves, failed releases it so the rows re-offer and
  Esc retries; another thread's settle releases nothing.
  An interrupt that never reaches the daemon (no client,
  or the command channel is dead) settles as failed
  instead of locking the card forever. The failure line
  itself stays the existing main.rs "Stop failed: …"
  surface; no new copy invented.
- Seeded requests scene unchanged (seeded rows have no
  thread, so no claim paints); no parity % claimed.
  Not release-ready: unsigned, no device test.

Tests: `cancel_turn_interrupts_front_request_thread`
extended — second cancel refused with one interrupt
queued, row and Decline answers refused while cancelling,
another thread's settle releases nothing, failed settle
releases for the retry, landed settle keeps the lock.
Verification actually run: `rustfmt --edition 2024` on
the two touched files, then `rustfmt --check` on them
(passed), and `ohmyrust audit --changed` — 1 error,
pre-existing on base (`src/settings.rs` PROD_UNWRAP in
`answer_row`, untouched by this lane; r73 recorded the
same error), 195 warnings repo-wide. In-crate
test/clippy not run locally under 12-lane CPU
starvation (load ~14); CI on the pushed branch gates
merge, stated plainly — not claimed green here.

Still owed, named plainly: the sending half of the
claim lock (row spinner, "Sending your choice…", the
`SEND_ERROR` line — the card still leaves locally on
answer instead of staying until `approvals.respond`
settles), StatusRow surfaces, AccountCards / Activity /
PlanStrip / ScheduleCard / TypingHint / VisualAnswer
surfaces, decline note for summoned
sign-in/permission/SSH cards (choices.tsx; those cards
are not row cards here yet), and the question card's
fuller v1 shape (multi-question steps/review,
multi-select Space, free-row field open/close, typed
custom answer in the submit payload).
