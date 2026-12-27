# R46 tasks/spaces/schedules behavior

Lane feat/tasks-r46 (base origin/main 09a1116; v1 judge
koko latest main re-verified `7d6028d` =
7d6028db3a54f758dffb2b936c56197fc121367b, read as text
via gh api: spaces/keys.ts + keys.test.ts,
platform/keys.ts, spaces/current.ts,
schedules/store.ts, schedules/SchedulesPage.tsx,
schedules/ScheduleEditor.tsx, schedules/format.ts,
tasks/QuickAdd.tsx).

## Audit of the owed list at 09a1116

- Tasks keyboard/batch/menus/search: landed (r33/r36/
  r45). Counts landed (All/project exclude done,
  Recently done fresh-only). Still owed, verified in
  code: drag reorder (no task drag in src/rest.rs; v1
  tasks/drag.tsx + CarryGhost/GhostItem), quick-add
  scope chip (submit scope still follows filter/
  selected project; no chip/menu, v1 QuickAdd
  PickerChip over Global + space projects), structured
  `data.problem`, title/body in-place editing.
- Spaces: filter/rail/editor/delete/move/palette
  switch/active persistence landed (r28). Still owed:
  reorder + rail drag, logo/icon editor + image
  upload, attention dots, per-space remembered chat,
  MoveToSpace "New space…" row + move Undo,
  composer/notes/tasks/sessions scoping. Digit keys
  were owed — landed here.
- Schedules: editor/create/update/preview/run/delete/
  approve/mark_seen/model+effort landed. Still owed:
  account picking, fixed-machine picking (a fixed
  schedule shows its machine; cycling moves it
  home/any), TimePicker popover (typed HH:MM field),
  share in repo file, title-bar More menu seam,
  once-zone conversion, delete session choice.
  Duplicate + summary countdown were owed — landed
  here.

## Landed

- Spaces digit keys (v1 spaces/keys.ts whole unit):
  `space_for_digit` 1-8 by position, 9 the last;
  Ctrl+1-9 on macOS, Alt+1-9 elsewhere (Ctrl+digits
  pick tabs there; AltGr Ctrl+Alt never matches);
  only with 2+ spaces, never while a terminal has
  focus, other modifiers/digits past the list not
  consumed. Wired in the root key entry after the
  rebindable chords (a custom Alt+digit binding still
  wins off macOS), switching through the rail tile's
  persisted `set_active_space`. Tests mirror v1
  keys.test.ts case for case (mapping, mac picks,
  beyond-list, modifier rejects, terminal focus,
  one space, off-mac Alt vs Ctrl/AltGr) plus root
  entry consumption on this platform.
- Schedules duplicate (v1 `duplicateSchedule`):
  Duplicate button with the editor's title-bar
  actions (v1 More menu; menu seam owed with Share).
  Queues `schedules.create` with the stored
  schedule's draft fields renamed "{name} copy" and
  `enabled: false` — paused, never runs twice;
  identity/run/repo marks dropped with the draft
  fields, unsaved editor edits are not the copy's.
  Settle joins the list, opens the copy clean (v1
  createSchedule publishes it open) and toasts
  "Copy created, paused" on the notice pill; refusal
  names "Couldn't duplicate the schedule. {reason}"
  in the editor, open schedule untouched.
- Schedules summary countdown (v1 `countdown`):
  accent label beside the summary headline, v1 words
  and boundaries ("now" within the minute, "in 5
  min", "in 3 h 12 min", "in 14 h", "in 3 days",
  nearest-minute rounding); paused/finished carry no
  next run and no countdown, unparseable stamps paint
  none. Painted from the frame's now (v1 re-renders
  each minute; this build repaints on its poll
  cadence).

Seeded scenes unchanged by construction: no spaces
seeded (digit keys inert), the schedules scene opens
no editor (no Duplicate button, no summary card), so
no parity % claimed and none re-measured.

## Owed, named

Tasks drag reorder, quick-add scope chip/menu,
structured `data.problem`, in-place title/body
editing; spaces reorder/rail drag, logo/icon editor
+ upload, attention dots, per-space remembered
chat, move Undo + "New space…" row,
composer/notes/tasks/sessions scoping; schedules
account picking, fixed-machine picking, TimePicker
popover, share, More-menu/title-bar seam, once-zone
conversion, delete session choice, cross-machine
holder/project translation. Not release-ready:
unsigned, no device test.
