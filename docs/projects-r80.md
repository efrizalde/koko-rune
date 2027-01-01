# Round80 projects: a waiting child names its wait, not done

Lane `feat/r80-projects` off `16f9f75`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/rows.tsx` (`ChildRow`,
`rowPhase`), `packages/koko-client/src/
threadAttention.ts` (`pendingBadge`), read as text
via gh api, plus `docs/projects-r79.md` remaining
items. No parity % claimed vs 4dcaca7; no reference
frames were present in this checkout to eye-diff.

## Gap fixed (v1 evidence at 4dcaca7)

r79 left the pending/activity signals owed; the
awaiting-approval leg of one is already local as
`Status::Pending`, and the nested child row
mishandled it. v1 `rowPhase` reads a waiting child
as working, so `ChildRow` paints no result glyph
("No glyph while it works") and instead names the
wait beside the title: `pendingBadge` gives
"Pending" for an awaiting-approval thread with no
own request recorded, a 10px 500 amber label the
title truncates before. Rune's `child_row` gated
the result glyph on `status != Running` alone, so
a waiting child painted the done check and no
badge — in Activity, Projects, and Recents alike,
since all three share `child_row`.

- `child_pending_badge` (`src/projects.rs` only):
  `Some("Pending")` exactly for `Status::Pending`.
  `child_row` paints it after the title (amber via
  the extracted `amber_text`, shared with the
  status glyph so both Pending words agree), rides
  it in the row label, and gates the result glyph
  on `!child_working(th)` — the same
  Running-or-Pending predicate `can_dismiss_child`
  already used, so a waiting child neither leaves
  nor reads done.

Known approximation, unchanged: v1's badge also
reads "Needs input"/"Pending approval" off the
own-request kind, and fires for a pending child
request on a non-awaiting thread; neither signal
is recorded locally yet (same leg the root cue
approximates).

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
  split, worktrees re-seed (main.rs).
- Settings>Projects remaining fields as recorded
  in `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `dismissed_child_leaves_until_viewed_or_
working` extended (badge only for Pending; idle,
running, failed carry none). fmt run on the
touched file. Targeted test result is recorded in
the lane return; full compile/test/clippy is on
CI for this branch, no CI-green claim.
