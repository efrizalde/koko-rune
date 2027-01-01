# Round87 sidebar: Remote delegation records

Lane `feat/r87-sidebar` off origin/main `d63e6eb`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`nav/remoteDelegations.ts`
`RemoteDelegationStore`/`RemoteDelegations`/
`RemoteRecordOverlay`, `packages/koko-client/src/
delegations.ts` `withRemoteRecords`/
`remoteRecordWins`/`remoteChildStandIn`,
`nav/live.ts` record triggers, `state.ts` overlay).
No parity number vs `4dcaca7` claimed; seeded rows
carry no other machine, so seeded paint is
unchanged.

## Gap

- The r85/r86 remainder "remote delegations
  records (`delegations.remote_list`)": a child
  delegated to another machine lists on that
  machine, and this app's copy of that list is
  only as fresh as its connection there. The
  delegating daemon follows the child itself and
  records every change, but nothing here read or
  followed those records, so a sidebar child
  could say Working long after it ended (its
  machine offline here, its end missed, the app
  restarted), and a recorded child the other
  machine's list lacks had no row at all.

## Port

- Held records (`RemoteRecordStore`, v1 store):
  keyed by task, each stamped with a write
  version so a read sent before a notification
  cannot drop its record; an older or unchanged
  copy changes nothing. The store outlives a
  reconnect (run loop carries it), so known
  parents re-read on the next connection, the
  open thread included (v1 `reread` on open).
- Reads (`delegations.remote_list` per parent)
  queue and drain in the session loop, once per
  parent per connection (v1 `ensure`); a failed
  read keeps what was known and may be asked
  again, an unknown-method answer marks the
  daemon too old until reconnect/resync.
  Triggers, as v1: opening a local thread, an
  activity summary with `active_children` at
  work, and a listed remote child still saying
  it works with no record held. The
  more-than-one-machine gate reads the last
  `network.status`; membership not yet known
  allows one read.
- Live changes fold at once
  (`delegations.remote_changed`): a child made
  on its machine or ended also re-reads that
  machine's lists (v1 `needsListRead`); progress
  alone does not. A resync hint
  (`delegations.remote_resync`) re-reads every
  known parent.
- Painting (`merged::apply_remote_records`, v1
  `withRemoteRecords` by `delegation.task_id`,
  now parsed onto the row): a listed child whose
  copy still says it works takes the record's
  end — unless the copy changed after the
  target's own end stamp, a child woken again,
  which the record does not follow. A recorded
  child the lists lack gets a stand-in row under
  its local parent (parent's project/folder,
  record's title/harness/clocks, tagged with its
  own machine so it opens there); unacknowledged,
  already-listed and parentless records get no
  second row.
- Named deviations: the Starting/Stopping/
  Unreachable words have no row surface here, so
  a stand-in paints the delegation status word
  (running/completed/failed/cancelled) the other
  child rows paint; launch-row records
  (`launchState`) are the transcript surface, not
  this lane.

## Remaining

- Create-coordinator draft-purpose plumbing
  (composer/send surface), remote-machine
  paging, and the r67 remainder list (hover
  prefetch, Reveal fade, card-press split,
  worktrees re-seed).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `remote_record_store_matches_v1`
(`src/daemon.rs`: parse, older/unchanged put,
read-vs-notification version, replace/moved),
`remote_records_overlay_and_stand_in`
(`src/merged.rs`: stale copy settles, woken copy
wins, stand-in, no second row). Verification
recorded in the lane report; full
compile/test/clippy on CI.
