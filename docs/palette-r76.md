# Palette r76 (vs koko `4dcaca7` v0.5.8)

Base `a44d9e3`, branch `feat/r76-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`); r75 doc named this gap last.

## Landed

- **Settings / Capture note caps spell v1's hardcoded
  ⌘.** v1 paints these two rows with literal
  `kbd(['⌘', ','])` and `kbd(['⌘', '⇧', 'N'])`, not
  `chordCaps(commandChord(...))` like the other
  Suggested rows, so they read ⌘ on every platform
  and ignore rebound chords. koko-rune painted no
  caps on Settings and `Ctrl Shift N` on Capture
  note. Both rows now carry the literal caps;
  `palette_kbd` passes them through untouched (it
  only swaps `Ctrl` → ⌘ on macOS). Seeded palette
  scene unchanged: both rows sit below the fold.

## Still owed (honest)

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
- Close pane glyph is the plain `X`, not v1's custom
  `closePane` artwork; space rows keep plus/pencil
  glyphs, not v1's `SpaceLogo`/`renameSpace` artwork,
  and their caps ignore macOS/rebound chords.
- History validity here is surface-identity only; v1
  `isNavEntryValid` also drops entries whose thread is
  gone — `NavEntry` carries a flat index, not a thread
  id, so that arm needs the history model first.
- Themes group still omits v1's Live background row
  (waits for the live backdrop slice).

## Verification

`rustfmt` (1.100.1) on the touched file; extended
`palette_notes_themes_groups_and_task_order` (Settings
keys `⌘ ,`, Capture note keys `⌘ ⇧ N`). Targeted
test/clippy results in the lane return; full gates
left to CI per lane rules (1.5 shared CPUs, 12 lanes).
