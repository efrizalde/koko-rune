# R4 rest surfaces — record

rust-anything recording from v1 `b482d8f` source (no v1
reference PNG exists for these surfaces yet; the refs
harness for them is owed, so no Δ8 number is claimed —
seeded snaps are judged visually against the transcribed
geometry in `src/rest.rs`'s header).

## Recorded from v1

- `nav/Palette.tsx` + `nav/paletteTabs.ts`: 672 dialog,
  search shell 36 pad 10, 15px field, placeholder "Search
  threads, notes, tasks, projects, and commands"; status
  segmented Active/Archived/All, machine chip, ⌃M/⌃Tab
  caps; list max-height 384 pad 6, group header 12/500
  pad-left 12, rows min-height 28 radius 10 pad 10/6
  (Threads 10/8), 20 icon slot. Groups: Suggested,
  Threads, Tasks, Projects (notes owed — no notes surface
  in Rune yet).
- `find/FindBar.tsx`: 440 card top 8 right 16 in the
  transcript, radius 12 pad 4/6/4/4; search 220, count
  min-width 72 at 12, prev/next/close; From/To 11 labels
  + 104 mono date fields; results pad 5/8 radius 8, role
  11/500 + date, snippet 12 truncate. Hits here fold the
  open transcript; v1 searches whole history via daemon
  (`threads.find`-shaped intent recorded on pick).
- `onboarding/{Welcome,Hero,flow,Grid,Cta}.tsx`: flat
  canvas `#f3f3f4`/`#0b0b0c`, dot grid 24 (painted at 48
  here so the element count stays sane — deviation),
  hero mark 64, headline clamp(40, 6.4vw, 76) "Start
  another task while your agent works.", subline 17/25.5
  width 500, CTA pill 44, ghost "Connect to another
  machine", "Press Enter to start" bottom 28; progress
  "Agents · 1 of 3" + three 28x4 segments; scenes
  hero → agents → projects → prefs. Cal Sans headline
  face is not bundled; Geist 600 stands in.
- `settings/Machines.tsx` + `sidebar/MachineFilter.tsx`:
  "Use all your computers from one window", "Turn on the
  Koko network to find your other computers.", machine
  cards (status dot, Rename/Remove), Add a machine by
  code, "Saved on this device, not in your network."
  Sidebar machine row now opens the filter menu (This
  computer / All machines / Manage / Add / Reconnect)
  instead of reconnecting directly.
- `terminal/Terminal.tsx`: dock pane 538, tab strip
  min-height 36 pad 6/4, new/history/close trailing,
  mono 12/16.2, text 24 from the dock edge. RPC names
  recorded as intents (`terminals.list/create/close/
  input/history.list`); no shell output is faked live —
  seeded lines exist only in the snap scene.
- `tasks/{TasksPage,TasksSidebar,Header,TaskList}.tsx` +
  `shared/state/tasksModel.ts`: sidebar header 48 "Tasks"
  15/600, search pad 10, filter rows 30 radius 7 (All
  tasks/Inbox/Running/Needs review/Recently done/Global,
  Projects heading), content header 13/500 + List/Board
  segmented + Display, group headers 40/50 pad-left 30,
  rows 40 pad 8/20 with key, status glyph, title 13,
  project+time 132 right block, hints bar 36. Board
  columns Inbox/To do/Running/Needs review/Done, cards
  radius 10 pad 12. Detail: key crumb, status/priority
  cycling, acceptance criteria checklist, Send to agent,
  Delete behind a confirm dialog. Statuses/priorities
  and list order per tasksModel.
- `kit/AlertDialog.tsx` + `dialogs/Dialogs.tsx`: 512
  card radius 22, scrim rgba(0,0,0,0.6), header pad
  16/16/8 gap 6, title 18/600, description 14, footer
  right gap 8 pad 12/16. Landed kinds: confirm
  (archive thread / delete task / remove machine),
  add-machine by code, snooze options. Thread rename is
  inline in v1 (`sidebar/renameThread.ts`), so it edits
  the sidebar row in place with commit/cancel, recording
  `threads.rename`.

## Landed (feat/r4-rest)

- `src/rest.rs`: palette, find bar, onboarding (4
  scenes), machines page + filter menu, terminal pane,
  tasks page (list/board/detail/quick-add), dialogs,
  inline rename. Entry points: sidebar search → palette,
  sidebar machine row → filter menu, rail tasks → tasks
  page, palette commands for find/terminal/machines/
  rename/archive/snooze/welcome replay.
- Every daemon-shaped action records its intent in
  `Rest.intents`; no daemon write is claimed. Seeded
  tasks/machines/terminal lines exist only in `--snap`
  scenes; live tasks start at the v1 empty state and
  machines list only this computer.
- Scenes (1280x820, light+dark unless noted): palette,
  find, onboarding, onboarding-agents (light), machines,
  terminal, tasks, tasks-board (light), dialog-confirm,
  dialog-rename (light). CI snaps added; PNGs in
  `parity/`.

Machines network/pairing daemon wiring landed in R5
(feat/r5-machines, docs/machines-rpc.md).

## Owed

- v1 reference captures for these surfaces (tools/refs
  harness like refs-dock: palette/find/onboarding/tasks/
  terminal/dialog testids exist in v1) before any Δ8.
- Daemon wiring: tasks CRUD + run, terminals PTY
  subscribe/input, machines network/pairing
  (feat/r5-machines, docs/machines-rpc.md), onboarding
  gate (empty env + completed marker) and project
  discovery scan, settings Machines pane depth (this
  page is the surface; the settings tab still shows
  generic rows). Palette `threads.search` + find
  `threads.find` landed feat/r5-search
  (docs/search-r5.md).
- Keyboard entry: F2 rename, tasks j/k/c/s/p. ⌘K
  palette, ⌘F/⌘G find, palette ↑↓/Enter/Ctrl+Tab landed
  feat/r5-search.
- Notes group in the palette, drag/selection batch bar
  in tasks, terminal VT emulation + agent-CLI menu,
  remaining dialog kinds (account, export, fork, secret,
  worktree cleanup, report/crash).
