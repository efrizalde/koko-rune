# Palette r75 (vs koko `4dcaca7` v0.5.8)

Base `a86dc7e`, branch `feat/r75-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`), `projectItems`; r74 doc named the
remaining Suggested gaps, this closes the Projects
group gap found beside them.

## Landed

- **Project rows match v1 `projectItems`.** v1 lists
  every in-space project except free chat, with the
  project path as the row meta, `name + path` as
  search keywords, and the `folderOpen` glyph;
  running a row is `newThread(p.id)`, a new chat
  scoped to that project. koko-rune listed free chat
  too, painted `N threads` as meta, searched by name
  only, used the closed-folder glyph, and running a
  row jumped to the project's first thread. Rows now
  skip `FREE_CHAT_PROJECT_ID`, carry the path in meta
  and keywords, paint `FOLDER_OPEN`, and run through
  the existing `new_thread_in_project` (the same
  scoped entry the sidebar project menu uses), so
  the draft project rides the send. Seeded palette
  scene is unchanged: seeded projects carry no path
  and the Projects group sits below the fold.

## Still owed (honest)

- v1 conditional Suggested rows not yet listed here:
  Switch to recent thread (needs the thread-switcher
  MRU), project folders/repositories (no
  folders/repositories dialog for an existing project
  here yet — rows would be dead, so not listed).
- Notes/pulls page gating proper, once those pages
  exist; pending-child arm of `canMarkUnread` (needs
  the daemon activity pending-child signal, not
  parsed here yet).
- Close pane glyph is the plain `X`, not v1's custom
  `closePane` artwork; space rows keep plus/pencil
  glyphs, not v1's `SpaceLogo`/`renameSpace` artwork,
  and their caps ignore macOS/rebound chords.
- History validity here is surface-identity only; v1
  `isNavEntryValid` also drops entries whose thread is
  gone — `NavEntry` carries a flat index, not a thread
  id, so that arm needs the history model first.
- Themes group still omits v1's Live background row
  (waits for the live backdrop slice); Settings and
  Capture note caps do not yet spell v1's hardcoded
  `⌘,` / `⌘⇧N`.

## Verification

`cargo fmt` on the touched file; extended
`palette_notes_themes_groups_and_task_order`
(project row found by path query with path meta,
free chat absent from Projects, running the row
enters a project-scoped new chat). Targeted
test/clippy results in the lane return; full gates
left to CI per lane rules (1.5 shared CPUs, 12 lanes).
