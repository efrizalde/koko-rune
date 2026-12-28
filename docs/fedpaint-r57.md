# fedpaint r57 — remote-row machine naming + offline dim

Base `origin/main` b49f2c2 (r55 merged + report, pin
`a29d4c6`). Judge v1 `a29d4c6` read as text via
`gh api`: `sidebar/rows.tsx` (ThreadRow),
`sidebar/MachineBadge.tsx`, `sidebar/MachineFilter.tsx`
(`connectedRemoteNames`), `Sidebar.tsx`
(`SidebarMachines` provider), `machines/index.ts`
(`glyphOfMachine`).

## Audit (candidates vs tree at b49f2c2)

- MachinesFooter: absent on main, but the dirty
  federation-r56 lane already builds it whole
  (ci.yml, port-map, daemon.rs test, machines_rpc.rs
  footer text + outbox parse, main.rs footer paint +
  seed, rest.rs outbox fold). Not duplicated here;
  this lane touches none of those hunks (main.rs
  badge/thread_row/test only, projects.rs activity
  row, docs).
- behaviors-left §1 is current to r55 (not stale
  r52): merged painting still owed in pieces. The
  pieces below were carried-but-unpainted:
  `machine_offline` was stored on every remote row
  and never read by paint; the badge had no tooltip
  (comment claimed no tooltip host, but draft/
  worktree markers already use `.help`); Activity
  rows named no machine at all.
- Delegated remote children nesting
  (`merged.children` dropped in apply), glyph
  persistence, merged notes, remote thread open,
  second-machine verification: still owed, larger
  than one lane slice.

## Slice

- `remote_machine_name` ports v1
  `connectedRemoteNames`: only a connected remote
  machine names its rows. Local rows, a machine gone
  from the set, an offline machine, and a row whose
  merged copy is cached-offline (paused included)
  paint no badge and no name.
- Projects row badge gains the v1 `Tip` tooltip:
  full machine name, top side (label already
  carried it).
- Activity row bottom line gains v1's machine chip
  before the draft/worktree markers: h18, gap 4,
  max-width 80, server glyph 14 + name 12/500
  secondary truncated, key `machine-{id}`, tooltip
  and label `Remote machine: {name}` on the right;
  the row's aria-label becomes v1's
  `{title}, {project}, remote machine: {name}`
  (compare label after, as v1 orders it).
- Offline cached rows dim whole at opacity 0.5
  (v1 `remote.offline`) in Projects (incl. inline
  tag/rename forms) and Activity.

Seeded scenes carry no remote rows, so seeded paint
is unchanged by construction; no v1 ref frame for
remote rows, no Δ8 claimed. Not release-ready:
unsigned, no device test, no second machine.

Tests: `remote_machine_paint_names_only_connected_
remote_rows` (badge paints connected in Projects,
chip paints in Activity, neither paints offline in
either view, local/unknown machines never name a
row). Local test skipped: free RAM 125MiB < 500MiB
at lane time; CI on push is the gate.
