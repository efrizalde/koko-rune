# r89 rest — tasks search announcer

Gap: the Tasks page had no screen-reader announcer; searching
tasks said nothing.

Evidence (judge koko v1 `4dcaca7`, read via `gh api`):

- `apps/gpuix/src/tasks/tasksSpoken.ts`: browsing/loading stays
  silent; a trimmed query names its count (`1 task matches
  “fix”.` / `3 tasks match “fix”.`), zero matches speak the
  empty line word for word.
- `apps/gpuix/src/tasks/TasksPage.tsx:237-240`: `tasksSpoken`
  fed the query, `visible.length`, `loaded`, and
  `` `${emptyTitle}. ${emptyBody}` ``; painted as
  `tasks-announcer` (role status, aria-live polite, 1x1
  invisible) at the page root, above the detail/list split.
- `apps/gpuix/src/tasks/tasksSpoken.test.ts`: the six cases
  ported into `tasks_spoken_mirrors_v1_cases`.
- Current code before this lane: no `tasks-announcer` /
  tasks spoken line anywhere in `src/rest.rs` (grep), while
  palette/terminal announcers already existed.

Port (`src/rest.rs` only): `tasks_spoken` mirrors the v1
helper; `tasks_view` mounts the existing zero-size polite
`crate::spoken::announcer("tasks-announcer", …)` at the page
root with the visible count and `task_loaded || tasks_seeded`
as v1's `loaded`. Invisible/out of flow, so seeded snaps are
unchanged.
