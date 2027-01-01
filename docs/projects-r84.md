# Round84 projects: Activity second line wears its project mark

Lane `feat/r84-projects` off `03dc0db`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/rows.tsx` (`ThreadRow`
Activity second line) and `sidebar/marks.tsx`
(`ProjectMark`, `markSlot`), read as text via
gh api, plus `docs/projects-r83.md` remaining
items. No parity % claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

The r83 remaining list's named items are shared
surfaces or missing local signals, so this lane
closes the next real gap in its own file: the
Activity row's second line. v1 opens that line
with `ProjectMark` (`open={false}`) in a 16px
slot at opacity 0.55 while dimmed — layers for
a group project, the closed folder otherwise —
then the subtitle at the 4px icon gap, so the
project name sits one mark right of the title.
Rune painted no mark, the name under the title.
The name's ink also split wrong: v1 paints it
secondary (settled ink while dimmed) at rest,
and ink 0.88 only in the hover swap that
replaces a cue line with the project line;
Rune painted 0.88 always.

- `activity_project_mark` / `activity_project_ink`
  (`src/projects.rs` only): group -> layers,
  else closed folder (free chat included);
  cue present -> revealed 0.88, else secondary.
- `activity_row`: second line opens with the
  16px mark slot (opacity 0.55 dimmed, ink 0.95
  like the project header) before cue/project
  subtitle alike, as v1; project name ink per
  the split above.
- `activity_list`: rows carry the named
  project's group flag (a merged row's own
  project when listed, else the listed one).

Known approximation, unchanged: v1's
`ProjectMark` swaps in a fetched project
favicon plate when the daemon serves one; no
local icon read exists yet, so the folder/layers
mark stands in, as on the project header.

## Remaining

- Context-menu Settle row (`src/rest.rs`
  `sidebar_menu_rows`, shared surface) still offers Settle
  where the stamp is absent; Projects/Recents root-row
  mark dim 0.6 (`src/main.rs` thread rows, shared).
- Live run anchor for recent-activity ordering, child
  hold/Leave + visibility window, local children list,
  omitted counts, monitoring signal, manual-settled
  distinction, hover prefetch, Reveal fade,
  `threads.unread.set`, card-press split, child
  machine badge + stopped glyph, project favicon
  plate on `ProjectMark`.
- Settings>Projects remaining fields as recorded in
  `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `activity_project_line_mark_and_ink_match_v1`
(group/plain mark, resting/revealed ink). fmt,
clippy, and targeted test results are recorded
in the lane return; no parity % claimed here
beyond that evidence.
