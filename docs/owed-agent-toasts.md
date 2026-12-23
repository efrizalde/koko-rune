# Owed: agent toasts

Round-7 owed list (usage dialogs, terminal VT, agent
toasts): agent toasts were the highest-value live item.
Usage dialogs are four dialogs, terminal VT is a full
emulator; agent toasts had substrate already (rune-notify
identity, notice pill, focus signal, settings switches)
and only lacked event plumbing, which this lane lands.
Recorded from v1 `49fe014` (latest main, 0.4.3,
re-verified at lane start): `shell/agentToasts.ts`,
`shell/agentNoticeModel.ts`, `shell/waitingLine.ts`,
`shell/doneQuote.ts`, `shell/toasts.tsx`,
`packages/koko-client/src/notificationQuote.ts`. The
other two stay owed, named below.

Before this lane a turn finishing, failing, or blocking
on an approval in a thread the reader was not viewing
said nothing: no toast, no OS notification. Pull-follow
announcements were the only OS posts.

## Landed

- Wire: the daemon client posts `Event::AgentEvent` for
  toast-relevant thread events (`turn_completed`/
  `turn_failed`/`approval_requested`/
  `user_input_requested`/`account_wait_ended`, plus
  `assistant_message_completed`/`turn_started`/
  `thread_archived`/`approval_resolved` tracking).
  `ThreadRow`/`Thread` carry wire `provider.kind` so
  waiting lines name the harness ("Claude is waiting…").
- Rules (v1): top-level threads this window knows only,
  nothing predating the window (`started_unix` at setup,
  event `at` compared), one announcement per seq per
  thread, done once per turn, `notifications` master
  gate, `notifications_needs_you_only` skips only plain
  finishes. Quiet/non-completed/cancelled settles never
  announce.
- Delivery (v1 `deliver`): nothing while viewing the
  thread focused; OS notification (id
  `agent:<thread>:<seq>`, group = thread) only while
  unfocused; in-app toast unless the thread is on
  screen. Clicking the OS post (or its group) opens the
  thread; opening a thread or `approval_resolved`
  withdraws its waiting toast and OS group
  (`notify::dismiss_group`).
- Toast stack (v1 `Toaster` geometry): 356px cards, 16px
  padding, 14px gap, 16px from the bottom-right corner,
  newest three, title 13/500 over body 13, ink
  "Open thread" pill. Done/failed/resumed last 6s;
  approval/question stay until answered, resolved, or
  viewed.
- Bodies: done quotes the settled turn's last reply
  (first meaningful line, Markdown stripped, credential
  shapes scrubbed, 140-char cut; late reply text waited
  for up to 3s, newer turn/archive supersedes, generic
  "Finished working" otherwise); failed is the problem
  title or `Failed: {error}`; approval is
  `Needs approval: {summary}`; question names itself
  (`{agent} is waiting for your answer: …`); resumed
  carries the daemon's line.
- Seeded scenes unchanged by construction (no toasts
  seeded, no daemon in snap runs), so no Δ8 claimed.
  Unit tests cover the prefs gate, replay/unknown/old
  suppression, done quote + wait + supersede, blocked
  persistence, parse bodies, quote scrubbing, and a
  main-level live delivery/viewed/needs-you test.

## Owed, named

- Delegated-child requests announced on their root
  thread (v1 `rootOf`): this client keeps no children
  map, so child events drop like other unknown threads.
- Summoned-card waiting lines (visual/pick/login/
  prompt/permission/secret/provision in v1
  `waitingLine.ts`) fall back to the approval summary;
  failure lines have no `describeTurnFailure` fold;
  idle-compaction silence relies on `quiet` only.
- Toast motion (enter/exit fade, collapsed-stack ghosts,
  hover pause/close) and window-visibility signal: cards
  appear/expire plainly, timers run while unfocused.
- Rest of the round-7 owed list, untouched this lane:
  usage dialogs (pooled/redeem/pricing/quota-source,
  docs/usage-limits.md), terminal VT emulation
  (docs/terminal-r5.md).
- No device test: CI proves build/tests, not a toast on
  Grope's machine. Unsigned, not release-ready.
