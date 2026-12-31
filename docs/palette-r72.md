# Palette r72 (vs koko `4dcaca7` v0.5.8)

Base `origin/main` `ea26ffd`, branch `feat/r72-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`), owed item in `docs/palette-r71.md`
(space switch/rename inside Suggested).

## Landed

- **Space commands inside Suggested.** v1 builds
  `spaceCommands()` in the Suggested list, after
  copy-surface and before the project rows: one
  `Switch to {name}` per other space (keywords
  `switch space {name}`, chord caps for `space-N`),
  then `Rename space…` for the current space
  (keywords `rename edit space name color icon`, no
  meta), then `New space…`. koko-rune painted switch
  and rename as a separate Spaces group below
  Projects, with swapped keywords
  (`space switch {name}` /
  `space rename edit colour color {name}`), the
  active name as rename meta, and no caps. Now the
  rows ride Suggested in v1 order with v1 keywords,
  rename meta dropped, and switch caps naming the
  space's index in the full list — Alt+digit off-mac
  (keybindings `default_off_mac`), digits 1–8 and 9
  for the last space when there are more than eight,
  exactly v1's cap rule. Running them is unchanged
  and real (switch activates the space, rename opens
  the edit dialog). No spaces known = no switch or
  rename rows, so the seeded palette snap is
  unchanged (New space keeps its slot).
  Mapping honesty: v1 gates the whole block on
  `spacesOn` (daemon support) and paints a
  `SpaceLogo` tile plus a custom `renameSpace` glyph;
  this client has no support flag (its New space row
  already paints unconditionally and creates locally),
  so the block stays ungated, switch keeps the plus
  glyph in the space's swatch colour, and rename
  keeps the pencil. Caps spell the off-mac Alt chord;
  the macOS Ctrl chord and user-rebound chords are
  not reflected, same as the other Suggested caps.

## Still owed (honest)

- v1 conditional Suggested rows not yet listed here:
  Switch to recent thread (needs the thread-switcher
  MRU), project folders/repositories (no
  folders/repositories dialog for an existing project
  here yet — rows would be dead, so not listed).
  Go back paints unconditionally here; v1 gates it on
  back history (or Settings open) — needs a seeded
  back entry, a `src/main.rs` seed change outside
  this lane.
- Notes/pulls page gating proper, once those pages
  exist; pending-child arm of `canMarkUnread`.
- Close pane glyph is the plain `X`, not v1's custom
  `closePane` artwork; space rows keep plus/pencil
  glyphs, not v1's `SpaceLogo`/`renameSpace` artwork,
  and their caps ignore macOS/rebound chords.

## Verification

`cargo fmt` on the touched file; extended test
`palette_space_switch_and_rename_rows` (no Spaces
group anywhere, Suggested group and v1 adjacency
copy → switch → rename → new space → rename project,
v1 keywords, Alt+2 caps for the second space, empty
rename meta, >8-space cap rule: Space7 Alt+8,
Space8 no caps, Space9 Alt+9, switch/rename still
run for real). Targeted check/test and clippy
results in the lane return; full gates left to CI
per lane rules (1.5 shared CPUs, 12 lanes).
