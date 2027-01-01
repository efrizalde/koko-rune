# Palette r87 (vs koko `4dcaca7` v0.5.8)

Base `d63e6eb`, branch `feat/r87-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` and
`packages/koko-client/src/threadAttention.ts` at
`4dcaca7` (via `gh api`); closes the pending-child
arm of `canMarkUnread` owed in `docs/palette-r86.md`.

## Gap

- v1 shows Mark thread unread only when
  `canMarkUnread(selectedThread, { pending })`
  (Palette.tsx:327), which refuses when a delegated
  child waits on the reader:
  `signals.pending?.[thread.id]?.child`
  (threadAttention.ts:237), beside the
  parent/subagent/archived/awaiting-approval/failed
  refusals.
- koko-rune's palette gate in `src/rest.rs` checked
  those other refusals but not the pending child,
  so the row painted (and ran) for a thread whose
  delegated agent was waiting, even though the live
  signals already carry it
  (`projects::Signals::child_waiting`, fed by
  `pending_child_request` in `src/daemon.rs`).

## Landed

- The MarkUnread arm of the Suggested gating also
  refuses when
  `s.projects_ui.signals(&th.id).child_waiting()`.
  The thread's own pending request alone still
  shows the row, as v1 (only the child arm refuses;
  an awaiting-approval status is already refused).
  Seeded palette scene unchanged (no child pending
  there).

## Still owed (honest)

- Space tile is the initials arm only (no `logo`
  model).
- v1 conditional Suggested rows not yet listed
  here: Switch to recent thread (needs the
  thread-switcher MRU), project
  folders/repositories (no dialog yet — rows would
  be dead, so not listed).
- Notes/pulls page gating proper, once those pages
  exist (incl. v1's hardcoded `⌘N` on New note
  while on the notes page, and New thread's caps
  dropping on that page).
- History validity here is surface-identity only;
  v1 `isNavEntryValid` also drops entries whose
  thread is gone.
- Themes group still omits v1's Live background
  row (waits for the live backdrop slice).
- The breathing animation on WorkingGlyph is not
  painted (still glyph, as in the sidebar).
- Thread rows name no machine while the scope
  spans machines (federation slice, with the
  machine filter).

## Verification

`rustfmt` on the touched file; targeted test in
the lane return; full gates left to CI per lane
rules (1.5 shared CPUs, 12 lanes).
