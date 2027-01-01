# Round84 sidebar: Show current thread reveal

Lane `feat/r84-sidebar` off origin/main `03dc0db`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/reveal.ts` `revealPlan`/`planOpens`,
`sidebar/reveal.test.ts`, `Sidebar.tsx`
`currentPlan`/`revealCurrent`/pending-reveal effect,
`nav/glyphs.ts` `revealCurrent: glyph('crosshair')`,
`sidebar/rows.tsx` revealed focus ring). No parity
number vs `4dcaca7` claimed.

## Gap

- The r83 remainder "show-current-thread reveal
  (`sidebar/reveal.ts` + header button) absent
  locally; the crosshair glyph sits inert in the
  machine row": the glyph painted inside the machine
  filter row and did nothing, so a selected thread
  folded under a collapsed project/Recents, a closed
  Settled/Snoozed group, the 8-row cap, a closed
  Activity section, or a folded ancestor could not
  be brought back into view from the header, and
  the control never hid when the thread sat outside
  the sidebar's current scope.

## Port

- `reveal_plan` in `src/main.rs` is v1's plan over
  the local row model: only the disclosures on the
  selected row's own path that are closed
  (collapsed project, collapsed Recents, closed
  Settled/Snoozed group, Show-more past
  `MAX_PROJECT_THREADS`, closed Activity section
  with Settled closed-by-default, explicitly folded
  ancestors within 16 hops). The bell/filter force
  projects open, so a collapsed flag under them
  names nothing, as v1.
- No plan (control hidden, scope unchanged) when:
  new-chat surface, palette open, off the home
  page, archived, filtered/bell/agent/tag out,
  another machine or space, project not visible,
  or a free chat past the Recents bound.
- The crosshair leaves the machine row and becomes
  the header button between machine filter and
  search (`sidebar-reveal-current`, "Show current
  thread" label/tooltip, glyph 15, same ink), shown
  only with a plan, as v1.
- Press (`reveal_current`) opens only the plan's
  disclosures (group opens also record the
  persisted older/snoozed sets), then poll scrolls
  the painting list (`row-list`/`activity-list`) to
  `thread-{selected}` and the row wears the accent
  ring for 1600ms (v1 outline timer; a 1px border
  here, thread/child/activity rows). Selection,
  focus and the transcript never move.
- Named deviations: v1 scrolls to two rows above
  the row (`index - 2`) and only when the row is
  not already visible; Rune reports no row
  visibility at this pin, so the press always asks
  `scroll_into_view_in` for the row itself (the
  below-fold pill's anchor deviation, same cause).
  The Settled group already auto-paints open around
  a settled selection locally; the plan still names
  it so the press records it open like v1, instead
  of it refolding on the next selection.

## Remaining

- Create-coordinator draft-purpose plumbing
  (composer/send surface), remote-machine paging,
  nav-children removal on archive (UI-side children
  map), runtime-task agent child loads
  (`loadChildren` on `runtime_task_started`
  kind=agent), and the r67 remainder list (hover
  prefetch, Reveal fade, card-press split,
  worktrees re-seed).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `reveal_plan_matches_v1` (`src/main.rs`,
v1 `reveal.test.ts` cases mapped onto the seeded
cards, plus press opens/scrolls/outlines).
Verification recorded in the lane report; full
compile/test/clippy on CI.
