# Palette/bell r47: right-click dismiss/mentions, below-fold pill

Lane `feat/pal-r47` off origin/main `1b48e1e`, v1 judge
`7d6028d` (`Sidebar.tsx` `NotificationBell` + pill,
`packages/koko-client/src/threadAttention.ts`,
`mentionReminders.ts`, `nav/manualUnread.ts`,
`nav/mentions.ts`, `nav/overlay.tsx` MenuItem/MenuLabel
read as text). This is the r46 owed list whole:
right-click bell menu (dismiss-all, mention reminders)
and the below-fold attention pill.

## What landed

- Dismissal state reaches the sidebar: wire `last_seq`
  now rides `ThreadRow`/`Thread`, dismissals live on
  `projects::Ui` beside the bell filter, and
  `attention_rank` takes the dismissal — a waved-off
  blocked/failed claim stays down until newer events
  pass the dismissed `last_seq`; done is cleared by
  reading, never by dismissal (v1 `attentionKind`
  tail). Bell dot, bell filter and palette
  next-attention all read the same dismissed rank;
  palette Mark unread lifts a dismissal (v1
  `markUnreadSignals`).
- Bell right-click menu at the pointer (v1
  `ContextMenu`, 224 wide, 320 with mentions):
  `Mentions of you` label, reminder rows (at-sign,
  preview + group title description, press jumps and
  settles), per-group `Dismiss mentions in …`
  (check-check, menu stays open), `Notifications`
  label, `Show notifications`/`Show all threads`
  toggle, `Dismiss all` (check, disabled-dim with no
  claims). Escape closes; selecting a row closes
  except per-group dismissal, as v1 `keepOpen`.
- Dismiss all is v1 `dismissAllAttention`: dismissals
  at each claiming thread's `last_seq` plus the unread
  sweep over those threads. Mention reminders survive
  it. The daemon manual-unread sweep half has no local
  counterpart yet (unread is a session signal here),
  named, not faked.
- Mention reminders are real state, not menu paint:
  wire `members` marks group threads, daemon events
  fold through `attention::reminder_from_event` (v1
  rules whole: group only, assistant reply or inbound
  thread-message/agent-result parts, own typed text
  never, code/address `@you` never, preview collapsed
  and capped at 140), skipped while the group thread
  is the open one (v1 `noteMentionEvent`). Caps 5 per
  group / 50 total with coalescing, newest-first menu
  order, settle-once, per-group dismissal. A mention
  alone paints the blue done dot. Jump opens the group
  thread and reveals the mentioning turn through the
  existing pin-jump landing; the draft is per-thread
  and untouched. Dismissals/reminders are session-only,
  like the unread signal beside them; v1 persists them
  in list prefs — owed, named.
- Below-fold pill (v1 #50): pure rule ported whole
  (`attention::below_fold`: only below the last visible
  row, no anchor names nothing, waiting beats unread,
  one mark per thread, dismissed waiting does not
  count), painted as v1: 26px pill, 6px kind dot,
  `N waiting below · Title` / `N unread below · Title`,
  max-width 248, bottom-centred over the list; press
  scrolls the named row into view without moving
  selection (v1 `focusRow`). Named deviation: Rune at
  this pin reports no scroll offset or row visibility,
  so the fold anchor is the seeded viewport's estimated
  list height (560px, row heights approximated) and
  rows up to the last pill-revealed thread count as
  seen. A manual scroll past the fold therefore cannot
  retire the pill, and a much taller window can show it
  for a row already visible. The exit shrink-into-row
  animation is also not ported. Activity view reuses
  the Projects display order for the fold estimate.

## Measure (Δ8/255 whole-frame 1280x820 vs reference-7d6028d)

Seeded scenes carry no mentions, no dismissals, a
closed bell menu and a sidebar list that fits the
fold, so seeded frames are unchanged by construction;
CI snaps verify. Numbers recorded after CI below.

Gate: pending CI. New unit tests: mention preview
code/address rules, event reminder gating, caps/
coalesce/settle/order, dismissal rank tail,
dismiss-all sweep + mention survival, below-fold
waiting precedence + unanchored silence.

Not release-ready: unsigned, no device test.
