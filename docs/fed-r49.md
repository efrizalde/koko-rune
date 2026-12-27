# fed r49 — network/outbox push following

Base `origin/main` 53e4a79 (r48 merge; update-all landed
there, not redone). Judge re-verified: koko main still
`7d6028d`, read as text via `gh api`
(`apps/gpuix/src/machines/network.ts` `useNetwork` /
`applyNetworkChanged` / `refreshNetwork` / `loadOutbox`,
`packages/koko-client/src/machines.ts` `isNetworkStatus`,
`apps/gpuix/src/composer/outbox.ts` `watchOutbox`).

## Slice

`network.changed` / `network.machine.changed` /
`outbox.changed` push following for the Machines surface
(behaviors-r48 §1: "re-read on entry/settle only").
Previously all three notifications fell into the daemon
client's ignore arm; a machine joining/leaving/pausing
elsewhere, or outbox work moving, never repainted an open
Machines pane until re-entry.

## Landed

- `parse_network_changed` (machines_rpc): v1
  `isNetworkStatus` gate exactly — `enabled` boolean,
  `members` array, `self_machine.machine_id` string —
  then the existing status parse. A whole-status push is
  shown as-is with no `network.status` re-read (v1: a
  re-read would tick daemon discovery as if Machines
  were open); `{}` from an older daemon is no status.
- Daemon client: `network.changed` ->
  `Event::NetworkChanged(Option<Box<NetworkStatus>>)`,
  `network.machine.changed` -> `NetworkChanged(None)`,
  `outbox.changed` -> `Event::OutboxChanged`, folded in
  wire order between/inside RPC calls like every other
  notification.
- Rest fold (v1 `useNetwork`): whole status applies even
  pane-closed (no RPC; cache + follow-updates switch
  stay fresh), clearing only the problem line — shown
  code, doctor report, outbox rows, update rows stand
  (v1 emits status + cleared error only). Status-less
  push and outbox push re-read only while the Machines
  pane shows (`settings.open` + Machines tab): refresh
  for both, plus `outbox.list` for outbox (v1 `soon()` +
  `outboxSoon()`); closed pane never ticks discovery,
  entry already re-reads.
- Stale-read guard (v1 `pushes`/`seen`): each queued
  `Refresh` stamps the push count; a status answer from
  a read queued before a push drops whole (push stands,
  code included), its error still names. Mutation
  answers always apply. Offline/unsent drops keep the
  stamp FIFO aligned (`drop_machine_call`); the connect
  bootstrap read is unstamped and always applies.
- Push re-reads coalesce with a read already waiting to
  drain (queue-grain approximation of v1's 200ms
  debounce + fold-into-rerun; a burst is one read sent
  after the burst).

Deviations: no 200ms timer (coalesce-at-queue above; a
push arriving while its re-read is already in flight
queues one more read — v1 folds it into the rerun, same
net freshness, at most one extra read). The composer
pending-send consumer of `outbox.changed` (v1
`watchOutbox`: "Waits for …" chats opening/failing) is
not this slice — it needs the merged-list/pending-send
model, still owed whole. Per-machine relay
`network.changed` (v1 machine-set `scheduleSync`) also
owed with per-machine connections; this follows the
local daemon only, which is the machine the pane reads.

Tests: push-gate parse (whole status + `{}`/near-miss
rejects), rest fold (apply-as-is, code/problem
discipline, stale-read drop, fresh-read apply,
showing-only re-reads, coalescing, dropped-stamp
alignment), fake-daemon session (all four push frames
in wire order ahead of a settle).

Still owed (federation): per-machine connections +
merged threads/projects/tasks lists (+ tags/footer/
remote glyphs), borrow opener UI, update-run
phases/retry/persist, SSH-add environment dialog,
clipboard-auto, stolen-remove variant check, ts_name
tooltip, composer `watchOutbox`, second-machine device
verification (zero — no second machine has ever run
this; pushes proven against the fake daemon only).
Not release-ready: unsigned, no device test.

Gate: ohmyrust audit --changed 0 errors (pre-existing
file-size/clone warnings only), `cargo fmt --check`
clean, clippy `--all-targets -D warnings` clean, full
suite 656 passed / 0 failed (targeted push tests
included). First clippy under 12-lane load timed out
and was rerun; it caught the raw-bool pane parameter
(now `MachinesPane` enum) and a test initializer.
