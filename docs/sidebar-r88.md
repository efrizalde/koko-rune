# Round88 sidebar: Project card-press split

Lane `feat/r88-sidebar` off origin/main `11caac8`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/rows.tsx` `ProjectHeader`/
`ProjectActions`, `sidebar/model.ts` row build).
No parity number vs `4dcaca7` claimed; seeded
scenes select a thread with no draft project, so
seeded header paint is unchanged.

## Gap

- The r60-r87 remainder "card-press active/inactive
  split": every project header press folded the
  card. v1 folds only the active header — active
  meaning no thread selected and the new-thread
  draft sitting in that project (`model.ts`:
  `active: !selectedId && draft?.projectId ===
  project.id`). Pressing any other header starts a
  new thread in that project (`rows.tsx` onClick:
  `if (active) toggleProject else newThread`), a
  header being renamed takes no press, and the
  trailing chevron (`ProjectActions`) always folds.
  The active header also paints stronger: fill
  0.09 over hover 0.075 over the 0.04 tint.

## Port

- `project_block` (src/main.rs) computes active as
  `new_chat` with `draft_project` naming this
  project (the local spelling of v1's
  selectedId/draft pair), paints the 0.09 fill
  (hover included, as v1's fill precedence), and
  presses split three ways: renaming takes
  nothing, active folds, inactive starts the
  project draft through the existing
  `rest::new_thread_in_project` (the same entry
  the header's new-thread button and context menu
  already use).
- The chevron gains the fold press it only
  pictured before, labelled Collapse/Expand
  project as v1's aria-label; nested action
  buttons keep their own press, so it never
  double-fires with the header.
- Recents already matched v1 (always folds) and
  is untouched.

## Remaining

- Create-coordinator draft-purpose plumbing
  (composer/send surface; the header coordinator
  button still has no press of its own),
  remote-machine paging, and the r67 remainder
  list (hover prefetch, Reveal fade,
  `threads.unread.set`, worktrees re-seed).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `project_header_press_matches_v1_card_split`
(src/main.rs: inactive starts draft, active
folds/unfolds, draft moves without folding,
chevron folds the active card);
`projects_org_create_and_search_interactions`
updated to the split. Verification recorded in
the lane report; full compile/test/clippy on CI.
