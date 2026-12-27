# Sidebar/projects reorder + spaces menu r51 (vs v1 7d6028d)

Lane `feat/proj-r51` off origin/main `82dbaa8`.
Audit: r50 landed thread/project context menus,
pin and scoped new chat. Still owed from that
list and behaviors-left §9/§10: project Move
up/down + reorder, spaces reorder, filter
depth. v1 judge read as text at the pin:
`shared/state/sidebarOrganize.ts` (+ its test),
`sidebar/model.ts` `visibleProjects`/`canMove*`,
`sidebar/rows.tsx` project `move`,
`sidebar/activity.ts` section precedence,
`spaces/store.ts` `moveSpace`/
`moveProjectToSpace`, `spaces/RailSpaces.tsx`
menu, `packages/koko-client/src/spaces.ts`
`SPACE_COPY`. No project order existed here at
all: cards painted daemon order, the rail tile
right-click jumped straight to the editor, and
the Working filter missed awaiting-approval.

## Landed

- Reader's project order (v1 nav `projectOrder`):
  `sort_projects` ports `orderProjects`
  (mentioned ids in saved order, unmentioned
  follow alphabetically) and `move_project_order`
  ports `moveProject` with v1's own test cases.
  Live lists fold into that order; selection
  follows its thread id across the shuffle.
  Optimistic creates paint in order at once, not
  at the vec's end until refresh.
- Project menu Move up/down (v1 rows): separator,
  disabled at the visible ends, painted only
  when a move is possible. The pick recomputes
  over every in-space project (saved order +
  unmentioned alphabetical, v1 `move`), swaps,
  and that becomes the saved order; seeded/
  optimistic cards swap locally only.
- Order + filter persist live-only in own
  `sidebar-prefs.json` beside `space-prefs.json`
  (v1 shell persist `projectOrder`/`filter`;
  key spellings ours): filter reads back only
  when every field is valid (v1
  `readSidebarFilter`, missing tag = no tag),
  hide-empty rides too, poll writes on change
  and names a failed write. Seeded scenes never
  read or write it.
- Move to space appends to the end of the order
  (v1 `moveToEndOfOrder`), so the project lands
  after the target space's ordered projects.
- Spaces rail context menu (v1 `RailSpaces`):
  Edit space…, Move up, Move down, Delete
  space…; the default space's delete is
  disabled with v1's note row. Move is an
  optimistic swap + live `spaces.reorder
  {space_ids}` (coalesced), the answered list
  is adopted, a refusal rolls the rail back
  and names itself. Delete opens the existing
  confirm dialog; Edit opens the editor.
- Filter depth: Working keeps awaiting-approval
  rows too (v1 `threadMatchesFilter`).
  Activity sections take v1 precedence —
  Snoozed (unless blocked on approval) >
  Pinned > blocked-Active > Working > Settled —
  with the Snoozed section painted between
  Working and Settled; a pinned running thread
  no longer leaves Pinned, a settled pinned
  thread stays Pinned.
- Sidebar search scopes like the sidebar: the
  active space and machine filter bound project
  and thread hits (a pick never lands on a
  hidden row), an empty project's pick starts
  its scoped new chat, thread picks go through
  `select_thread` (draft swap, unread clear,
  page/home settle) instead of raw selection.
- Seeded scenes unchanged in paint (menus
  closed, seed order alphabetical, no snoozed
  seed rows) — no Δ8 movement claimed.

## Owed

- Drag reorder (v1 `sidebar/reorder.tsx` spring
  drag, drop on a space tile moves the project),
  hover pin/archive row buttons, sticky header,
  blur-commit rename/tags, pin/archive Undo
  toasts, snooze submenu and the rest of v1's
  long thread/project menus (Resume session,
  Repositories, Add projects or folders…,
  Provision), activity working/monitoring
  signal, snoozed wake ordering
  (`compareSnoozed` needs the wake instant,
  only the bool rides rows today).
- Not release-ready: unsigned, no device test.
