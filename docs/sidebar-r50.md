# Sidebar/projects basics r50 (vs v1 7d6028d)

Lane `feat/sidebar-r50` off origin/main `3e9c4c7`.
Sidebar 97.7300, projects 95.6700 at the r49 merged
measure vs `reference-7d6028d`; seeded paint is at
the text-AA floor, so this lane takes the owed
behavior: no thread context menu existed (rename/
tags/archive were palette-only, acting on the
selection), project headers right-clicked straight
to Move-to-space, the header new-thread button was
inert, and new chats were always free chats
(draft-project missing). v1 judge read as text at
the pin: `sidebar/rows.tsx` `ThreadRowContextMenu`
+ project `ContextMenu`, `nav/actions.ts`
(`togglePin`, `setThreadSettled`, `archiveThread`,
`renameProject`, `removeProject`). v1 has no thread
delete; Archive is the destructive row.

## Landed

- Thread context menu (secondary press on Projects/
  Recents/Activity rows, acts on the row under the
  pointer, selection untouched; 224 wide at the
  pointer, clamped, scrim/Escape closes, arrows +
  Enter/Space pick): Rename thread, Tags… (T),
  Settle/Reopen thread (running/waiting rows carry
  no settle row, v1), Pin/Unpin, Mark unread
  (disabled while unread), Export thread… (daemon
  rows only), separator, Archive (direct, v1; the
  palette entry keeps its confirm).
- Pin is real now: `Thread.pinned` from the wire
  (was folded into `Status::Pinned`, losing a
  running pinned thread's pin); glyph, Pinned
  filter and Activity Pinned section read it.
  Toggle is optimistic with live
  `threads.update {pinned}` queued/coalesced,
  refusal rolls back and names itself; settling
  unpins (v1 settle patch), reopen rides
  `move_out_of_older`.
- Project context menu (secondary press on the card
  header): New thread, Rename project, Move to
  space… (only with 2+ spaces, existing dialog),
  separator, Remove project (destructive, no
  confirm, v1). Rename is inline in the header
  (seeded selected whole, Enter/check commits,
  Escape/X cancels), optimistic with live
  `projects.update {name}` queued/coalesced and
  rollback. Remove queues `projects.remove`, the
  card drops on its settle (refusal keeps it,
  named); seeded cards rename/drop locally;
  selection clamps.
- Project-scoped new chat (v1 `newThread(project)`):
  menu row and the header + button (now pressable)
  enter new chat with `draft_project` set; the
  scope headline names the project and the send
  rides `threads.create {project_id}` (create only,
  never a follow-up). A plain new-chat entry clears
  the scope back to Free chat. Prompt links naming
  an added project scope the draft to it too.
- Seeded scenes unchanged (menus closed, no draft
  project) — no Δ8 movement claimed; sidebar/
  projects numbers stand.

## Owed

- Rest of v1's thread menu: snooze submenu, Never
  auto-settle, Copy reference, Hand off, Migrate,
  fork/continue on another machine, Open to the
  right/below, worktree cleanup/branch; project
  menu Resume session, Repositories, Add projects
  or folders…, Move up/down, Provision.
- Hover pin/archive row buttons, mark-all-read
  depth, reorder drag, sticky header, blur-commit
  rename/tags, `T` row-focus shortcut (no row-focus
  system yet), pin/archive Undo toasts.
- Not release-ready: unsigned, no device test.
