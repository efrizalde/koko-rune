# Palette r85 (vs koko `4dcaca7` v0.5.8)

Base `6a8738a`, branch `feat/r85-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` and
`apps/gpuix/src/nav/keybindings.ts` at `4dcaca7`
(via `gh api`); closes the Suggested-caps item owed
in `docs/palette-r84.md`.

## Landed

- **Suggested caps read the chord in force.** v1
  paints `kbd(chordCaps(commandChord(id)))` for New
  thread (`new-chat`), Split right, Close pane, Go
  back/forward, Snooze thread, Mark thread unread,
  Next attention, and Copy surface (Palette.tsx
  277-333), dropping the meta when unbound.
  koko-rune hardcoded the shipped defaults, so a
  rebound chord painted stale caps, an unbound one
  still painted, and Go back/forward painted
  `Alt ←/→` on macOS where v1 ships `mod+[`/`mod+]`.
  The Suggested table now carries a `PaletteCaps`
  per row (`Empty` / `Fixed` / `Bound(id)` in
  `src/rest.rs`); `Bound` resolves through
  `s.settings.keybindings.chord(..)` +
  `Chord::cap_parts`, the r84 space-row treatment.
  Find in thread (a curated row here, not a v1
  palette row) binds to `find-in-thread` the same
  way. Wake still carries no caps, as v1.
  Seeded palette scene unchanged off macOS (every
  default resolves to the caps it replaces); on
  macOS Go back/forward now paint ⌘[ / ⌘] as v1.

- **Fixed caps stay fixed where v1 hardcodes
  them:** Settings `⌘,` (Palette.tsx:362) and
  Capture note `⌘⇧N` (Palette.tsx:485, Notes group,
  untouched). Toggle right sidebar (`Ctrl J`) and
  Rename thread (`F2`) also stay `Fixed`: v1 binds
  them (`toggle-dock`, `rename-thread`) but neither
  command is in koko-rune's keybindings table yet,
  so there is no chord in force to read — adding
  them is a keybindings-lane change (table rows
  plus dispatch), not palette-owned.

## Still owed (honest)

- Toggle dock / Rename thread caps above, once
  `toggle-dock` / `rename-thread` join the
  keybindings table with dispatch.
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

`rustfmt` on the touched file; extended
`palette_suggested_matches_v1_order_and_actions`
(rebound `new-chat` paints `Alt Shift N`, unbound
`snooze-thread` paints no caps, Settings caps
unmoved, reset restores). Targeted test result in
the lane return; full gates left to CI per lane
rules (1.5 shared CPUs, 12 lanes).
