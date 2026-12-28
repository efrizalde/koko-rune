# R56 tasks/spaces/schedules: Display ordering + show canceled

Lane `feat/tasks-r56` off `origin/main` `bf2682a` (r55
merged). v1 judge koko `a29d4c6`, read as text via gh
api: `shared/state/tasksModel.ts` (`sortTasks`,
`groupTasks`, `boardColumns`, `readTaskPrefs`,
`compareTaskKeys`, `rankBetween`), `tasks/TasksPage.tsx`
(`DisplayMenu`), `tasks/drag.tsx` (ordering rule).
Audit base `docs/tss-r55.md` owed list; r55 drag reorder
not redone.

## Audit of the owed list at bf2682a

- Tasks: board drag + CarryGhost need measured column
  geometry; BatchChips/tray pickers need popover
  substrate; grouping project/priority needs group
  headers/collapse/drag-region rework. But Display
  ordering was a static "Group by Status" label with
  vec-order paint: priority/updated prefs, showCanceled
  and external rank folding were all missing, and
  `status_changed_at` was not even parsed. That is the
  smallest complete slice: pure model + paint sort +
  prefs persistence, no substrate.
- Spaces: logo/icon editor + upload, project-drop
  rings, scoping beyond projects — all substrate-sized.
- Schedules: share, once-zone, move offer/always-on,
  delete session choice, picker popovers — protocol/
  popover-sized, none smaller than the tasks slice.

## Landed

- `TaskOrdering` (manual/priority/updated, v1 default
  manual) + `task_show_canceled` (v1 default false;
  canceled was always painted before). Display row
  gains "Order: Manual/Priority/Last updated" (cycles
  in menu order, the inline stand-in pattern) and
  Show/Hide canceled beside Show/Hide done.
- Paint sorts by v1 `sortTasks` within each status
  group/board column: manual = rank then
  `compareTaskKeys` (prefix, then number); priority =
  urgent first, no priority last, rank inside; updated
  = newest `updated_at` first; Done/Canceled always
  newest `status_changed_at` first (rank dead), except
  updated ordering which v1 applies outright. Search
  tiers unchanged. Status partitions sort first so the
  within-status comparator never compares across
  groups.
- External reorder now folds: `tasks.items.changed`
  upserts in place as before, but paint re-sorts by
  rank every frame like v1, so another client's drag
  repaints in its new slot. Seeded drag moves also
  land a `rankBetween` rank in the slot (live rows keep
  the daemon's answered rank), and seeded rows carry
  ranks in painted order so the seeded scene is
  unchanged (BET-7 before BET-6).
- Drag follows v1's ordering rule: `before` resolves
  only in manual ordering (Done/Canceled never), a
  same-status drop in priority/updated lands nothing,
  a cross-status drop still moves with
  `before_id: null`.
- Board gains the Canceled column exactly when v1
  `boardColumns` shows it (Display allows + has tasks);
  keyboard sequence includes it while painted.
- Prefs persist device-locally in `task-prefs.json`
  beside showHints/allMachines (`ordering`, `showDone`,
  `showCanceled`, v1 names), load with v1
  `readTaskPrefs` junk rules, seeded scenes never
  read/write. `status_changed_at` parsed from the wire.

Seeded scenes unchanged by construction: manual
ordering, done shown, canceled absent, ranks in
painted order, Display row closed. No parity %
claimed, none re-measured.

## Owed, named

Grouping by project/priority (headers, collapse,
drag regions), board drag, CarryGhost + springs +
edge autoscroll, BatchChips popovers, tray pickers,
board checkbox rest dimming, DisplayMenu as a real
anchored menu (inline row stand-in stays); spaces
logo/icon editor + upload, project-drop rings,
composer/notes/tasks/sessions scoping; schedules
share, once-zone conversion, move offer/always-on,
delete session choice, picker popovers, title-bar
actions. Not release-ready: unsigned, no device test.

Gate: see lane report (fmt/clippy/test + CI).
