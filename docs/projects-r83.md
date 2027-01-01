# Round83 projects: Activity coordinator row paints as Coordinator

Lane `feat/r83-projects` off `e45db3e`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/rows.tsx` (`ThreadRow`,
shared by both views) and `sidebar/marks.tsx`
(`CoordinatorMark`), read as text via gh api,
plus `docs/projects-r82.md` remaining items.
No parity % claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

The Projects view already paints a coordinator
thread as "Coordinator" with the network mark
(`src/main.rs` thread row), but the Activity row
in this lane's file painted the provider mark in
the mark slot and the thread's own title, so the
same thread read as two different rows across
views. v1 `ThreadRow` is one component: a
coordinator's mark slot holds `CoordinatorMark`
(network glyph, 14px, ink 0.76), its title line
paints the word "Coordinator" (ink 0.8 at rest,
full text selected or hovered, settled ink while
dimmed) with the 12px provider mark after the
word, and only rename/tagging replace that line.
The spoken label keeps the real thread title.

- `activity_row_title` (`src/projects.rs` only):
  "Coordinator" for a coordinator, else the
  title or "Untitled"; the Activity row's spoken
  label, peek, toggle label, and rename field
  still read the real title, as in v1.
- `activity_row`: coordinator mark slot paints
  the network glyph at 14px ink 0.76 (dimmed
  slot opacity 0.6 unchanged, hover toggle swap
  still wins); the title line paints
  "Coordinator" at the v1 inks with the provider
  mark after it and a spacer keeping the
  trailing reserve at the right edge. Rename
  still replaces the line, as in v1.

Known approximation, unchanged: v1 also undims
on keyboard focus; Rune rows expose no focus
signal to this lane yet. Tagging inline in the
Activity row is likewise still absent (menu
entry only), as before this lane.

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
  machine badge + stopped glyph.
- Settings>Projects remaining fields as recorded in
  `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `activity_coordinator_paints_coordinator_not_its_title`
(plain title, empty title, coordinator). fmt,
clippy, and targeted test results are recorded
in the lane return; no parity % claimed here
beyond that evidence.
