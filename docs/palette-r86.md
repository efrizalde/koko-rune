# Palette r86 (vs koko `4dcaca7` v0.5.8)

Base `5829d3a`, branch `feat/r86-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx`,
`apps/gpuix/src/nav/keybindings.ts`, and
`apps/gpuix/src/nav/keys.ts` at `4dcaca7`
(via `gh api`); closes the Toggle dock / Rename
thread caps item owed in `docs/palette-r85.md`.

## Gap

- v1 binds `toggle-dock` (`mod+j`, Thread) and
  `rename-thread` (`f2`, Thread list, label
  "Rename") in its keybindings table
  (keybindings.ts:90,218), paints Toggle right
  sidebar's caps from the chord in force
  (Palette.tsx:283), and dispatches both from the
  chord in force (`dockShortcut` keys.ts:378,
  `renameShortcut` keys.ts:178).
- koko-rune had neither command in
  `src/keybindings.rs`: the palette rows painted
  fixed `Ctrl J` / `F2` caps (wrong on macOS for
  the dock, stale after any rebind, painted even
  when unbound), `mod+j` dispatched nothing, and
  F2 rename was a hardcoded press in `rest::key`
  that could not be rebound or unbound, and
  yielded to a focused terminal even for a custom
  binding (v1: only the shipped chord yields).

## Landed

- Both commands join the keybindings table with
  v1's labels/contexts/defaults, so Settings ›
  Keyboard lists them, the recorder/persistence
  cover them, and the palette rows paint
  `PaletteCaps::Bound(..)` like the r85 rows.
  Seeded palette scene unchanged off macOS
  (`Ctrl J` / `F2` resolve as before); on macOS
  Toggle right sidebar now paints ⌘J as v1.
- `kb_dispatch` gains both arms with v1's guards:
  Toggle dock acts on the home page outside
  Settings (palette open included, as v1's
  `dockShortcut` has no palette guard); Rename
  keeps the existing F2 guards (home, outside
  Settings/palette/sessions/dialog/find, open
  thread) with the terminal yield narrowed to
  the shipped chord. The hardcoded F2 block in
  `rest::key` is deleted; the shipped F2 press
  reaches the same rename through the table.
  Terminal ownership of the shipped `mod+j` off
  macOS is the existing `kb_dispatch` rule.

## Still owed (honest)

- Space tile is the initials arm only (no `logo`
  model).
- v1 conditional Suggested rows not yet listed
  here: Switch to recent thread (needs the
  thread-switcher MRU), project
  folders/repositories (no dialog yet — rows would
  be dead, so not listed).
- Notes/pulls page gating proper, once those pages
  exist (incl. v1's hardcoded `⌘N` on New note
  while on the notes page, and New thread's caps
  dropping on that page); pending-child arm of
  `canMarkUnread`.
- History validity here is surface-identity only;
  v1 `isNavEntryValid` also drops entries whose
  thread is gone.
- Themes group still omits v1's Live background
  row (waits for the live backdrop slice).
- The breathing animation on WorkingGlyph is not
  painted (still glyph, as in the sidebar).
- Thread rows name no machine while the scope
  spans machines (federation slice, with the
  machine filter).

## Verification

`rustfmt` on the touched files; targeted tests in
the lane return; full gates left to CI per lane
rules (1.5 shared CPUs, 12 lanes).
