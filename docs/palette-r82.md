# Palette r82 (vs koko `4dcaca7` v0.5.8)

Base `2c0b3ae`, branch `feat/r82-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`); r81's owed items are all blocked on
missing models (space logo, thread-switcher MRU,
folders/repositories dialog, notes/pulls pages,
pending-child signal, live backdrop, nav-history
thread ids, federation), so this closes the next real
gap found beside them in `run`.

## Landed

- **Running a palette row closes Settings, as v1.**
  v1 `run` closes the palette, then closes Settings
  for every row except Settings itself and Go back /
  Go forward, so a thread, theme, project, or command
  picked from a palette opened over Settings lands on
  its result. koko-rune closed Settings only on a few
  arms (New thread, Open Tasks, history thread, notes);
  the rest — thread rows, theme rows, Toggle right
  sidebar, Resume session, Settle/Snooze, space and
  project commands, Copy surface, and the folder-panel
  intercepts — left Settings covering the result.
  `close_settings_for_palette_run` now runs before the
  command (and in the `run_palette_tx` AddProject /
  AddGroup intercepts, which bypass `run_palette`),
  exempting Go back / Go forward; the Settings and
  Machines arms reopen Settings themselves, and
  Schedules rides with Settings as on the arms that
  already closed both. Seeded palette scene unchanged:
  Settings is closed there.

## Still owed (honest)

- Space tile is the initials arm only (no `logo`
  model); space caps ignore macOS/rebound chords.
- v1 conditional Suggested rows not yet listed here:
  Switch to recent thread (needs the thread-switcher
  MRU), project folders/repositories (no dialog yet —
  rows would be dead, so not listed).
- Notes/pulls page gating proper, once those pages
  exist (incl. v1's hardcoded `⌘N` on New note while
  on the notes page); pending-child arm of
  `canMarkUnread`.
- History validity here is surface-identity only; v1
  `isNavEntryValid` also drops entries whose thread is
  gone.
- Themes group still omits v1's Live background row
  (waits for the live backdrop slice).
- The breathing animation on WorkingGlyph is not
  painted (still glyph, as in the sidebar).
- Thread rows name no machine while the scope spans
  machines (federation slice, with the machine filter).
- Non-thread meta paints one size/ink (12 `dim(0.55)`)
  where v1 splits it: task key and theme meta at 10
  `muted(t, 0.79)`, project path at 12 `muted(t, 0.79)`.

## Verification

`cargo fmt` on the touched file; new test
`palette_run_closes_settings_like_v1` (theme and thread
picks leave Settings + Schedules, Settings row still
opens it). Targeted test result in the lane return;
full gates left to CI per lane rules (1.5 shared CPUs,
12 lanes).
