# Round88 projects: card press split

Lane `feat/r88-projects` off `11caac8`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/rows.tsx`
(`ProjectHeader`, `ProjectActions`) and
`sidebar/model.ts` (`buildRows` active), read as
text via gh api. The gap was recorded broken in
`docs/projects-r60.md` ("card-press split") and
carried in every remaining list since. No parity
% claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

Rune's project header always toggled the fold.
v1 splits the press: the active project — no
thread selected and the open draft targets it
(`buildRows` `active`) — toggles its fold under
the stronger header tint (ink 0.09 over the 0.04
card tint, hover included); an inactive project's
header starts a new thread in it
(`newThread(project.id)`); while the inline
rename is open the header press does nothing.
Folding stays reachable through the chevron,
v1's own disclosure button (`aria-expanded`,
"Collapse project" / "Expand project"), which
Rune painted as a dead glyph.

- `project_header_active` / `project_header_press`
  (`src/projects.rs`): the active verdict and the
  press split, pure and unit-tested.
- `project_block` (`src/main.rs`): active tint,
  split press (toggle vs
  `rest::new_thread_in_project`), chevron as the
  disclosure button with expanded state and a
  direction that follows the forced-open list
  while filtering.

Known approximation: an id-less seeded card is
never active (the draft carries no project id),
so its header always opens the draft; live cards
carry daemon ids. Project drag consumption and
the file-drop header states are not ported here.

## Remaining

- Context-menu Settle row (`src/rest.rs`
  `sidebar_menu_rows`, shared surface) still offers Settle
  where the stamp is absent; Projects/Recents root-row
  mark dim 0.6 (`src/main.rs` thread rows, shared).
- Create-coordinator header button still paints
  without press/label/tooltip (v1
  `ProjectActions` opens a coordinator-purpose
  draft; needs the draft purpose +
  `coordinator.open` seam), New-thread header
  label/tooltip wording, truncated project-name
  tooltip, group RepoBadge + member-count label,
  draft marker on the header.
- Live run anchor for recent-activity ordering,
  omitted counts in the remaining surfaces,
  monitoring signal, manual-settled distinction, hover
  prefetch, Reveal fade, `threads.unread.set`,
  project favicon plate on `ProjectMark`.
- Settings>Projects remaining fields as recorded in
  `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `project_header_press_splits_active_from_inactive`
(active verdict incl. id-less card, toggle /
new-thread / renaming split) and the
`projects_org_create_and_search_interactions`
segment rewritten to v1 semantics (inactive
header opens the draft without folding, chevron
folds Gamma and reopens it). fmt, clippy, and
targeted test results are recorded in the lane
return; no parity % claimed here beyond that
evidence.
