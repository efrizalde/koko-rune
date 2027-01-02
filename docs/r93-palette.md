# Palette r93 (vs koko `4dcaca7` v0.5.8)

Base `7a05503`, branch `feat/r93-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` and
`apps/gpuix/src/tasks/Glyphs.tsx` at `4dcaca7`
(via `gh api`).

## Gap

- v1 task rows paint the task's own status glyph:
  `taskItems` sets `icon: <StatusGlyph
  status={task.status} />` (Palette.tsx), a 14px
  ring per status in `tasks/Glyphs.tsx` — dashed
  inbox, hollow todo, the WorkingGlyph while
  running, needs-review/done/canceled in their
  status inks.
- koko-rune painted every palette task row with
  one generic tasks glyph at 15 in a fixed tint,
  so a running, done, or inbox task read the same
  in the palette even though the tasks page
  already paints the per-status glyphs.

## Landed

- `PaletteRowIcon::Task(TaskStatus)` (the old
  thread-only icon enum, renamed) rides each task
  row; paint reuses the tasks page's
  `status_glyph` at v1's 14 (size now a parameter,
  tasks-page callers keep 15), with Running
  painting the WorkingGlyph in taskRun ink exactly
  as a running thread row does. Seeded palette
  scene unchanged (no task row above the fold).

## Still owed (honest, carried from r92)

- Space tile is the initials arm only (no `logo`
  model).
- v1 conditional Suggested rows not yet listed:
  Switch to recent thread (needs the thread-switcher
  MRU), project folders/repositories (no dialog yet
  — rows would be dead, so not listed).
- Notes/pulls page gating proper, once those pages
  exist (incl. v1's hardcoded `⌘N` on New note while
  on the notes page, and New thread's caps dropping
  on that page). Titlebar nav also hides outright
  in Settings/notes/usage in v1 (`showNavigation`);
  Settings already hides here, usage still paints
  the toggle/arrows until that layout slice.
- Draft entries record no project, so v1's draft arm
  (drop when its project is gone) is not checked; a
  child entry lands on its recorded flat index (the
  parent surface), not the child.
- Themes group still omits v1's Live background row
  (waits for the live backdrop slice).
- The breathing animation on WorkingGlyph is not
  painted (still glyph, as in the sidebar).
- Thread rows name no machine while the scope spans
  machines (federation slice, with the machine
  filter).

## Verification

`cargo fmt`; targeted test
`palette_notes_themes_groups_and_task_order`
extended with the per-status row icons (Running
and Inbox). Result in the lane return; full gates
left to CI per lane rules (1.5 shared CPUs,
12 lanes).
