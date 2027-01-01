# Round85 projects: nested child wears its machine badge

Lane `feat/r85-projects` off `6a8738a`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/rows.tsx` (`ChildRow`)
and `sidebar/MachineBadge.tsx`, read as text via
gh api, plus `docs/projects-r84.md` remaining
items. No parity % claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

The r84 remaining list named the child machine
badge as missing a local signal; the signal now
exists (root rows already resolve
`remote_machine_name` and paint `machine_badge`),
so this lane closes it in its own file. v1
`ChildRow` paints `MachineBadge` after the
title/pending badge when the child's machine is
named (`machineName && machineId`), so a child
another machine runs says so on its own row.
Rune's `child_row` painted no badge in any view
(Projects, Recents, Activity all share it).

- `child_machine_badge_visible`
  (`src/projects.rs`): connected remote only —
  local, offline-cached, unknown-machine and
  lone-machine-network children paint none
  (v1 `showMachineGlyph`, as on root rows).
- `child_row`: badge after the pending badge,
  before the trailing result glyph / Dismiss,
  reusing the root rows' badge paint (14px
  monogram, name tooltip/label) unchanged.

Shared touch (noted, one word): `machine_badge`
in `src/main.rs` is now `pub(crate)` so the
child row reuses the same paint instead of a
copy.

## Remaining

- Context-menu Settle row (`src/rest.rs`
  `sidebar_menu_rows`, shared surface) still offers Settle
  where the stamp is absent; Projects/Recents root-row
  mark dim 0.6 (`src/main.rs` thread rows, shared).
- Live run anchor for recent-activity ordering, child
  hold/Leave + visibility window, local children list,
  omitted counts, monitoring signal, manual-settled
  distinction, hover prefetch, Reveal fade,
  `threads.unread.set`, card-press split, child
  stopped glyph (no local phase signal), project
  favicon plate on `ProjectMark`.
- Settings>Projects remaining fields as recorded in
  `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `child_machine_badge_only_for_connected_remote`
(no machine, connected remote, local, offline,
unknown, cached-offline, two-machine, lone-machine).
fmt, clippy, and targeted test results are recorded
in the lane return; no parity % claimed here
beyond that evidence.
