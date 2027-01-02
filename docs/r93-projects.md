# Round93 projects: project menu Resume session

Lane `feat/r93-projects` off `7a05503`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/rows.tsx` (`ProjectHeader`
context menu), `apps/gpuix/src/nav/glyphs.ts`
(`N.resume`), and
`packages/koko-client/src/projectName.ts`
(`PROJECT_RENAME_COPY`), read as text via gh api.
No parity % claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

v1's project context menu opens New thread /
Resume session / Rename… — Resume session opens
the session picker scoped to that project
(`openSessionScope(project.id, …)`) wearing the
Line `rewind` glyph. Rune's menu jumped from New
thread straight to "Rename project": no Resume
row at all, and the rename row carried the
palette wording instead of the menu's "Rename…".

- `src/rest.rs`: `REWIND` glyph at the v1 Line
  artwork (stroke 1.75); the project menu paints
  Resume session second and Rename… third; picking
  Resume opens `s.sessions` scoped to the project
  id (unscoped for an id-less seeded card, as the
  palette entry already does).

Named deviations: v1 also scopes the picker to
the active machine filter when the project lives
there; the Rune picker has no machine scope yet
(noted in `src/sessions.rs`). The group
Repositories row, Add projects or folders… row,
and provision row stay owed (no dialog seams).

## Remaining

- Badge hover card, truncated project-name
  tooltip, Create-coordinator header
  press/label/tooltip (needs the draft purpose +
  `coordinator.open` seam), New-thread header
  label/tooltip wording (v1 plain "New thread"),
  project favicon plate on `ProjectMark`.
- Context-menu Settle row, Projects/Recents
  root-row mark dim, live run anchor, omitted
  counts, monitoring signal, manual-settled
  distinction, hover prefetch, Reveal fade,
  `threads.unread.set` (r88/r90 lists).
- Pulls owed list in `docs/pulls-r88.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `sidebar_project_menu_rename_remove_and_scoped_new_thread`
(menu order incl. Resume session + Rename…,
Resume pick opens the picker scoped to the
project, rename/remove unchanged). fmt, ohmyrust,
and targeted test results are recorded in the
lane return; no parity % claimed here beyond
that evidence.
