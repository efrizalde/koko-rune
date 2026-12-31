# r69 delegation child toasts (judge koko 4dcaca7 v0.5.8)

Base `17815aa`. v1 read at `4dcaca7` via `gh api`:
desktop `shell/agentToasts.ts` (`rootOf`, `knownThread`,
the blocked-only delegated exception) and
`shell/waitingLine.ts` (`waitingLine`/`questionLine`).
Closes the r68 owed item: delegated-child
approval/question toasts announced on the root thread
under the child's name.

## Fixed

- **Children map** (`src/main.rs` `apply_lists`): child
  rows from `threads.list` (parent named) are kept by id
  — title, parent, `delegation` present — before the
  sidebar lists hide them, mirroring v1 nav `children`.
  An incomplete list proves no absence, so unnamed
  children survive it; a complete list replaces the map.
- **Root walk** (`src/agent_toasts.rs` `root_of`): v1
  `rootOf` verbatim — only a `delegation` child counts
  (a native subagent never announces), parents walk
  through the children map depth-capped at 8 until a
  known top-level thread is named, parentless/unknown
  chains return nothing, and an untitled child speaks
  as "An agent". Unit test covers grandchild, subagent,
  orphan, lost-root and untitled cases.
- **Announcement** (`src/main.rs` agent-event fold +
  `deliver_agent`): only `approval_requested` /
  `user_input_requested` from an unknown child take the
  delegated path — a child's done/failed/resumed stays
  silent, as in v1. The toast/OS title is the root
  thread's, the waiting line speaks under the child's
  own name ("Parser audit is waiting for your answer:
  …"; a plain approval still reads "Needs approval: …",
  v1 `waitingLine`), and viewing either the child or
  its root suppresses it. The child's own id still keys
  the toast, OS group, `approval_resolved` dismissal
  and the open action, exactly as v1 keys them on
  `event.thread_id`.
- **Toast open** (`open_thread_by_id`): a delegated
  child is in no sidebar list, so it opens by id as an
  ordinary conversation (v1 `openThread` on the child),
  clearing its waiting toasts. A list refresh no longer
  yanks an open child away (`request_open` guard, desk
  pattern), selecting a sidebar row leaves it (the
  selected-row early return no longer fires while a
  child is open), and its composer draft keys on itself
  in the stored-draft sync / leave paths instead of
  being written onto the selected row.
- Test: `agent_toasts_deliver_live_and_suppress_viewed`
  extended — delegated approval toasts under the root
  title, a question names the child, delegated failure
  and subagent approval stay silent, toast open lands
  on the child and clears its toasts, selecting the
  root row leaves it.

## Owed

- Warning-notice paint for the waiting-to-start line
  (r68; transcript lane).
- Problem-row fix buttons (r67).
- Summoned-card waiting lines still fall back to the
  approval summary (pre-existing named gap in
  `src/agent_toasts.rs`), so a delegated child's
  summoned card names neither child nor card yet.
- No parity number claimed; no seeded scene covers
  these states. Not release-ready: unsigned, no device
  test.
