# Round76 sidebar: Migrate a remote-machine thread

Lane `feat/r76-sidebar` off origin/main `a44d9e3`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`nav/migrate.ts` `migrationTargets`,
`nav/Migrate.tsx`, `nav/actions.ts` `migrateThread`,
`state.ts` `machineOfProjectId`). No parity number
vs `4dcaca7` claimed; seeded scenes carry no open
thread menu/dialog, so seeded paint is unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- r75 left remote rows without Migrate: the menu
  hid it whenever `machine_id` was set, because the
  dialog's targets were merged project cards with no
  per-machine project id. v1 paints it for every
  non-coordinator, non-child row and bounds targets
  with `migrationTargets`: same machine as the
  thread, not its project, not free chat — where a
  project's machine is local when it has a local
  checkout, else the machine whose row is listed.
- Now the menu paints "Migrate to project…" for
  remote rows too. The dialog resolves the thread's
  machine from its row (project card or Recents)
  and filters cards by `project_owner` (local
  checkout recorded = local-owned, else first
  checkout machine, whose own id/path the merge
  lists), so a remote thread is offered only that
  machine's projects — and a local thread no longer
  sees remote-only cards whose ids the local daemon
  cannot name. An unlisted thread offers nothing,
  as v1.
- `Call::Migrate` carries the row's `machine`; the
  daemon sequences get/create/archive via `call_on`
  (relay when remote, local otherwise), never the
  single-call remote path. On a remote settle it
  syncs that machine's lists before posting, so
  the created row is listed when main selects it
  (r74), as hand-off already did. A refused leg
  settles named in the dialog; an unreachable
  machine settles "could not reach …".

## Remaining

- Create-coordinator draft-purpose plumbing
  (composer/send surface), omitted/older daemon
  paging behind Show more (`omitted` counts),
  Activity children nesting and the r67 remainder
  list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: remote-row migrate present in
`sidebar_thread_menu_acts_on_the_row_not_the_selection`;
`migrate_dialog_offers_only_same_machine_projects`
(remote row offered only its machine's cards, pick
carries machine + that machine's project id; local
row offered no remote-only card); `call.machine()`
assert beside the migrate seed params in
`features.rs`. Verification recorded in the lane
report; full compile/test/clippy on CI.
