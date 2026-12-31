# Round73 sidebar: Hand off to another agent from the thread menu

Lane `feat/r73-sidebar` off origin/main `8e90eed`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/rows.tsx` `ThreadRowContextMenu`,
`nav/Handoff.tsx`, `nav/actions.ts` `handOff`,
`nav/glyphs.ts` handoff, `unifiedProviders.ts`
`selectableProviders`). No parity number vs `4dcaca7`
claimed; seeded scenes carry no open thread menu, so
seeded paint is unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- The thread menu had no Hand off row at all (r72
  left it owed between Export and Migrate), so a
  conversation could not move to another agent.
- Now the menu paints "Hand off to another agent"
  between Export thread… and Migrate to project…
  (v1 order, `arrow-data-transfer-horizontal` glyph)
  for every daemon row kind — coordinator and child
  threads included, as v1 paints it unconditionally.
  A remote-machine row does not paint it yet: the
  sequenced get/create does not route to the row's
  machine (v1 `rpc({thread})`), same as Migrate.
- Pick opens the dialog on that row
  (`features.handoff_thread`, v1
  `handoff: {threadId}`): installed agents other
  than the thread's own kind, Cursor folded out
  where Grok Build makes it unneeded (v1
  `selectableProviders`), each with its default
  model under the name, "No other agent is installed
  in this environment." when none, busy row named
  while in flight, close refused while busy, error
  line in the dialog (v1 `HandoffBody`).
- `Call::HandOff` carries only the thread and the
  picked kind/model. The daemon sequences
  `threads.get` (the original's project, permission
  and transcript) → `threads.create` in the same
  project on the picked agent's default instance,
  seeded with `handoff_seed` (v1 framing verbatim);
  no title/effort carry over, as v1 `handOff`. A
  refused leg settles named in the dialog.

## Remaining

- Remote-machine hand-off/migrate routing (rows
  hidden above), selecting the created thread on
  hand-off/migrate success (v1 `selectThread`; the
  list refresh shows it, selection stays),
  Create-coordinator draft-purpose plumbing
  (composer/send surface), omitted/older daemon
  paging behind Show more (`omitted` counts),
  Activity children nesting and the r67 remainder
  list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: hand-off row order/pick-target/child and
coordinator inclusion in
`sidebar_thread_menu_acts_on_the_row_not_the_selection`;
seed + create-params asserts beside
`migrate_seed_and_path_label`; fake-daemon hand-off
in `daemon.rs` asserts the `threads.get` → create
params keep the original's project/permission, carry
the picked kind/default instance/model and a seed
with its transcript.
Verification recorded in the lane report; full
compile/test/clippy on CI.
