# Round58 projects parity: hover reveal, Activity sections, mark-all-read scope

Lane `feat/projpar-r58` off merge/r56 `891b5a6`
(r56 projects lane = clone dialog, merged `8e20ace`;
parity 96.4077/96.0904 vs koko `a29d4c6`, projects
95.67). v1 judge read as text at `a29d4c6`:
`sidebar/rows.tsx` (ThreadRow reveal, ActivityHeader,
ProjectsHeader mark-all), `sidebar/activity.ts`
(sections/settle), `nav/manualUnread.ts` +
`packages/koko-client/src/threadAttention.ts`
(`markAllReadTargets`), `nav/actions.ts`
(togglePin/archiveThread/setThreadSettled/wakeThread).

## Audit

Already real before this lane: Activity grouping
Pinned/Active/Working/Snoozed/Settled with snoozed
precedence + wake order; settle/reopen, pin, archive,
wake actions via context menu/palette with live
outbox + rollback; mark-all-read button clearing
unread; Settled disclosure inside project cards.

Missing/wrong vs a29d4c6:

- No hover reveal: v1 swaps the resting glyph (and
  the Activity relative time) for pin/unpin plus
  wake (snoozed), settle/reopen (Activity, where
  `canSettle`), or archive (Projects). Port rows
  painted the glyph only.
- Activity section headers were plain 400-weight
  labels, always open. v1 `ActivityHeader` is a
  28px card header (tint 0.04, settled dim 0.02,
  chevron, 600 label, count), press folds the
  section, Settled starts closed, and picking the
  Projects view forgets the Settled fold
  (`rememberedActivitySections`).
- Mark-all-read cleared every unread row including
  snoozed and other-machine threads, and never
  dimmed. v1 `markAllReadHere` scopes to this
  machine's awake unread threads (children,
  subagents, archived out), button dimmed at zero
  with scope tooltip either way.

## Landed

- Hover reveal on Projects/recents rows and Activity
  rows (`projects::hover_actions` + pure
  `hover_second`): pin/unpin first, then
  wake/settle/reopen/archive per v1 precedence
  (snoozed wakes in both views; Activity running/
  pending rows get pin only; Projects settled rows
  archive). 24px buttons, 15px glyphs, v1 labels/
  tooltips (`Pin`/`Unpin`/`Wake`/`Settle thread`/
  `Reopen thread`/`Archive`), keys `pin-{id}` etc.
  Presses ride the existing context-menu actions
  (`toggle_pin_at`/`settle_at`/`wake_at`/
  `confirm_archive`), so live outbox, coalescing
  and refusal rollback are unchanged. Rest paint is
  unchanged: reveal only replaces glyph/time while
  hovered.
- Activity sections: v1 card headers (28px, pl7/pr10,
  tint 0.04 / settled-dim 0.02, hover 0.075, hairline
  0.12, chevron 14, label 600, count 12 secondary,
  first section mt0 then 12), press folds/unfolds
  (`activity_collapsed` + `activity_settled_open`),
  Settled closed by default, Projects-view pick
  re-closes Settled. Header label
  `Collapse/Expand {section}, {count}`.
- Mark-all-read scoped (`rest::mark_all_read_count`
  + same filter in the sweep): unread, this machine,
  awake, non-child/subagent/archived. Header button
  dims at zero; tooltip/label `Mark all as read on
  this machine` / `No unread threads on this
  machine`.

## Parity

Projects 95.67 vs a29d4c6 stands as last measured;
no new Δ8 claimed. Rest-state seeded frames are
unchanged except `projects-activity{,-dark}`, whose
headers now paint v1 card geometry and whose Settled
rows fold shut by default — that moves the scene
toward the a29d4c6 ref shape but is unmeasured here:
the a29d4c6 reference frames are not filed in this
worktree (`parity/*/reference-a29d4c6/` absent), so
`xtask compare` had no ref to judge against. Next
measure round should re-score projects-activity
against the filed a29d4c6 refs.

## Deviations / owed

- Reveal is a swap, not v1's fade/slide `Reveal` +
  `PadTween`; glyph does not fade back. Pin glyph is
  the local PIN for both states (v1 pin/pinFilled
  artwork owed with icon-pack tail).
- Unread is still a local signal: no daemon
  manual-unread marks, so mark-all-read has no
  token sweep and another device's mark cannot
  stand (v1 `threads.unread.set` owed).
- Activity rows still lack the resting status glyph
  column and settled-row dimming; section fold state
  is session-only (v1 nav persistence owed).
- Hover prefetch of the thread's first page (v1
  #248) not ported. Not release-ready: unsigned, no
  device test.
