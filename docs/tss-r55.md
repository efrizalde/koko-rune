# R55 tasks/spaces/schedules: task drag reorder + mouse pick

Lane `feat/tasks-r55` off `origin/main` `e59b61c` (r54
merged). v1 judge koko `a29d4c6` re-verified latest at
lane start and end, read as text via gh api:
`tasks/{drag.tsx,store.ts,CarryGhost.tsx,GhostItem.tsx}`,
`shared/state/tasksModel.ts` (`dropAction`, ordering,
`sortTasks`). Audit base `docs/tss-r53.md` owed list.

## Audit of the owed list at e59b61c

- Tasks: drag reorder + CarryGhost, BatchChips popovers,
  tray pickers, cmd/shift-click pick, board checkbox rest
  dimming owed. The r53 "needs drag substrate" note is
  stale: Rune `on_drag` is already in use (Pals card
  reorder, terminal selection), and the list paints fixed
  metrics (headers 41/50, rows 40), so the drop layout
  resolves from pointer travel without measured bounds.
  Batch depth (BatchChips popovers, tray pickers) still
  needs popover substrate.
- Spaces: reorder landed r51 twice over (dialog Move
  up/down, rail menu + `spaces.reorder`); remembered
  chat/follow/attention dots landed r53. Still owed:
  logo/icon editor + upload (identity glyph set absent),
  project-drop rings, composer/notes/tasks/sessions
  scoping beyond projects.
- Schedules: account picking landed r52, fixed machine +
  TimePicker columns r51, duplicate + countdown r46.
  Still owed: share, once-zone conversion, move
  offer/always-on, delete session choice, picker
  popovers proper, TimePicker popover + centre-scroll.

Biggest complete slice: list drag reorder with the
cmd/shift-click pick the same press owns in v1
(`finishClick`).

## Landed

- Press on a list row arms a drag (v1 `beginTaskDrag`);
  past 5px it lifts, the source row dims to 0.35 (v1
  `useTaskDragOpacity`), and the target resolves against
  the layout measured at press — status regions in
  painted order, `before` the first candidate whose
  midpoint is below the pointer (v1 `resolveTarget`,
  manual ordering, the only ordering this client paints;
  Done/Canceled take no `before`, rank is dead there).
  The drop slot paints an accent insertion line (top of
  the `before` row, under the group's last row for
  end-of-group).
- Drop actions are v1 `dropAction`: Running opens the
  run composer ("Send to agent", never for a running
  task), Needs review refuses ("Cannot drop here", red),
  the rest move. The hint paints on the target group
  header here; v1 rides it under the CarryGhost (owed,
  below).
- Move queues `tasks.items.update {id, status,
  before_id}` (`before_id: null` at group end / Done /
  Canceled, never omitted), routed to the owning machine
  under a merged read like every other task update.
  Nothing paints as moved before the settle (v1
  `updateTask` is not optimistic); the settle upserts the
  answered row and repositions the vec to the dropped
  slot, since paint order inside a group is vec order
  here (v1 re-sorts by rank every render). Open/focused
  indices follow their task. Failure names "Couldn't
  save the task." and leaves the order untouched.
  Seeded rows reposition locally, never dial.
- Escape cancels an active drag before any other tasks
  Escape claim; an active drag eats its release press
  once (v1 `suppressTaskClick`), so a drop never also
  opens/picks the row it started on. Dropping back on
  the exact home slot sends nothing (v1 re-sends the
  same rank write; named deviation).
- Cmd/Ctrl-click toggles the pick and Shift-click
  range-picks on list rows and board cards (v1 `pick`
  via `finishClick`); plain press opens as before.

Seeded scenes unchanged by construction: no drag is held
there, so rows paint opacity 1 with a zero-width border
(draws nothing) and no hint paints; no parity % claimed,
none re-measured.

## Owed, named

Board drag (no measured column/card geometry here),
CarryGhost + row-shift springs + edge autoscroll +
settle landing (need measured bounds/scroll), BatchChips
popovers, tray pickers, board checkbox rest dimming,
Display grouping/ordering prefs (priority/updated —
drag assumes manual, v1 default), external reorder
folding by rank (`tasks.items.changed` upserts in place);
spaces logo/icon editor + upload, project-drop rings,
composer/notes/tasks/sessions scoping; schedules share,
once-zone conversion, move offer/always-on, delete
session choice, picker popovers, title-bar actions.
Not release-ready: unsigned, no device test.

Gate: see lane report (fmt/clippy/test + CI).
