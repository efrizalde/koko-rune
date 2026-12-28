# fed2 r59 — delegated remote children nest under parent

Base main 2d39651 (pin/judge koko 74e7be7; parity
96.4961/96.2044 vs a29d4c6-recorded refs, identical app
code). Judge v1 74e7be7 read as text via `gh api`:
`apps/gpuix/src/nav/remoteChildren.ts` (`underParents`,
`withRemoteChildren`), `apps/gpuix/src/machines/merged.ts`
(`MergedLists.children`), `apps/gpuix/src/sidebar/model.ts`
(child rows), `packages/koko-client/src/subagents.ts`
(`visibleSubagentThreads`).

## Audit (owed from fedpaint-r58 / federation-r56)

- MachinesFooter (r56), glyph badge + persistence
  (r57/r58), merged threads/projects/tasks: landed, not
  redone.
- Delegated remote children: `merged.children` computed
  since r51 but dropped in `apply_lists` — a delegated
  task running on another machine was invisible in the
  sidebar. **This lane.**
- Merged notes, remote thread open/routing (named
  refusal stands), ts_name tooltip, SSH bootstrap,
  borrow offers, saved-only rows, second-machine
  verification: still owed, larger than one slice.

## Slice

- v1 rule: a child another machine runs for a thread
  nests under the delegating thread in that thread's
  listed project row (`ownProjectId` keeps its own),
  keeps its own machine, and lists only while working
  or being viewed (`visibleSubagentThreads`); a local
  copy with the same id wins (`withRemoteChildren`).
- `merged::nest_children(threads, children,
  selected_id)` ports that fold purely: working or
  selected children land directly after their listed
  parent with the parent's `project_id`; idle,
  parentless, and already-listed children stay out.
- `apply_lists` feeds `merged.children` through it
  (was dropped); the visibility fold admits the nested
  row (machine-tagged + parent named) while every other
  child stays hidden. Paint: one depth deeper than the
  parent in Projects (depth 2), Recents (depth 1), and
  the Settled group; worktree clusters now receive real
  depths so a child rides its parent's cluster instead
  of opening its own. Selecting the row still refuses
  named (remote open owed, unchanged).
- Deviations, named: working reads the thread's running
  status (the delegation clock — status/started/
  completed — is not parsed into `ThreadRow`), so v1's
  settled-a-moment-ago hold (1.5s check row), hand
  dismissal, and started-at sibling order (merge order,
  newest first, kept) are owed with that parse. Local
  children still never nest (no local nav-children set);
  only the delegated-remote kind lands. Child-row
  chrome (tree rails, child count/disclosure on the
  parent, dismissal) is not ported; the row is the
  ordinary remote thread row (glyph badge included),
  indented.

Seeded scenes carry no remote lists, so seeded paint is
unchanged by construction; no v1 ref frame for nested
remote children, no Δ8 claimed, indent unmeasured
against v1. Not release-ready: unsigned, no device
test, no second machine.

Tests: `nest_children_under_parent_project_row`
(merged.rs: working child nests after parent in
parent's project, own project + machine kept; idle,
orphan, already-listed stay out; viewed idle child
stays) and `delegated_remote_child_nests_under_parent`
(main.rs: apply_lists end to end — parent then working
child, idle child absent, machine/parent tags set).
Local cargo build/test not run (memory-bound box, 12
lanes); rustfmt applied to the two changed files, CI
is the gate.
