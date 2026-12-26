# Settings r38: computer.status driver row (vs koko `6b5042c`)

Base `28ce2f9`, branch `feat/set-r38`.

## Became real

- Computer use > Setup > Driver: entering the tab queues
  `computer.status {}` (v1 `Computer.tsx` mount poll;
  fresh read per entry, no idle poll). Live paint now
  resolves instead of the permanent "Checking…" left by
  the r29 honesty pass: Ready (with driver name +
  version, v1 `DRIVER_NAME`), Not installed, Not allowed
  (missing accessibility/screen-recording grant, v1
  `PermissionState` word), Not available here
  (unsupported OS, v1 copy), Not ready naming the first
  failing doctor check, Couldn't check when the read
  refuses with nothing held. A later refusal keeps the
  held status painted.
- Failing doctor checks get their own Setup rows (v1
  CheckRow/problem rows): `checkTitle` names, message +
  fix, "Not ready" value. `installed`/`enabled` checks
  stay folded into the Driver value.
- Seeded scenes unchanged ("Ready" reference seed), so
  parity snaps do not move.
- Pure parse/view in `src/computer_rpc.rs` with tests;
  settings fold test beside the storage fold test.

## Left

- `computer.setup` install/grant actions, driver Select
  (multi-driver machines), permission pane links,
  allowed-apps editor, notes list: still owed. The
  Driver row is a read, not setup.
- v1 polls every 4s while enabled+installed+not ready;
  here re-entry re-reads. No timer seam used.
- macOS own-row check hiding not replicated: failing
  permission checks paint as rows on every platform.
- Other hardcoded-claim panes remain honest-unknown
  live: integrations (`integrations.list`, full pane in
  v1), skills sync, marketplaces "2 sources".
