# Find/palette r42 (F2 rename, field focus, spoken count)

Lane `feat/find-r42` off origin/main `4f67de0`
(r41 merged report). v1 judge / ref pin `6b5042c`
(`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`, v0.5.0),
read from source: `find/{keys,store,FindBar}.ts(x)`,
`nav/{keys,Palette,paletteSpoken}.ts(x)`,
`sidebar/renameThread.ts`, `platform/inlineRename.ts`.

## Audit first

Visual parity is already at the AA floor for these
surfaces (r41 merged, Δ8 vs `reference-6b5042c`):
find 95.65/95.35 light/dark (mean 95.50), palette
96.28/96.18 (96.23). r39/r40 proved the panel
geometry lands on the refs; r41 sweep found no
further structural gap and dropped the palette 1px
row shift as an AA-phase loss. So this lane takes
owed behaviour from the r36/r38 list that Rune's
current primitives can actually carry:

- F2 rename entry was palette-command only; v1
  `renameShortcut` (nav/keys.ts) renames the open
  thread from the window, yielding to a focused
  terminal, the find bar, settings, palette,
  sessions, and dialogs.
- ⌘F opened the bar without focusing its field or
  selecting the held query (v1 `focusGeneration`:
  focus + select whole, typing replaces); ⌘K
  likewise left typing in the composer behind the
  palette (v1 search field `autoFocus`).
- The palette had no screen-reader announcer (v1
  `palette-announcer` role=status aria-live=polite
  + `paletteSpoken.ts`): result counts and the
  empty line never reached a reader.
- Inline rename had no Enter commit or Escape
  cancel, and re-beginning reset the draft (v1
  `InlineRename` keeps in-progress text).

Still not carried, named: find placement third-down
(Rune centre-unless-visible; `scroll_key_to` needs a
viewport height the handler does not have),
reading-row first jump and closing-find position
restore (no scroll-offset/anchor readback wired to
the transcript), older-history paging (daemon path),
local dates (no tz database). Those stay owed.

## Change

- `key()`: F2 (no modifiers) runs the palette
  Rename action under v1's guards (Home page, no
  settings/palette/dialog/find/terminal/sessions,
  a selected thread exists); Escape cancels an open
  rename. ⌘K focuses `palette-input`; ⌘F focuses
  `thread-find-field` (re-press re-focuses).
- `open_find` / `jump_to_search_hit` select the
  query whole in the model (anchor 0, focus at end),
  so every entry — ⌘F, palette Find, archived jump,
  Pal menu — lands typing replacing the query.
  Palette Find / archived jump / Rename focus their
  field through `run_palette_tx`.
- Rename action: fresh rename seeds the title
  selected whole; re-beginning on the same row
  keeps the draft. Rename field Enter commits
  (`commit_rename`, same as the check button).
- Palette: `palette_spoken` ported case-for-case
  from v1 `paletteSpoken.test.ts`; the empty line
  is named once and spoken word for word; a
  zero-size `palette-announcer` (role status,
  live polite) carries it, panel geometry
  unchanged. Machine-scope empty variants are not
  ported (no palette machine scope here yet).

## Measured (Δ8/255, whole-frame 1280x820)

After: CI 51962698493 linux `snaps` artifact at
`c7b3f44` (105 scenes), eye-checked palette light
+ find dark against the refs (panel/bar geometry
on the refs, no selection wash in the seeded find
scene — seeding bypasses `open_find`, as the ref
shows). Behaviour slice: no parity gain claimed,
no regression.

| frame | r41 merged | after |
| --- | --- | --- |
| find light | 95.65 | 95.65 |
| find dark | 95.35 | 95.35 |
| find mean | 95.50 | 95.50 |
| palette light | 96.28 | 96.28 |
| palette dark | 96.18 | 96.18 |
| palette mean | 96.23 | 96.23 |

Gate: CI 51962698493 linux fmt + clippy
`-D warnings` + test + snaps green (windows job
still in progress at record time, no windows
claim). ohmyrust audit 0 errors / 94 warnings,
identical to the r41 merged baseline. Local
clippy/test were not run to completion — the
shared target lock was held by parallel r42 lanes;
CI is the gate of record here, named plainly.

## Left (named, not hidden)

- Find: placement third-down, reading-row first
  jump, older-history paging, closing-find position
  restore, local dates (r36 list, unchanged).
- Palette machine scope + its empty-line variants;
  sidebar search button opens the palette without
  the ⌘K focus (pointer entry, field click is one
  tap; v1 autoFocus covers it there too — owed).
- Not release-ready: unsigned, no device test.
