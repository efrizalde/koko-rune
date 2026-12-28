# R58 tasks: tray pickers + per-project send prefs

Lane `feat/tasks-r58` off `merge/r56` `891b5a6` (r56 tasks
`3d6b2bd` verified in tree: Display ordering + show
canceled). v1 judge koko `a29d4c6`, read as text via gh
api: `tasks/RunComposer.tsx`, `tasks/BatchChips.tsx`,
`composer/Tray.tsx` (WorkspaceTrayChip labels),
`packages/koko-client/src/permissionModes.ts`
(`onlyFullAccess`). Audit base behaviors §7.

## Audit / slice choice

Owed: board drag, CarryGhost + springs + edge autoscroll,
BatchChips popover menus, tray
provider/model/permission/project/worktree pickers.
Board drag needs measured column/card geometry the board
paint does not carry (variable card heights, equal-grow
columns, no viewport width in state) — substrate-sized.
The tray was the coherent basics-first slice: sends
silently used the app composer's picks, `use_worktree` /
`base_branch` never rode the wire at all, a global task
could not choose its project, and nothing persisted.

## Landed

- Tray row in both run composers (single non-follow-up +
  batch): provider / model / permission chips, project
  chip while a picked task is global (v1 `needsProject`),
  worktree chip (`New worktree` / `Checkout`, v1 labels)
  for a git project. Press cycles — the inline stand-in
  for v1's popover menus, named owed below.
- Choices seed at composer open exactly as v1's
  `useState` initializers: project = single task's own,
  else first project; choices = that project's saved
  send prefs. Cycling the project loads the new
  project's choices (v1 `ProjectPickChip.onPick`).
- Resolution mirrors v1 derivations: saved provider wins
  while its kind is available, else fallback (app
  composer pick, else first available; empty catalog =
  seeded-rail pick as before); model/effort from choices
  (provider pick clears both, model pick takes its
  default effort); permission = saved pick else composer
  mode, antigravity locked to `full-access` (v1
  `onlyFullAccess` kind leg); worktree = git project and
  pick not off (default on). Guards keep v1 copy/order:
  provider, project, combined-projects (now against the
  tray project pick).
- Persistence (the basics): choices save only when a
  send settles — never on pick, never on failure — with
  resolved provider/permission written back, per project
  (`global` key when none), other projects' entries
  kept, in `task-send-prefs.json` under the app root with
  v1 field names (`provider{kind,instance}`, `model`,
  `effort`, `permissionMode`, `useWorktree`,
  `baseBranch`). Junk reads as unset. Seeded scenes
  never read/write.
- Wire: `use_worktree` always rides `tasks.items.send` /
  `send_batch` common params (v1 sends the bool);
  `base_branch` rides only with a worktree pick.
  `Project.is_git` now parses from `projects.list`
  through `ProjectRow` into the UI project row.

Seeded scenes unchanged by construction: run composers
are closed in seeded scenes, seeded sends still refuse.
No parity % claimed, none re-measured.

## Owed, named

Board drag + CarryGhost/springs/edge autoscroll/settle
landing; BatchChips + tray popover menus (TasksChip /
BatchModeChip / provider/model/permission/project menus
as anchored popovers, account instance picking, branch
chip + `git.branches` fetch — a saved `baseBranch`
already rides the send), supported-permission-modes
clamping (not held in the catalog row), settings
`default_provider` / `default_permission_mode` as the
fallback source (composer picks stand in), follow-up /
new-run toggle, board hover checkbox, menu
outside-close/anchor/keyboard nav, scroll-into-view,
rich description editor + criterion editing + draft
persistence. Not release-ready: unsigned, no device
test.

Gate: see lane report (targeted tests + fmt + clippy).
