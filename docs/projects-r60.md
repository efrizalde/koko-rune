# Round60 projects: Activity status glyph + settled dim, search reveal

Lane `feat/r60-projects` off origin/main `b0cec00`
(pin koko `52d4680`, projects 95.7900). v1 judge
read as text at `52d4680`: `sidebar/rows.tsx`
(`StatusGlyph`, `ProjectHeader`, ThreadRow),
`sidebar/model.ts`.

## Parity audit (Δ8/255, seeded CI snaps 52402485736
vs `parity/r5/reference-52d4680/`)

- projects light 95.96, dark 95.62 — mean 95.79,
  as reported. Add menu geometry exact (panel
  x278–561, y264–383 both themes); residual is
  text AA/glyph phase.
- Biggest non-AA diffs are outside this lane's
  files: working glyph (ref blue bars =
  v1 `WorkingGlyph`; ours blue plus-circle in
  main.rs `thread_row`, recorded against older
  refs), title truncation keeping 1–2 more chars
  (shared text metrics), project-header icons.
  Named here, not painted over from projects.

## Landed (src/projects.rs, src/projects/overlay.rs)

- Activity rows paint the resting status glyph
  (r58/r59 owed): pending hourglass amber >
  working > failed octagon (incl. damaged) >
  unread envelope > pinned pin, 15px box, gap 5
  after the relative time, tooltip words, hover
  swaps time+glyph for the reveal cluster.
  Same artwork/ink as Projects rows.
- Settled Activity rows dim at rest: title and
  time to v1 `settledInk` (ink 0.64 light /
  0.57 dark); selection/hover undim.
- Activity project line ink 0.52 → 0.88
  (v1 paints `ink(t, 0.88)` there; secondary
  ink is only time/machine).
- Search thread pick uncollapses its project
  card before selecting, so the picked row is
  not hidden by the fold it was found under
  (v1 palette reveal opens folds). Project pick
  already uncollapsed; free chats unchanged.
- Seeded `projects{,-dark}` frames unchanged by
  construction (Activity/search surfaces only);
  no new Δ8 claimed, 95.79 vs `52d4680` stands.

## Basics verified / broken

- Worktrees view vs v052 ref (CI 52406709283
  light frame): cluster logic matches v1 —
  main-checkout threads first, then labeled
  cluster headers open with their threads,
  count only when folded. But the seeded
  `projects-worktrees` scene (main.rs, outside
  lane) seeds a subset (Alpha main = Investigate
  only; Beta cluster folded with count 2) where
  the ref shows all main threads and both
  clusters open — re-seed before that frame can
  enter the denominator.
- Card press BROKEN vs v1, fix owed in main.rs
  `project_block` (outside lane): v1 header
  click toggles only the active project; an
  inactive project's header starts a new thread
  in it (`newThread(project.id)`). Ours always
  toggles collapse.
- Search: query filters projects+threads
  (space/machine scoped), empty copy, project
  pick uncollapses + first thread / empty
  project scoped new chat. Thread pick reveal
  fixed above. Filter dimensions (r48) intact.
- Scroll persistence: prefs persist order,
  filter, hide-empty, group-by-worktree,
  worktree folds, activity folds (r59). Scroll
  offset itself cannot persist — Rune reports
  no offset (named in projects.rs pill note);
  Activity list key differs from Projects
  (`activity-list` vs `row-list`, main.rs), so
  a view switch remounts the scroller.

## Owed

- WorkingGlyph bars artwork (main.rs, both
  views), card-press active/inactive split
  (main.rs), worktrees re-seed (main.rs),
  hover prefetch, Reveal fade, pinFilled,
  `threads.unread.set` daemon marks (record
  wire shape first), monitoring glyph signal.
  Not release-ready: unsigned, no device test.

## Gate

Unit: `status_glyph_precedence_matches_v1`.
fmt changed files; targeted check/test + CI in
lane report.
