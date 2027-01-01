# Palette r84 (vs koko `4dcaca7` v0.5.8)

Base `03dc0db`, branch `feat/r84-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` and
`apps/gpuix/src/nav/keybindings.ts` at `4dcaca7`
(via `gh api`); closes the space-caps item owed in
`docs/palette-r83.md`.

## Landed

- **Space switch caps read the chord in force.** v1
  paints `kbd(chordCaps(commandChord('space-N')))`
  (Palette.tsx:256, `chordCaps` keybindings.ts:328):
  the shipped default for the platform (Ctrl+digit on
  macOS, Alt+digit off mac), a rebound chord as
  rebound, and no caps when the command is unbound
  (`commandChord` null drops the meta). koko-rune
  hardcoded `Alt`+digit on every platform and ignored
  rebinds/unbinds. The row now looks up `space-N` in
  the keybindings table and paints
  `s.settings.keybindings.chord(..)` via the new
  `Chord::cap_parts`, in the palette's word spelling
  (`Ctrl` primary, swapped to ⌘ at paint on macOS as
  before; literal Control ⌃ there, merged into `Ctrl`
  off mac, matching `Chord::label`). `PaletteItem.keys`
  became `Vec<String>` so a rebound chord can paint;
  every other row's caps are unchanged. The v1 digit
  cap rule (1-8, 9 for the last of more than eight,
  none for the rest) is unchanged. Seeded palette
  scene unchanged: no spaces are seeded there.

## Still owed (honest)

- Space tile is the initials arm only (no `logo`
  model). Other Suggested rows' caps are still the
  shipped defaults, not `chordCaps(commandChord(..))`
  as v1 paints them — same treatment owed there.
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

## Verification

`rustfmt` on the touched files; extended the space
rows test (rebound `space-2` paints `Alt Shift 2`,
unbound paints no caps, reset restores). Targeted
test and clippy results in the lane return; full
gates left to CI per lane rules (1.5 shared CPUs,
12 lanes).
