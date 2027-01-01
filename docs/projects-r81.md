# Round81 projects: settled dim lifts on hover, mark dims too

Lane `feat/r81-projects` off `2b9ea82`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/rows.tsx` (`ThreadRow`,
`ChildRow`, `ActivityHeader` dim), read as text
via gh api, plus `docs/projects-r80.md` remaining
items. No parity % claimed vs 4dcaca7; no
reference frames were present in this checkout
to eye-diff.

## Gap fixed (v1 evidence at 4dcaca7)

r79/r80 left the pending/activity signals owed;
the settled dim those rows already paint was
incomplete in this lane's file. v1 dim is
`settle === 'reopen' && !selected && !hover &&
!focused` for root and child rows alike, and
`section === 'settled' && !hover && !focused`
for the Activity header; the dimmed mark slot
also drops to opacity 0.6. Rune's child title
stayed dim under the pointer, the Settled
header's chevron/label/count stayed dim on
hover (only its fill lifted), and neither the
Activity root mark nor the child mark dimmed.

- `settled_dim` (`src/projects.rs` only):
  settled and not selected and not hovered,
  shared by `child_row`, `activity_row` (rename
  still undims there), and the Activity section
  header. Keyboard focus has no local signal yet.
- `child_row`/`activity_row`: dimmed mark slot
  paints at 0.6 opacity; the child title undims
  on hover like selection.
- Activity header: new session-only
  `Ui::hover_activity_section` (v1 `useHover`),
  so hovering Settled undims its ink; other
  sections were never dim and paint unchanged.

Known approximation, unchanged: v1 also undims
on keyboard focus (`rowFocus.focused`); Rune
rows expose no focus signal to this lane yet.
Projects/Recents root rows paint in `main.rs`
(shared surface, not this lane's file), so their
mark slot still needs the same 0.6 there.

## Remaining

- Context-menu Settle row (`src/rest.rs`
  `sidebar_menu_rows`, shared surface, not this
  lane's file) still offers Settle where the
  stamp is absent (busy root, coordinator in
  Projects, mentioned in Activity); v1's menu
  rides the same settle stamp.
- Live run anchor for recent-activity ordering
  (`LiveProgress` tracker), child hold/Leave +
  visibility window, local children list,
  omitted counts, monitoring signal (also blocks
  Settle and joins Working in v1; no local field),
  manual-settled distinction, hover prefetch,
  Reveal fade, `threads.unread.set`, card-press
  split, worktrees re-seed (main.rs), child
  machine badge + stopped glyph (no local
  signal/helper in this lane's file).
- Settings>Projects remaining fields as recorded
  in `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `settled_dim_undims_on_selection_and_hover`
(all six settled/selected/hovered combinations).
fmt run on the touched file; ohmyrust audit 0
errors (pre-existing warnings only, plus the
same RAW_BOOL_PARAM warning sibling bool helpers
carry). Targeted test result is recorded in the
lane return; full compile/test/clippy is on CI
for this branch, no CI-green claim.
