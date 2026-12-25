# Tasks keyboard navigation (feat/tasks-r33)

rust-anything record from v1 `3a8730e` (latest main at lane
start): `apps/gpuix/src/tasks/TasksPage.tsx` window key
handler + `Hints`, `TaskList.tsx` focused paint,
`store.ts` (`focused`, `openTask`, `quickAdd`, `pick`,
`deleteTasks`).

## Why owed

The tasks hints bar already painted ↑↓ Move / Enter Open /
S Status / P Priority / Ctrl+Enter Send to agent, and Hide
hints persisted — but no key did anything: `src/rest.rs`
root `key()` had no tasks branch and there was no focused
task state at all. `docs/r5-tasks.md` owed list carried
"keyboard (j/k/c/s/p)".

## v1 record (3a8730e)

- Handler is page-scoped: settings/palette open or page
  not tasks → ignored. `cmd` = Cmd/Ctrl, off macOS not
  with Alt (AltGr). Menu open → ignored.
- ⌘N quick-add (before the typing guard). ⌘↵ opens the
  composer on the targets (selection, else open/focused)
  when no composer is open and not typing. Esc: composer
  open without detail → close composer; detail → back;
  selection → clear; else clear focus.
- Typing / quick-add / composer open → plain keys yield.
- ⌘A select all in sequence, ⌘⌫ delete targets at once
  (Undo toast), C quick-add, S/P open the status/priority
  menu on targets, X toggle selection, Enter opens the
  focused task, j/k/↓/↑ move focus clamped (from none:
  down = first, up = last; in detail, opens next/prev;
  ⇧ = range-pick), ←/→ cross board columns at the same
  row (skipping empty columns).
- Sequence: board columns flat; list groups flat with
  collapsed groups left out.
- Focused row wash alpha 0.06 (0.075 strong); focused
  board card 1.5px ink-0.14 ring. Row focus (click) sets
  `focused`; opening a task focuses it.

## Landed

- `Rest.task_focused` (index, `task_open` precedent) +
  `task_typing` (focus-change on search/quick-add/run
  fields, v1 `isTaskTyping`). Seeded scenes start
  unfocused, so seeded paint is unchanged.
- `tasks_key` in the root key entry, page/palette/dialog/
  settings gated: ⌘N, C, j/k/↑↓ (clamped, detail steps
  open), ←/→ board columns, Enter open, S/P, ⌘↵, ⌘⌫,
  Esc ladder, typing/quick/composer guard.
- Focused list row wash 0.06, focused board card ring;
  row/card press focuses as well as opens.
- Test `tasks_keyboard_moves_opens_and_cycles` covers
  sequence order, clamp, detail stepping, S/P cycle, Esc
  ladder, typing guard, C/⌘N, ⌘↵, ⌘⌫, board arrows.

## Deviations / still owed (honest)

- S/P cycle instead of opening the status/priority menu
  (menu still owed; detail cycle buttons are the standing
  substitute, keyboard now matches them).
- ⌘↵ from the list opens the detail hosting the run
  composer (v1 floats the batch composer over the list;
  batch composer/selection bar still owed).
- ⌘⌫ opens the existing delete confirm (v1 deletes at
  once with Undo; single-task Undo already exists after
  the confirm).
- X, ⌘A, ⇧j/k range-pick stay owed with the
  selection/batch bar. No scroll-into-view for a focused
  row below the fold yet (v1 `TaskWindow` does).
- Not release-ready: unsigned, no device test.
