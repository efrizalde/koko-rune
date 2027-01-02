# Palette r92 (vs koko `4dcaca7` v0.5.8)

Base `8d5cb0b`, branch `feat/r92-palette`.
Judge: v1 `apps/gpuix/src/nav/history.ts` and
`apps/gpuix/src/nav/TitleBar.tsx` at `4dcaca7`
(via `gh api`); closes the titlebar-arrow item
owed since `docs/palette-r88.md` (r91 closed the
hover item from `docs/r90-palette.md`).

## Gap

- v1 dims each titlebar arrow by whether it has
  somewhere to go: `useNavigationAvailability`
  (history.ts `availability`: back =
  `settingsOpen || canMoveNavHistory(-1)`, forward
  = `!settingsOpen && canMoveNavHistory(1)`, where
  moving needs a valid entry naming another
  surface, `findNavTarget`), painted as
  `ChromeIcon disabled={!canBack}` /
  `disabled={!canForward}` (TitleBar.tsx).
- koko-rune's palette Go back/Go forward rows
  already gated on exactly that (r88), but the
  titlebar arrows did not: Back never dimmed, and
  Forward dimmed by stack emptiness only. A stack
  naming only the current surface or a deleted
  thread painted a lit arrow that went nowhere,
  Forward stayed lit inside Settings, and Back
  painted lit with no history at all.

## Landed

- `nav_availability` in `src/rest.rs` ports v1
  `availability` once; the palette rows and both
  titlebar arrows (`src/main.rs`) share it,
  replacing the two open-coded palette checks and
  the emptiness check. Dim paint reuses the
  existing measured forward-arrow dim for both.
- Seeded palette scene unchanged (its seeded back
  entry is movable, forward stack empty: same
  paint as before).

## Still owed (honest, carried from r90)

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
  the arrows here still paint (dimmed/lit per
  availability) until that layout slice.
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

`cargo fmt` on the touched files; targeted test
`nav_availability_dims_arrows_with_nowhere_to_go`
(empty stacks, current-surface-only stacks,
movable entries, Settings back-lit/forward-dark,
deleted-thread-only stacks once loaded). Result
in the lane return; full gates left to CI per
lane rules (1.5 shared CPUs, 12 lanes).
