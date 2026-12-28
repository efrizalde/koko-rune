# R59 tasks: BatchChips popover menus

Lane `feat/tasks-r59` off main `2d39651` (pin `74e7be7`,
parity 96.4961/96.2044 as handed to the lane). v1 judge
koko `74e7be7`, read as text via gh api:
`tasks/BatchChips.tsx`, `tasks/RunComposer.tsx` (chip
placement), `composer/Menu.tsx` (PickerMenu/PickerItem/
PickerLabel geometry). Owed list: `docs/tasks-r58.md`.

## Audit / slice choice

Owed: BatchChips popover menus, tray
provider/model/permission/project/worktree popover
pickers, branch chip + `git.branches`. BatchChips was
the one coherent slice: the batch composer still inlined
one remove row per task and cycled the mode on press,
where v1 has two tray chips with upward menus. Tray
pickers and the branch chip stay owed whole (below);
composer queued-tray files untouched.

## Landed

- Tasks chip (`task-batch-tasks`, "{n} task(s)") opens
  the v1 TasksChip menu: 320 wide, "Tasks in this run"
  label, rows 26px (key 52 muted, title / "Untitled
  task", remove control labelled "Remove {key} from
  this run"), rows past 264 scroll. Removal keeps the
  menu open (v1 `keepOpen`); removing the last task
  closes composer and menu. Inline per-task rows gone.
- Mode chip (`task-batch-mode`) paints only while more
  than one task is picked (v1 `picked.length > 1`; it
  previously showed for a lone remainder) and opens the
  BatchModeChip menu: 256 wide, "Run tasks as",
  Separate runs / "One agent per task" and One run /
  "One agent for all tasks" with a check on the current
  mode; picking sets the mode and closes (no more
  press-to-cycle).
- House popover seam reused: popover fill, 1px wash
  border, radius 12, soft shadow, 4px padding (the
  `task_menu_view` panel), zero-height anchor under the
  chip row with the settings-select outside-press scrim
  (v1 `onMouseDownOutside`), menus float up 8px above
  the chip row (v1 side top, sideOffset 8). One menu at
  a time; chip press toggles; Escape closes the menu
  only, never the composer under it (v1 PickerMenu);
  open/settle/Hide clear any open menu.

Seeded scenes unchanged by construction: the batch
composer is closed in seeded scenes. No parity %
claimed, none re-measured.

## Owed, named

Tray provider/model/permission/project/worktree popover
pickers (press still cycles, r58), branch chip +
`git.branches` fetch, account instance picking,
supported-permission-modes clamping, BatchChips exact
chip-width anchoring for the mode menu (fixed 104px
offset; tasks-chip width varies with the count),
PickerMenu keyboard nav / highlight / focus return,
board drag + CarryGhost/springs/edge autoscroll,
follow-up / new-run toggle, board hover checkbox,
scroll-into-view, rich description editor + criterion
editing + draft persistence. Not release-ready:
unsigned, no device test.

Gate: see lane report (unit test + fmt; no full local
build per lane memory bound, CI gates clippy/test).
