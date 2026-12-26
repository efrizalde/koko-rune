# Pals RPC wiring (r37 lane PALS-RPC)

Base: `origin/main` 9112cb4 (r36 pals-ui + pals-rpc +
pals-memory merged). v1 judge: koko `6b5042c` v0.5.0
(pin, verified 2026-12-26 by parent lane).

## Audit (intent-only / no-op before this lane)

- `pals_ui::Intent` (open pal/group, new pal/group, set
  up, import) was recorded by presses and consumed
  nowhere: every Pals press was a no-op.
- `PalsUi.supported` was only ever set by seeded
  scenes: live, the section never painted and no
  `pals.*` call ever ran. `PalAction` (45 methods) had
  no daemon wiring; the four change notifications were
  dropped by the client.
- `memory.*` was already wired (r36, settings
  `Call::Memory`); only `memory.changed` re-reads were
  owed.

## Wired

- Daemon: `Command::Pals(PalAction)` runs
  `method()`/`params()` verbatim and settles as
  `Event::Pals`; `pals.changed` /
  `pals.groups.changed` / `memory.changed`
  notifications post typed events.
  `pals.channels.changed` still drops (no consumer
  surface yet, owed below).
- Feed: connect/reconnect queues `pals.list {}` +
  `pals.groups.list {}` (v1 re-reads on reconnect);
  queued list re-reads coalesce (v1 60ms window
  approximated). Answers fold into the shell (name,
  avatar preset/emoji/initial-disc for image+unknown,
  hue, pin/hide, created/activity stamps; group
  members + talking from an open round). Mark head
  follows v1 `palMark` precedence: attention ->
  Waiting, status error -> Error, paused -> Paused.
  Method-not-found hides the section/groups silently
  (`supported = false`, v1); any other list failure
  keeps the last rows.
- `pals.changed` re-reads `pals.list` (plus
  `pals.groups.list` on deletion);
  `pals.groups.changed` re-reads `pals.groups.list`;
  `memory.changed` re-reads the named scope's loaded
  memory lists + `memory.scopes` counts.
- Card press: `pals.open {pal_id}` (busy-guarded);
  the answer opens the canonical thread
  (`open_thread`/`pending_open`, composer follows).
  A refusal paints the daemon's line and rolls the
  card selection back.
- Honest refusals (notice, nothing faked): seeded /
  offline card press ("Not connected to kokod — this
  Pal was not opened."), group press, New Pal, Set up
  Pals, Import Pal, New group — their surfaces are
  not built yet, named as such. Offline queued
  mutations settle named; offline reads drop and
  re-read on connect.

## Still owed (exact)

- Surfaces behind the refusals: create sheet
  (`pals.create`/`pals.drafts.create`), onboarding
  set-up, import file picker
  (`pals.packages.inspect`/`install`), group chat
  (`pals.groups.messages`/`send`/`continue`/`stop`/
  plan) + new-group member picker
  (`pals.groups.create`), Pal settings/detail/drawer
  (update/flags/lifecycle/duplicate/delete/versions/
  avatar/learning/channels/move/export).
- Working/unread card marks from Pal threads' live
  state; Pal-owned threads filtered out of the
  ordinary chat list (until then a canonical thread
  absent from the lists can be yanked by a list
  refresh's `request_open`); preset portrait + uploaded
  avatar bytes (`pals.avatar.get`).
- `pals.channels.changed` consumer; card context
  menu, drag reorder, group row menu, multi-computer
  filter.
- RPC error codes through the daemon (method-not-
  found still matched on message text, house pattern).
- Parity % vs 6b5042c refs: no Pals reference frame
  yet; seeded scenes unchanged by this lane (presses
  only), no number claimed. Not release-ready:
  unsigned, no device test.

## Gate

fmt + clippy `--all-targets -D warnings` + unit tests
(feed fold/hide, open queue/params/settle, refusal
rollback, changed re-reads, memory scope re-read).
