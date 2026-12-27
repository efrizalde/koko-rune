# fed r47 — tasks quick-add scope chip

Base `origin/main` 1b48e1e (r46 merge). Judge re-verified:
koko main still `7d6028d`, read as text via `gh api`
(`tasks/QuickAdd.tsx`, `tasks/store.ts` `quickAdd`,
`spaces/current.ts` `useSpaceProjects`/`scopedProjects`,
`spaces/MoveToSpace.tsx` + `spaces/store.ts`
`moveProjectToSpace`).

## Audit of the owed list at 1b48e1e

- Federation: per-machine connections/merged
  threads/projects/tasks lists still owed whole (no
  merged-list model in src; single-daemon tags stay
  local/none-recorded); borrow opener still owed
  (`open_account_queue` dead-code, queue engine tested);
  clipboard-auto + explicit send/paste + terminal
  Paste from… landed (r41/r42/r46); update-all absent
  (no `network.update_all`); SSH-add absent.
- Tasks: drag reorder, structured `data.problem`,
  in-place title/body editing still owed; quick-add
  scope chip was owed — landed here. Batch depth
  (send_batch combined/separate, selection bar) landed
  r36.
- Spaces: reorder/rail drag, logo/icon editor +
  upload, attention dots, per-space remembered chat,
  MoveToSpace "New space…" row + move Undo,
  composer/notes/tasks/sessions scoping still owed;
  digit keys landed r46.
- Schedules: account picking, fixed-machine picking,
  TimePicker popover, share, once-zone conversion
  still owed; duplicate + countdown landed r46.
- Usage chart / tz db: still owed (no chart model, no
  timezone source; reset line still UTC).

Biggest complete bounded slice: the quick-add scope
chip — a whole v1 unit (seed rule, chip, menu, submit
scope) with no new connection model invented.

## Landed

- `task_quick_project` (`None` = Global) +
  `task_quick_scope_open` state. Every open path
  (palette New task, Cmd+N, `c`, sidebar +, empty-state
  New task) goes through `open_quick_add`, which seeds
  the pick by v1 `quickAdd`'s home rule: Global filter
  is global, else the selected thread's project.
  Reopening re-seeds, as v1's fresh request does.
- Chip in the quick-add row (v1 `PickerChip` quiet sm,
  maxWidth 160, `task-quick-project`): dot + name +
  chevron; label is v1's `name` rule (Global / project
  name / "Project" when the pick no longer resolves).
- Menu (v1 Menu align end): Global first
  (`task-quick-project-global`), then the active
  space's projects (`task-quick-project-{id}`,
  `useSpaceProjects` scoping via `project_in_space`;
  free-chat excluded — it is the global home, never a
  second row), checked on the current pick; picking
  sets the scope and closes. Escape closes the menu
  before any other tasks key.
- Submit sends the chip pick (`scope`/`project_id` on
  the wire via the existing `TaskCall::Create`), not
  the filter — a pick made in the menu wins, and an
  unresolved pick still submits its id, as v1 does.
  Seeded submit carries the pick's id + name. Cancel
  and the create settle close row and menu together.

Deviations: v1's `project:` filter and draft-project
home legs collapse into the selected-thread leg (this
client's filter has no project arm); the chip dot is
accent/global-dim, not v1 `ProjectDot`'s per-project
hue (no project-hue model here); menu position is the
house absolute panel, not anchored to the chip's
measured rect; the row keeps its Create/Cancel buttons
(v1 is Return-only — pre-existing divergence, untouched
so seeded scenes stay put). Seeded scenes paint the
quick row closed, so no parity % claimed.

Tests: seed rule (selected project / Global filter),
menu rows (Global + in-space only, free-chat excluded),
name fallback, chip pick wins at live submit (exact
`TaskCall::Create`), seeded submit id+name + close.

Still owed: per-machine connections + merged lists,
borrow opener, update-all, SSH-add; tasks drag/
problem/in-place editing; spaces reorder/logo/
attention/remembered chat/move Undo + "New space…";
schedules account/machine picking, TimePicker, share,
once-zone; usage chart, tz db. Not release-ready:
unsigned, no device test.
