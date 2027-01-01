# Round75 sidebar: Hand off a remote-machine thread

Lane `feat/r75-sidebar` off `a86dc7e`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`nav/actions.ts` `rpc`/`handOff`,
`nav/Handoff.tsx`, `nav/migrate.ts`
`migrationTargets`). No parity number vs `4dcaca7`
claimed; seeded scenes carry no open thread menu, so
seeded paint is unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- r73/r74 left remote rows without Hand off: the
  menu hid it whenever `machine_id` was set, because
  the sequenced `threads.get` → `threads.create`
  always ran on the local daemon. v1 paints it
  unconditionally and routes both legs through
  `rpc({thread})` — the thread's own machine.
- Now the menu paints "Hand off to another agent"
  for remote rows too (coordinator/child included,
  as before). `Call::HandOff` carries the row's
  `machine`; the dialog resolves kind + machine
  from the row in its project card or Recents
  (free-chat/remote-child rows previously found no
  kind, so the thread's own agent was not excluded
  from the choices). The daemon sequences both legs
  via `call_on` (relay when remote, local otherwise)
  and never takes the single-call remote path; the
  create's `project_id` comes off that machine's
  own `threads.get` row, so the new thread lands in
  the same project there. Provider choices stay the
  local catalog, as v1 `HandoffBody` reads nav
  providers.
- On a remote settle the daemon syncs that
  machine's lists before posting the feature
  settle, so the created row is listed when main
  selects it (r74), instead of waiting on a local
  refresh that cannot name it. A refused leg still
  settles named in the dialog; an unreachable
  machine settles "could not reach …".

## Remaining

- Remote-machine Migrate routing: the dialog's
  target choices are merged project cards with no
  per-machine project id (v1 `migrationTargets`
  filters to the thread's machine), so the row
  stays hidden until the merge carries that
  mapping. Create-coordinator draft-purpose
  plumbing (composer/send surface), omitted/older
  daemon paging behind Show more (`omitted`
  counts), Activity children nesting and the r67
  remainder list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: remote-row hand-off present / migrate absent
in `sidebar_thread_menu_acts_on_the_row_not_the_selection`;
`call.machine()` assert beside the hand-off seed
params in `features.rs`. Verification recorded in
the lane report; full compile/test/clippy on CI.
