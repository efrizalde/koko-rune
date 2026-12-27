# R50 tasks in-place title/description editing

Lane `feat/tasks-r50` off `origin/main` `3e9c4c7`
(r49 merged). v1 judge koko `7d6028d`, read as text
via gh api: `tasks/Content.tsx`, `tasks/autosave.ts`,
`tasks/TaskDetail.tsx`, `shared/state/tasksModel.ts`
(`splitTaskBody`/`composeTaskBody`).

## Pick

`docs/behaviors-r49.md` §7 (tasks/spaces/schedules):
the biggest owed basic that fits one lane without a
substrate is in-place title/body editing — the detail
painted both as static labels, so a task could not be
renamed or re-described at all. (Drag reorder, spaces
rail drag/logo editor, schedules account/machine
picking and TimePicker all need drag/popover substrate
or daemon seams beyond one lane.)

## Landed

- Detail title edits in place (v1 `TitleField`):
  single-line field where the title sat, placeholder
  "Task title", Enter and blur commit with v1
  whitespace collapse + trim, Escape restores the
  saved title and sends nothing. The tasks-page
  Escape handler yields while an edit field is
  focused (it previously closed the detail).
- Description edits in place (v1
  `DescriptionEditor` shape): always painted,
  placeholder "Add a description…", Enter inserts a
  newline, blur commits, Escape commits. Plain text
  here — v1's rich markdown editor is owed (below).
  A commit recomposes the body around the criteria
  (v1 `composeTaskBody`: trimmed prose, blank line,
  checklist, trailing newline), so criteria survive
  a description edit untouched.
- Wire: new `TaskCall::SetTitle` →
  `tasks.items.update {id, title, expected_revision}`
  (v1 autosave patch shape); description rides the
  existing `SetBody`. Seeded rows mutate locally,
  never dial, as every other task mutation.
- Serialized content queue (v1 autosave chain, one
  revision-guarded call at a time): both fields dirty
  queues the title and defers the description until
  the settle, then sends it at the fresh revision.
  Criterion toggles mark the same in-flight slot, so
  an edit commit defers behind a toggle instead of
  conflicting with it.
- Failure keeps the typed edits (v1): the saved
  snapshot falls back to the row, buffers read dirty,
  the problem line names "Couldn't save the task. …",
  and nothing auto-retries — the next blur/Enter does.
- External change (`tasks.items.changed`/list)
  reseeds a clean buffer; a dirty buffer wins and its
  commit meets the revision guard honestly. The
  description is not reseeded while being typed in.

Seeded scenes unchanged by construction: the tasks
scenes paint the list/board, no detail is seeded, and
the fields only replace labels once tick has seeded
buffers for the open task. No parity % claimed.

## Owed, named

Rich description editor (markdown render, images,
slash menu, link open), criterion text editing +
add/remove rows, autosave draft persistence
(`koko.tasks.draft:{id}`; here a dirty buffer survives
close/reopen of the same task in memory only, and a
deferred commit flushes after close) + 700 ms
debounced body save, conflict choice UI
(use-theirs/keep-mine; here the guard failure +
problem line), Enter-in-title focus move to the
description, Escape blur/exit, edit-menu, v1 title
28/650 + description 15/24 metrics (detail layout
subset keeps 24/600 + 14), criterion `extra` lines
and fenced/heading checklist rules in split/compose.
Rest of §7 unchanged: tasks drag reorder, structured
`data.problem`, BatchChips popovers, tray pickers,
cmd/shift-click pick; spaces reorder/rail drag, logo
editor, attention dots, remembered chat, scoping;
schedules account/fixed-machine picking, TimePicker,
share, once-zone, delete session choice, title-bar
actions. Not release-ready: unsigned, no device test.
