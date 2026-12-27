# mach r52 — per-machine list fetch + cache feeding merged lists

Base `origin/main` 30853b7 (r51 merge). Judge re-verified at lane
start: koko main still `7d6028d` (v0.5.1) = pin = refs = bundled
kokod. No chase owed. v1 read as text at that sha:
`apps/gpuix/src/machines/hub.ts` (primary adopted, set connects
others, merged view), `backgroundSync.ts` (Light defers only
`terminal.activity`, lists always flow), `federated.ts`
(notes/tasks `machine:"all"` — separate, still owed).

## Audit (owed list vs tree at 30853b7)

- Per-machine connections: relay transport existed (account lane:
  grant + `/relay/{id}/ws` + `daemon.info` identity), but nothing
  read another machine's lists. **This lane.**
- Merged lists wiring beyond seam: seam + glyphs landed r51;
  `apply_lists` merged local-only. **This lane feeds it.**
- Clipboard-auto: landed r41, explicit send/paste r42. Not owed.
- Update-all: `network.update_all` wired (machines_rpc outcome);
  update-run phases/retry/persist still owed.
- Tailscale opener: Get Tailscale / What is this? intent-only,
  still owed (no opener seam in Rune shell yet).
- Second-machine verification: zero, still owed (device).
- MachinesFooter, merged tasks/notes, borrow-opener depth,
  SSH bootstrap, glyph persistence/tooltip: still owed.

## Slice

Daemon client now syncs other machines' lists and `apply_lists`
folds them through the r51 seam:

- Last `network.status` is held in the client (connect fetch,
  mutation answers, `network.changed` pushes;
  `network.machine.changed` re-reads status even with the pane
  hidden — federation needs membership, the UI fold is unchanged).
- `wanted_machines`: every non-local member while the network is
  on; readable = online + unpaused + paired. Readable machines
  are read over their existing relay socket (`projects.list` +
  `threads.list`), then subscribed once per socket
  (`events.subscribe` from the lists' head) so their
  list-moving events refetch just that machine.
- Cache is memory-only (v1 `MachineCache` narrowed; restart
  re-reads): unreachable/offline/paused/unpaired keeps the last
  copy marked `offline` with its last-seen stamp; removed
  member or network-off drops the cache; a machine never read
  contributes nothing. No invented rows, a failed read never
  ends the local session.
- `Lists.remote` carries the cache; `apply_lists` merges with
  the default space for remote-only projects, remote threads
  list under the merged row with `machine_id`/`own_project_id`
  (glyphs paint from the tag, machine filter reads
  `checkout_machines`). Stored drafts never restore onto a
  remote row (ids are per-machine).
- Remote open is an honest refusal: selecting another
  machine's thread names the machine and that opening from
  here isn't wired yet; selection unmoved, its id never sent
  to the local daemon. `request_open` likewise never opens a
  remote row locally after a refresh.

Deviations/owed: transcript/send/rename/archive routing over
the relay (the refusal above), delegated remote children
nesting (`merged.children` dropped in apply), replicated space
placements, disk-persisted offline cache + item cache, async
per-machine sync (a dead relay can hold the session loop for
one call timeout; commands queue, local notifications fold),
direct
(non-relay) routes + signed proof, MachinesFooter, merged
tasks/notes (`machine:"all"`), update-run phases, Tailscale
opener, second-machine device verification (zero). Remote-only
project ids are assumed not to collide with local ids (uuids
in practice; v1 scoped keys are the full answer). Seeded
scenes unchanged by construction (no remote lists seeded), no
Δ8 claimed. Not release-ready: unsigned, no device test.

Tests: `wanted_machines` unit (online/offline/paused/unpaired/
network-off), fake-daemon relay session extended (online member
read over relay, subscribe from head, merged-input `Lists`
asserted), `apply_lists` merge + refusal unit (same-repo one
row/two checkouts, remote-only project, named refusal,
selection unmoved, nothing queued to open).
