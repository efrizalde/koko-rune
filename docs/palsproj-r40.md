# Pals sidebar / projects (r40 lane PALS-PROJ)

Base: `origin/main` 885522e. v1 judge: koko `6b5042c`
v0.5.0. Sources read at 6b5042c:
`apps/gpuix/src/pals/GroupsSection.tsx`,
`CreateGroup.tsx` (`DeleteGroupDialog`), `groups.ts`
(`openGroup`/`askDeleteGroup`/`deleteGroup`), plus
`docs/v1-6b5042c-delta.md` and the r36-r39 Pals /
projects lane docs.

## Audit (before)

- The task's projects 89.505 was the r37/r38 measure;
  proj-r38 already landed the empty Pals section in
  the projects (and find/terminal) scenes, 95.5850 at
  the r39 measure. But every other sidebar-bearing
  seeded scene still painted no Pals section, so all
  project/thread rows sat ~54px above the 6b5042c
  refs (which always carry "Pals / No Pals yet" when
  no Pal exists): sidebar 94.3700, transcript
  92.0650, dock 91.4621 at r39.
- Group rows had no menu: no right-click /
  Shift+F10 / overflow, no Open/Settings/Delete…,
  `pals.groups.delete` never queued, no delete
  confirm (owed since pals-groups-r38).

## Landed

- Sidebar scenes seed the empty Pals section like
  projects/find/terminal already did:
  `seed_transcript` (transcript, dock, palette,
  running, queued), `seed_composer`, `seed_draft`
  (draft + picker), `seed_rail_usage`, and the
  sidebar-selected/connecting/reconnecting/
  unavailable closures. Only the supported flags
  are set, so full-Pals scenes keep their cards;
  live paint is unchanged (section still renders
  nothing until the daemon answers, v1).
- Group row menu (v1 `GroupRow`): same menu from
  right-click (at the pointer), Shift+F10 / Menu
  key on the focused row (below the row), and the
  hover/focus/menu-open overflow (replacing the
  talking dot, v1). Panel 190 wide, v1 order:
  Open, Settings, separator, Delete… (red).
  Outside press or Escape closes; arrows move the
  active row (wraps), Enter picks. Rows are
  focusable; Enter/Space opens.
- Delete… asks v1 `DeleteGroupDialog` (448):
  "Delete “{name}”?", v1 copy verbatim, Cancel /
  Delete group; busy-guarded
  `pals.groups.delete {group_id}`, refusal toasts
  the daemon's line and keeps the dialog (v1),
  success drops the group, closes it if open,
  toasts "Deleted {name}".
- Settings opens the group (v1
  `openGroup(id, 'settings')` page switch) and
  names the owed sheet ("Group settings aren't in
  this build yet.") instead of faking it; offline
  refuses named and rolls the row selection back.
- Seeded scenes `pals-group-menu{,-dark}`,
  `pal-group-delete` (+ CI snaps), eye-checked:
  menu under the Release crew row, overflow shown,
  Projects below on ref geometry.

## Measure

Local seeded snaps (CpuPainter) Δ8 whole-frame vs
`reference-6b5042c`, before = r39 CI measure at
aa1a9a0 (local projects reproduce CI within 0.03:
95.75/95.47 vs 95.73/95.44, unchanged by this lane):

- sidebar-selected 97.77 / 97.60 light/dark
  (surface was 94.3700)
- transcript light 95.80 (surface was 92.0650)
- dock-changes light 95.23 (was 92.89)
- composer-draft light 98.01 (composer surface
  was 94.2450)

CI re-snap owed at merge for the exact surface
numbers; no mean claimed here.

## Still owed (exact)

- Group settings sheet (rename/members/reply mode
  via `pals.groups.update`, organizer,
  keep-talking) behind the Settings row.
- Drag reorder of Pal cards (order file + Move
  up/down already here); preset portraits.
- Projects: full Folders editor for existing
  projects (alias/access, preview, browse),
  filter agent/tag dimensions, remote-machine
  folder browsing (projects-r38 list unchanged).
- Not release-ready: unsigned, no device test.

## Gate

fmt + clippy `--all-targets -D warnings` + unit
test (group menu pick/settings-open/delete
ask/confirm/refusal/success). `CARGO_BUILD_JOBS=1`.
