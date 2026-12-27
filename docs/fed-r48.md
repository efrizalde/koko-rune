# fed r48 — update-all machines + friendly ts names

Base `origin/main` f28121a (r47 merge). Judge re-verified:
koko main still `7d6028d`, read as text via `gh api`
(`settings/Machines.tsx` `Updates`, `settings/Updates.tsx`,
`machines/network.ts` `updateAllMachines`,
`packages/koko-client/src/networkSettings.ts`
`updateResultRows`/`updateSummary`, `types.ts`
`NetworkUpdateAllResult`, `forkMachine.ts`
`friendlyMachineName`, `machinesModel.ts` `isBehind`).

## Audit of the owed list at f28121a

Per-machine connections/merged lists still owed whole;
borrow opener still owed (`open_account_queue` dead-code);
SSH-add absent; update-all absent (no
`network.update_all` anywhere); `ts_name`/friendly names
absent (r46 deviation: generated name + friendly tailnet
name still showed generated and was offered for renaming).
Update-all was the smallest complete real-RPC slice;
friendly names ride the same status parse and fix the
r46 deviation, so both landed.

## Landed

- `MachineAction::UpdateAll` -> `network.update_all {}`
  (exact v1 wire), `MachineOutcome::UpdateAll`,
  `parse_update_all` (canonical/deduped ids, skip reasons
  verbatim; no started/skipped lists is unreadable, not
  "nothing updated").
- Updates section (live only, seeded snap unchanged):
  "Update all machines" button in the section header
  (`machines-update-all`, disabled busy, single-flight),
  summary line = refusal, else last result
  (`updateSummary` wording), else "{n} machines can
  update" / "Check for updates on your machines.";
  rows = result rows (started first "Update started",
  then skipped with daemon reason, unknown = "A
  machine") else per-machine pre-run rows (Offline /
  Ready to update when behind the local version /
  Check for updates) with current version trailing.
  Queue clears the old error (v1 `run()`); refusal
  settles on the summary, last rows stand, pane problem
  untouched.
- `friendly_machine_name` ported rule-for-rule;
  `parse_status` folds member names through it with the
  member's `ts_name` (now parsed, with `version`), so a
  generated name with a human tailnet name shows the
  tailnet name everywhere and leaves the "Name your
  machines" hint. Found rows' detail now carries
  `ts_name` (v1 TailnetSection: os · ts_name · Version).
- `is_behind` ported (numeric parts; missing/odd never
  behind) driving Ready-to-update + behind count.

Deviations: v1's update-run store (persisted phases —
downloading/restarting/failed, progress, per-machine
Retry via that machine's own connection, restarting
card status, spoken announcer) stays owed; rows here
are the daemon's started/skipped answer until the next
run, in-session only. No ts_name tooltip on the card
name yet (parsed and kept on the row).

Tests: machines_rpc wire/parse/rows/summary/isBehind/
friendly-name + status fold, rest busy/result/error
fold, fake-daemon `network.update_all` frame with exact
params.

Still owed (federation): per-machine connections +
merged threads/projects/tasks lists (+ tags/footer/
remote glyphs), borrow opener UI, update-run
phases/retry/persist, SSH-add environment dialog,
ts_name tooltip, second-machine device verification
(zero). Not release-ready: unsigned, no device test.

Gate: ohmyrust audit --changed 0 errors (11 pre-existing
file-size/clone warnings), `cargo fmt --check` clean,
clippy `--all-targets -D warnings` clean, targeted tests
green (update_all rpc/rest, fake-daemon machines session,
name hint, remove dialog). Full suite 641 passed, 1
failed: `bundle::spawn_health_reuse_and_kill` (bundled
kokod exits 127 in this environment, untouched by this
lane). First test compile OOM-killed under 12-lane load;
`-j 1` + `CARGO_PROFILE_DEV_DEBUG=0` landed it. Freed two
stale merged-lane target dirs (r33/r36) after disk quota.
