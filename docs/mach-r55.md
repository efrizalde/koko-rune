# mach r55 — update-run phases / retry / persist

Base `origin/main` e59b61c (r54 merged). Judge
re-verified at lane start: koko main still `a29d4c6`
(`a29d4c69c679027fd5a746fcc98b6c1097970745`, v0.5.2+3).
v1 read as text at that sha:
`packages/koko-client/src/updateRun.ts` + its tests,
`apps/gpuix/src/machines/network.ts`
(`updateAllMachines` / `retryMachineUpdate` / store
hydrate+persist), `apps/gpuix/src/settings/Machines.tsx`
(`Updates`, restarting card fold),
`apps/gpuix/src/settings/Updates.tsx`,
`apps/gpuix/src/settings/machineUpdatesModel.ts`,
`packages/koko-client/src/types.ts` (`DaemonUpdate`,
`MachineCard.update`/`features`).

## Audit (candidates vs tree at e59b61c)

- Per-machine connections / merged lists: fetch+cache
  r52, merged tasks r53; merged notes still owed (its
  toggle lives on the unported Notes page, so no honest
  dock-pane slice), remote thread open still a named
  refusal.
- Borrow opener: landed r51 (setup offers +
  `open_account_queue`); daemon-computed offers /
  Not-now-Never answers still owed.
- Clipboard-auto: landed r41, explicit send/paste r42.
- SSH: dialog + key-only probe r51; install/start/pair
  bootstrap legs still owed whole.
- Update-all: `network.update_all` + started/skipped
  rows r48; **update-run phases/retry/persist owed
  whole. This lane.**

## Slice

- `src/update_run.rs`: v1 `updateRun.ts` ported rule
  for rule — `begin_update` (optimistic Checking per
  member, following a running attempt by identity),
  `reconcile_updates` (presence authoritative, offline
  never completes/fails a restart, stale completed
  rows drop by age/superseding version, old terminal
  presence never finishes a new click, false-fail
  restart reads Updated, unsupported-on-newest reads
  Already-on), `accept_updates` (legacy members keep
  one-shot "Update started", skips explain versions),
  `fail_updates`, `update_run_summary` (incl. the
  180s "Waiting for {name}…"), `save/restore` (v1
  `{version:1, rows}` shape and field names, damaged
  file discards whole, 15-minute restore window), and
  `machine_updates_spoken` (v1 spoken model, progress
  stays out). Semver compare ported (prerelease rules).
- Wire inputs that were dropped: member `update`
  (`DaemonUpdate`) and `features` →
  `update_progress` (`update.progress.v1`) parse in
  `parse_status`, carried through the fold.
- Rest state: `update_run` replaces the one-shot
  `update_result`. Queueing Update-all begins Checking
  rows before the request and clears the old error
  (v1); the answer accepts, a refusal fails checking
  rows actionable under the summary error; every
  status fold (answer or `network.changed` push)
  reconciles and persists. Persisted to
  `machine-updates.json` in the app root, loaded live
  only at startup (seeded scenes keep no run, write
  nothing); a failed write is silent, next change
  retries (v1).
- Retry: failed rows paint v1's Retry button;
  `MachineAction::RetryUpdate` begins just that
  machine and runs `daemon_update.run {}` on its own
  connection — local socket for this machine, relay
  socket for a member (unreachable settles named,
  session stands). The answer reconciles that machine;
  a refusal fails the row and notices (v1 toast).
- Paint (v1 Updates.tsx): phase rows with status dot
  (red failed / warn updating / green check updated),
  `Failed: {text}` in red, download progress bar
  (160x3, `Download {n}%` label), trailing
  `current → target` while updating, summary from the
  run once a run stands, Update-all disabled while
  busy or any row is updating, polite announcer
  (`machine-updates-announcer`) outside the card.
  Machine cards read `Restarting…` with a warn dot
  while their row restarts (v1 card fold), never
  offline. Seeded scenes unchanged by construction
  (section is live-only), no Δ8 claimed.

Deviations/owed: hydrate is a synchronous startup load
(v1 hydrates async with a touched-set guard; same
outcome, no late replace possible here); the 180s
waiting summary recomputes at paint (no dedicated
timer; frames redraw on poll/events); retry of a
machine absent from the last status rides the relay
(v1 builds it from the connection record; rows here
only paint for listed members); busy spinner on
Update-all is the existing disabled button. Still
owed (federation): merged notes, remote thread
open/routing, SSH bootstrap legs, daemon-computed
borrow offers + offer answers, MachinesFooter,
glyph persistence/tooltip, ts_name tooltip,
second-machine device verification (zero).
Not release-ready: unsigned, no device test.

Tests: v1 `updateRun.test.mjs` cases mirrored in
`update_run` (begin, restart-offline+persist,
completion identity/target, old terminal, legacy/skip,
waiting/download, damaged persistence, false-fail,
stale restore, card-version/unsupported, later
attempt, mixed summary, fail+retry-single, spoken);
machines_rpc member update/features + retry
wire/parse; rest begin/accept/fail/retry fold +
persist round-trip; fake-daemon `daemon_update.run`
frame for the local machine.

Gate: ohmyrust audit --changed 0 errors (15
file-size/clone/raw-bool warnings, pre-existing
classes), `cargo fmt --check` clean, clippy
`--all-targets -D warnings` clean, targeted tests
21 passed (`update_` + `machines_session`, `-j 1` +
`CARGO_PROFILE_DEV_DEBUG=0`). Full suite not run
locally (12-lane disk-quota: two compiles died on
quota, landed after freeing this worktree's target);
CI gate stated plainly.
