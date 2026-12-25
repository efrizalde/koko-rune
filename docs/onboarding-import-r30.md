# Onboarding import engine (r30)

Judge: v1 `efrizalde/koko` `04b022b` (v0.4.5, latest main at
dispatch and re-verified at lane start),
`apps/gpuix/src/onboarding/projectsStore.ts` + `projects.ts` +
`ProjectsScene.tsx`, wire shapes in
`packages/koko-client/src/types.ts` (`SessionsScan`,
`SessionsImportJob`, `sessions.scan_projects/scan_get/scan_cancel`,
`sessions.import_all/import_get/import_cancel`).

## Recorded v1 behaviour

- Scan starts once per flow run (`startScan`, Projects mount; Agents
  may start it early), keeps running across Back; rows stream in via
  `sessions.scan.changed`, each carrying the whole scan.
- Rows: one per root (duplicates folded), missing folders counted and
  dropped (`hiddenNote`), Suggested (git + ≥3 recent) newest first
  with hand-added folders on top, fresh Suggested rows arrive
  pre-checked, selection capped at `MAX_IMPORT_ROOTS = 500`.
- Modes: Latest 50 (`LATEST_CHATS`), All chats, Don't import chats;
  row count lines `Last 50 of 323` / `43 chats` / `Project only` /
  `No past chats` (added). Added folders always import with
  `limit: 0` so they still become projects.
- Choose a folder: local native panel → `addFolder` (top of
  Suggested, checked); remote machine → project dialog browser, the
  added project joins the list.
- Import: one `sessions.import_all {roots, scan_id}` for checked
  rows newest first, `scan_id: null` while the scan still runs;
  controls lock from that moment; progress via
  `sessions.import.progress`, end via `sessions.import.finished`;
  a finished job never goes back to running; a failed start unlocks
  and names the error beside the button. Primary reads `Continue`
  while importing. Free-chat/finish cancels a running scan;
  reopening resets the store.
- Harness chips: unavailable harnesses fold away; a harness whose
  installed instances all failed reads `Codex history couldn't be
  read.`

## Ported (this lane)

Module-level engine in `src/onboarding.rs` (v1's store shape: scan
survives Back, import survives Continue), calls riding the already
drained sessions seam (`sessions::Call` scan/import variants in
`src/sessions.rs`, settled back into the engine; no `main.rs` /
`daemon.rs` / `rest.rs` edits):

- `sessions.scan_projects {}` queued from `tick` on Agents/Projects
  when a client is connected; seeded/offline scenes never queue and
  paint the seeded rows exactly as before.
- Scan fold: duplicate-root fold, missing-folder count, Suggested/
  Others split newest first, fresh-Suggested pre-check with seen set
  (uncheck sticks), 500 cap, harness failure line, scan error line,
  hidden-folders note, `Scan again` rescan.
- Choose a folder: native `Tx::open_folder` → added row on top of
  Suggested, checked, limit 0.
- `continue_projects` starts the real `sessions.import_all` with
  v1 roots/scan_id rules when scan rows are checked; mode and
  checkboxes lock; primary reads `Continue`; per-row import lines
  (`Waiting` / `Importing 25 of 50` / `45 imported · …` /
  `Couldn't import`) and overall percent paint in the scene.
- Progress polling: `sessions.scan_get` / `sessions.import_get`
  twice a second from `tick` (import keeps polling after Continue);
  finish/free-chat sends `sessions.scan_cancel`; reopen resets.
- Failed import start unlocks and names the daemon error; no import
  is claimed started without a daemon answer.

## Still owed

- Daemon notifications (`sessions.scan.changed`,
  `sessions.import.progress`, `sessions.import.finished`) need a
  `daemon.rs` `on_notification` seam; polling stands in meanwhile
  (same state, up to ~0.5s behind).
- Remote-machine Choose-a-folder arm (project dialog browser).
- Import handoff summary on Connect/finish (v1 `ImportSummary`:
  names, chats, skips detail) and `sessions.import_cancel` Stop.
- Arrival/FLIP row animation, harness chips, Select all/Clear wave,
  Others collapse, age lines — scene paint is functional, not yet
  the full v1 list choreography.
- Startup gate still owed in the shell (nothing auto-opens
  onboarding live yet), so the engine is exercised only when the
  flow is opened (Settings About "Setup Again").
