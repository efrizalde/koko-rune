# Pal avatar in thread rows/tab + pinned in Work tab (r44)

Base: `origin/main` `b5e628e`. v1 judge: koko
`9f61367` v0.5.1, delta P1#3 + P1#4
(`docs/v1-9f61367-delta.md`). Sources read at
9f61367: `pals/threadAvatar.tsx`,
`pals/PalDetailPane.tsx` (`PinnedSection` /
`PinnedRow` / `WorkTab`), `pals/PinnedSection.test.tsx`,
`transcript/pins.ts`, `transcript/pinJump.ts`,
`environment/PinnedMessages.tsx`,
`packages/koko-client/src/messagePins.ts` +
`pals.ts` (`palForThread`) + `types.ts`
(`MessagePin`, `ThreadsGetResult.pins`,
`threads.pins.set`, `message_pin_updated`).
v1 code read as text only, not run.

## Audit (before)

- No message-pin state anywhere: `threads.get`
  `pins` dropped, `message_pin_updated` unhandled,
  no `threads.pins.set` call site, Work tab had
  metrics/routines/tasks only.
- Pal avatar painted in the dock-open titlebar tab
  pill only (via `current_pal`, local Pals only);
  sidebar thread rows, palette/archived rows and
  the split-pane header always wore the harness
  mark, remote-computer Pals never resolved.

## Landed

- `pals_ui::thread_avatar` (v1 `useThreadPalAvatar`,
  `PalAvatar ?? ProviderMark`, keyed
  `thread-pal-avatar`, default size 14): lookup is
  local Pals first, then every remote feed
  (`PalsUi::thread_pal`). Wired into sidebar thread
  rows (incl. inline rename), the titlebar tab
  pill (18px, as before), palette active/archived
  thread rows, and the split-pane header. Ordinary
  threads keep the harness mark exactly.
- Pinned messages in the Pal Work tab (v1
  `PinnedSection`, #1911 — not the deleted rail):
  metrics, Pinned, hairline, Routines, hairline,
  Tasks. Newest first, four shown
  (`PINS_SHOWN`), `Show N more` / `Show less`
  quiet action, collapsible header with count,
  empty copy `Pin a message to find it here
  later.`, row = preview (2-line clamp), author
  (`You` / Pal name / `Untitled Pal`, `· Reverted`
  suffix + 0.7 opacity), relative pinned time,
  filled-pin unpin button.
- Data: `threads.get` `pins` fold
  (`parse_pins`, transcript order via v1
  `sortMessagePins`), `message_pin_updated` event
  fold (v1 `applyMessagePinEvent`, other-thread
  events drop), unpin via `threads.pins.set
  {pinned: false}` with v1 busy semantics (busy
  clears on failure with a named notice; success
  removes the row, daemon event converges).
- Jump: row press requests the jump (v1
  `requestPinJump`); poll reveals the turn row
  (`transcript::jump_to_seq`) once loaded, opening
  the thread first when needed.

## Owed / honest limits

- Pinning a message from the transcript (the
  pin/unpin affordance on message rows) is not in
  this lane; pins arrive from the daemon/other
  clients and can be unpinned here.
- The environment-panel pinned list
  (`environment/PinnedMessages.tsx`, ordinary
  threads) is not ported — task scope was the Pal
  Work tab, explicitly not a rail.
- Jump into unloaded older history: a loaded
  transcript without the turn drops the jump
  (older-history paging owed, same seam as find).
- Reverted-from-loaded-blocks detection (v1
  `rewoundTurnIds`) not ported; the daemon's
  `reverted` flag paints.
- Remote Pal avatar bytes: remote rows paint the
  shared avatar core; uploaded-image fetch for a
  remote machine's Pal follows the existing
  remote-avatar limits.
- Seeded pal-detail scenes now paint the empty
  Pinned section (v1 9f61367 shape); parity vs
  9f61367 refs is the refs lane's measure, no
  number claimed here. Not release-ready:
  unsigned, no device test.
