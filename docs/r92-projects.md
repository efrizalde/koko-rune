# Round92 projects: per-project new-thread draft

Lane `feat/r92-projects` off `8d5cb0b`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/composer/drafts.ts`
(`sidebarDraftKeys`), `apps/gpuix/src/sidebar/model.ts`
(`hasDraft`), and `apps/gpuix/src/sidebar/rows.tsx`
(`ProjectHeader`, `DraftMarker`), read as text via
gh api. The gap was carried in
`docs/r90-projects.md` remaining ("draft marker on
the header"); verifying it showed the draft itself
was missing too. No parity % claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

v1 keeps an unsent new-thread draft per project:
a project (or Coordinator) draft marks its project
(`project:<id>:main`), the free draft marks New
chat, and the header paints the 12px
"Unsent draft" pencil after the repo badge while
the project holds one, hidden while renaming.
Rune held one free draft for every scope: typing
in Alpha's new thread and opening Beta's (or free
chat) carried the words over, leaving for a thread
parked them as the free draft, and no header
marker painted.

- `src/drafts.rs`: `project_key` (`project:<id>`)
  and `has_key` beside the thread/free keys; the
  stored document already round-trips any key, so
  project drafts persist across restarts.
- `src/main.rs`: `stash_new_chat_draft` /
  `load_new_chat_draft` park and restore the live
  draft (text, chips, refusal) under its own key;
  `enter_project_new_chat` swaps scopes,
  `enter_new_chat` parks a project draft before
  opening free chat, `leave_new_chat` and
  `select_thread` park under the project key, and
  `sync_stored_drafts` syncs the live draft to its
  project's key instead of the free key. The
  header paints `draft_marker` after the badge
  while a parked or live draft sits in the
  project.
- `src/rest.rs`: `new_thread_in_project` and the
  space-view draft entry go through
  `enter_project_new_chat`; the prompt-link entry
  in `src/main.rs` does too.

Named deviations: citation quotes stay thread-only
(they already were; v1 quotes ride the project
draft too); the Coordinator-purpose draft still
has no seam, so its header button remains the
painted glyph from before.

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

Unit: `project_drafts_park_per_project_and_never_leak`
(Alpha/Beta/free swap, sync keys apart, leaving
parks with the project, header pencil paints).
fmt, ohmyrust, and targeted test results are
recorded in the lane return; no parity % claimed
here beyond that evidence.
