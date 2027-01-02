# Palette r90 (vs koko `4dcaca7` v0.5.8)

Base `941b6d4`, branch `feat/r90-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at
`4dcaca7` (via `gh api`).

## Gap

- v1 steps the highlight from the clamped active row:
  `active = Math.min(highlight, Math.max(0, flat.length - 1))`,
  `latest.current = active`, and `move(step)` wraps
  from `latest` (Palette.tsx, `flat`/`active`/`move`).
  Paint and Enter already used that clamped row here,
  but Down/Up and Emacs Ctrl+N/P stepped from the raw
  `palette_highlight`. When the list shrank under the
  highlight without a query/tab change (daemon
  archived/message rows landing, a thread going, a
  Suggested row's gating flipping), the shown row was
  the last one while the next key jumped from the
  stale index: highlight 10 over 3 rows showed row 2,
  Down landed on row 2 again (`11 % 3`) instead of
  wrapping to row 0, Up landed on row 0 instead of 1.

## Landed

- `palette_move(highlight, len, step)` in
  `src/rest.rs` ports v1 `move`: clamp to the active
  row first, then wrap; an empty list leaves the
  highlight untouched. All four step sites (Down, Up,
  Ctrl+N, Ctrl+P) go through it, replacing the four
  open-coded raw-index steps. Seeded palette scene
  unchanged (highlight in range, same steps).

## Still owed (honest, carried from r88)

- Space tile is the initials arm only (no `logo`
  model).
- v1 conditional Suggested rows not yet listed:
  Switch to recent thread (needs the thread-switcher
  MRU), project folders/repositories (no dialog yet
  — rows would be dead, so not listed).
- Notes/pulls page gating proper, once those pages
  exist (incl. v1's hardcoded `⌘N` on New note while
  on the notes page, and New thread's caps dropping
  on that page).
- Draft entries record no project, so v1's draft arm
  (drop when its project is gone) is not checked; a
  child entry lands on its recorded flat index (the
  parent surface), not the child.
- Titlebar forward arrow still dims by stack
  emptiness only, not movable/valid entries.
- Themes group still omits v1's Live background row
  (waits for the live backdrop slice).
- The breathing animation on WorkingGlyph is not
  painted (still glyph, as in the sidebar).
- Thread rows name no machine while the scope spans
  machines (federation slice, with the machine
  filter).
- Hovering a row does not move the highlight (v1
  `onMouseMove` with its stationary-pointer guard);
  the Rune hover callback carries no pointer
  coordinates, so the guard cannot be ported yet.

## Verification

`cargo fmt` (touched file already formatted;
checked), targeted test
`palette_move_steps_from_clamped_active_row`
(in-range wrap both ways, stale highlight 10 over 3
rows wraps Down to 0 and Up to 1, empty list holds).
Result in the lane return; full gates left to CI per
lane rules (1.5 shared CPUs, 12 lanes).
