# Round86 sidebar: Remote-machine child loads

Lane `feat/r86-sidebar` off origin/main `5829d3a`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`nav/remoteLive.ts` `loadChildren`/`onEvent`/
`readActivity`, `nav/remoteChildren.ts`
`RemoteChildStore`/`withRemoteChildren`, `nav/live.ts`
open-thread subscriptions). No parity number vs
`4dcaca7` claimed; seeded rows carry no other
machine, so seeded paint is unchanged.

## Gap

- The r85 remainder "remote-machine child loads":
  r85 taught the local daemon to load a parent's
  subagent/delegated children per parent, but a
  thread on another machine never got the same
  read. Its `threads.list` leaves children out like
  the local one, so a remote parent's same-machine
  child rows never appeared in the sidebar (only
  delegated children another machine started for a
  local thread nested, r59), and that machine's
  child events/archive had no held map to fold into.

## Port

- Held children ride each machine's cached lists
  (`MachineLists::children`, v1 `RemoteChildStore`
  by machine): list refetches carry them over, a
  machine leaving the wanted set drops them with
  its cache (v1 `dropMachine`), an offline machine
  keeps its last copy marked offline. Archived
  child ids tombstone per machine
  (`archived_children`), so a late `thread_updated`
  or stale read cannot bring the row back.
- Loads (`threads.list {parent_thread_id}` over
  that machine's relay, v1 `RemoteLive.loadChildren`)
  queue per (machine, parent) and drain in the
  session loop, coalescing a burst into one read.
  Triggers, as v1: an agent runtime task starting
  on that machine (not finishing — remote differs
  from local here), an activity summary with
  `active_agents`/`active_children` at work in its
  list answer, and opening a thread that machine
  lists (selection, or first cache after connect).
  A refused/unreachable read is swallowed (v1's
  catch); the local session never ends for it.
- The fold is v1's store rules, sharing the local
  fold (`fold_child_rows`): only child rows with a
  named parent land, an archived row removes and
  tombstones, a held row is never wound back past
  its `last_seq`, absence removes nothing, and the
  lists post only when a row changed.
- Live events fold at once (v1 `onEvent`):
  a `thread_created`/`thread_updated` child
  replaces its held copy, `thread_archived`
  removes and tombstones beside the r83 row/signals
  fold.
- Painting: `merge_lists` lists a held same-machine
  child with that machine's threads (machine tag,
  listed project remapped, own project kept), so
  Projects/Recents/Activity nesting, folds and
  dismissal read it exactly as a local child; a
  child the machine lists itself, or a local row
  with the same id, wins (v1 `withRemoteChildren`),
  so no id paints twice. Delegated origin children
  keep the r59 `children` path unchanged.
- Named deviations: the open-thread trigger infers
  the owning machine from the caches (the daemon
  command carries only the thread id; a local row
  wins, as v1's `selectedMachineId` split), and the
  activity trigger queues on each list answer
  naming working parents rather than only when the
  summaries object changes (v1 `readActivity` seen
  check) — the queue coalesces, so the cost is at
  most one extra relay read per refetch of a
  working parent.

## Remaining

- Remote delegations records
  (`delegations.remote_list`), create-coordinator
  draft-purpose plumbing (composer/send surface),
  remote-machine paging, and the r67 remainder list
  (hover prefetch, Reveal fade, card-press split,
  worktrees re-seed).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `remote_child_loads_match_v1` (`src/daemon.rs`:
started-only trigger, fold/stale/archive/tombstone),
`remote_same_machine_child_lists_with_its_machine`
(`src/merged.rs`). Verification recorded in the
lane report; full compile/test/clippy on CI.
