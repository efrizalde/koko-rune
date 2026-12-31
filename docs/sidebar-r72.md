# Round72 sidebar: Migrate to project… from the thread menu

Lane `feat/r72-sidebar` off origin/main `ea26ffd`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/rows.tsx` `ThreadRowContextMenu`,
`nav/Migrate.tsx`, `nav/actions.ts` `migrateThread`,
`nav/migrate.ts`, `nav/glyphs.ts` migrate). No parity
number vs `4dcaca7` claimed; seeded scenes carry no
open thread menu, so seeded paint is unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- The thread menu had no Migrate to project… row, and
  the existing dialog always targeted the selected
  thread: it seeded from the open transcript and the
  composer's provider/model/effort/permission, so a
  row pick would have migrated the wrong conversation
  on the wrong settings. v1 keys the dialog by
  `migrate: {threadId}` and `migrateThread` reads the
  thread itself.
- Now the menu paints "Migrate to project…" after
  Export thread… (v1 order; Hand off between them
  stays owed) for a daemon row that is neither the
  coordinator nor a child thread (v1
  `!coordinator_project_id && !parent_thread_id`),
  with the `arrow-data-transfer-diagonal` glyph. A
  remote-machine row does not paint it yet: migrate
  does not route to the row's machine (v1
  `rpc({thread})`), and seeding it from the local
  daemon would be wrong.
- Pick opens the dialog on that row
  (`features.migrate_thread`); the palette entry
  still targets the open thread. The dialog resolves
  its source project from the target thread, excludes
  it from the choices, and shows "This thread is no
  longer listed." when the target is gone (v1
  `MigrateBody`). Opening resets query/error and
  re-ticks Archive, as v1 mounts it.
- `Call::Migrate` no longer carries a prebuilt seed or
  composer settings. The daemon sequences
  `threads.get` (the original's provider, permission,
  model, effort, title, cwd and transcript) →
  `threads.create` seeded with `migration_seed`
  (source name unless free chat, target name/path) →
  optional `threads.archive`, as v1 `migrateThread`.
  A refused `threads.get` settles named in the dialog;
  a refused archive still rides back as
  `archive_error`.

## Remaining

- Remote-machine migrate routing (row hidden above),
  Hand off to another agent menu row, Create-
  coordinator draft-purpose plumbing (composer/send
  surface), omitted/older daemon paging behind Show
  more (`omitted` counts), Activity children nesting
  and the r67 remainder list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: migrate row order/pick-target/child and
coordinator exclusions in
`sidebar_thread_menu_acts_on_the_row_not_the_selection`;
fake-daemon migrate in `daemon.rs` now asserts the
`threads.get` → create params carry the original
thread's provider/permission/model/effort/title and a
seed with its cwd, target and transcript.
Verification recorded in the lane report; full
compile/test/clippy on CI.
