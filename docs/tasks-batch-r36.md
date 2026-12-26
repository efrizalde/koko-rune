# Tasks selection / batch bar / status+priority menus (feat/taskspace-r36)

rust-anything record from v1 `tasks/{SelectionBar,TaskMenus,
TaskList,TasksPage,batch}.tsx`, `tasks/store.ts` (`pick`,
`updateMany`, `deleteTasks`), `shared/state/tasksModel.ts`
(`USER_STATUSES`, `PRIORITY_LABEL`, `PRIORITY_MENU_ORDER`).
Behaviors §7 owed: selection/batch bar, status/priority
menus (cycle buttons stood in), selection keys.

## Landed

- Selection state by identity (daemon id live, seeded key):
  checkbox press toggles (row press still opens), `x`
  toggles focused, Cmd/Ctrl+A selects the painted sequence,
  Shift+j/k/Up/Down range-picks from the anchor (v1 `pick`:
  range adds the span, anchor kept; plain pick re-anchors).
  Selected row wash 0.08/0.095 dark, filled checkbox;
  selected board card ring. Filter change and list/delete
  folds prune selection to known/shown rows (v1).
- Selection bar (v1 44 pill over the foot): "{n} selected",
  Status, Priority, Delete, Clear selection. Hints bar
  switches to v1's selecting variant; hints off still
  shows the bar (`footVisible`).
- Status/priority menus replace the cycle buttons: detail
  property buttons, bar buttons, and S/P all open the menu
  on the targets (selection, else open/focused); user
  statuses Inbox/To do/Done/Canceled, priorities
  No priority/Urgent/High/Medium/Low, checked when every
  target carries the value. Picking applies to all targets
  (v1 `updateMany`: one `tasks.items.update` per live row,
  each settles on its own; seeded rows mutate locally).
  Esc closes the menu; S/P switch it while open.
- Batch delete (bar Delete, Cmd/Ctrl+Backspace on a
  selection): v1 `deleteTasks` at once, no confirm; live
  rows queue soft deletes, drop on settle, and both/all
  land under one Undo notice ("{n} tasks deleted", Undo
  restores each). A lone task keeps the existing confirm.
  Esc ladder: menu, composer, detail, selection, focus.

## Owed (honest)

- Bar primary "Send to agent" + batch composer
  (`tasks.items.send_batch`, combined/separate modes,
  BatchChips) not landed; no send button paints on the
  bar rather than a fake one. Cmd+Enter on a selection
  still opens the focused task's single run composer.
- Status menu's trailing "Send to agent…" row (same
  batch composer), ProjectMenu, MoreMenu (schedule /
  move up-down), drag reorder, cmd/shift-click row pick
  (press events carry no modifiers here; checkbox/x/
  Shift-range cover selection), board-card checkbox
  (hover-shown in v1), menu click-outside close and
  anchored positioning (fixed overlay spot), menu
  keyboard navigation.
- Not release-ready: unsigned, no device test. Seeded
  scenes start unselected, so seeded paint is unchanged;
  no parity % claimed.
