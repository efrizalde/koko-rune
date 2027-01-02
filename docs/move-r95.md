# r95 move sheet machine-only + cancel copy

Slice: delta P1.5 (`docs/v1-11d3987-delta.md`), v1
`3f970aa` + `7862701` (machine-only move) paired with
daemon `fcbf048` (new message cancels a waiting move),
read at `2f5f43a` (`ForkSheet.tsx`, `continueOn.ts`,
`forkMachine.ts`, `fork/targets.ts`, sidebar rows).

Audit: rune had no fork/move sheet at all — only
`threads.move.abandon` shapes in `protocol.rs`. The
merged lists also dropped each machine's own project
id (`checkout_machines` names machines only), so a
move target could not be named correctly.

Landed:

- `merged::MergedLists::instances`: per listed project,
  every machine's copy `(machine_id, project_id)`
  (v1 `LogicalProject.instances`); carried into the
  sidebar `Project.instances` on list apply.
- Thread row menu gains "Continue on another machine…"
  after Migrate, only while another machine has the
  thread's project (v1 `forkTargetsOf` gate; subagent
  rows offer none, single-machine apps never paint it).
- Move sheet (560, v1 title/description): machine list
  only — radio rows, offline row notes the outbox wait,
  no agent/model/hand-off-note field and no generated
  note to wait on. First target preselected, Cancel /
  "Move to <machine>" footer ("Move there" with no
  target), busy refuses close/Escape, refusal stays
  inline in the sheet.
- `Call::MoveThread` sends `threads.move_to_machine`
  with exactly `{thread_id, machine, project}` (v1
  `moveParams`), routed to the thread's own machine.
- Copy: sheet hint and queued announcement both name
  the cancel rule — "Sending a new message while the
  move is waiting cancels it and keeps the thread
  here." / queued text is v1 `moveQueuedText` verbatim
  plus v1's read-only/outbox line with "Sending a new
  message before it moves cancels the move." appended,
  so nothing promises the move survives sending. The
  daemon's "Kept here. The move to … was cancelled
  because a new message was sent." notice arrives free
  via bundled kokod.

Owed / gaps: fork sheet whole (agent/model/note,
push-origin), provision targets for machines without
the project (folder plan/change), move banner /
read-only composer lock / waiting-move row / abandon
("Keep here") surface, `thread.moved` menu gate,
header-menu entry, machine-choice agent detail lines,
spoken status line. Seeded scenes unchanged (no
targets without a network), no parity claimed. Not
release-ready: unsigned, no device test.
