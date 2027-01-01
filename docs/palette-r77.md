# Palette r77 (vs koko `4dcaca7` v0.5.8)

Base `21914ef`, branch `feat/r77-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx`,
`motion/actionGlyphs.ts`, `spaces/SpaceLogo.tsx` at
`4dcaca7` (via `gh api`); r76 doc named this gap.

## Landed

- **Close pane / space-row artwork is v1's.** v1
  `closePane` is identity `cancel-01`
  (actionGlyphs.ts), the artwork already here as
  `FIND_X`; the row painted the plain `X`. Switch-to
  space rows paint `<SpaceLogo size={16} />`, not a
  plus: a 16px tile, radius 5, initials at 9/600
  (`initialsSize` floors at 9 at this size) on the
  swatch fill in its ink, via the existing
  `space_swatch`/`space_initials` helpers the rail
  uses. Rename space paints `renameSpace`
  (`edit-03`), not the generic pencil. Seeded palette
  scene unchanged: no spaces known there, Close pane
  needs a split.

## Still owed (honest)

- Space tile is the initials arm only: the space
  model here carries no `logo`, so v1's icon/image
  logo arms (and its star for empty initials; `?`
  here, as on the rail) wait for the logo model.
  Space caps still ignore macOS/rebound chords.
- v1 conditional Suggested rows not yet listed here:
  Switch to recent thread (needs the thread-switcher
  MRU), project folders/repositories (no
  folders/repositories dialog for an existing project
  here yet — rows would be dead, so not listed).
- Notes/pulls page gating proper, once those pages
  exist (incl. v1's hardcoded `⌘N` on New note while
  on the notes page); pending-child arm of
  `canMarkUnread` (needs the daemon activity
  pending-child signal, not parsed here yet).
- History validity here is surface-identity only; v1
  `isNavEntryValid` also drops entries whose thread is
  gone — `NavEntry` carries a flat index, not a thread
  id, so that arm needs the history model first.
- Themes group still omits v1's Live background row
  (waits for the live backdrop slice).

## Verification

`rustfmt` on the touched file; extended
`palette_space_switch_and_rename_rows` (switch tile
initials/fill/ink, rename glyph) and the Close pane
row assert (`cancel-01` glyph). Targeted test result
in the lane return; full gates left to CI per lane
rules (1.5 shared CPUs, 12 lanes).
