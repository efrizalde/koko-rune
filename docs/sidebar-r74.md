# Round74 sidebar: Select the created thread on migrate/hand-off

Lane `feat/r74-sidebar` off origin/main `1f92ca2`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`nav/actions.ts` `handOff`/`migrateThread`).
No parity number vs `4dcaca7` claimed; seeded scenes
carry no migrate/hand-off settle, so seeded paint is
unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- r73 left selection behind: a hand-off/migrate
  created the new thread and refreshed the list, but
  selection stayed on the original row. v1 inserts
  the created thread, goes home, and
  `selectThread(created.id)` in both `handOff` and
  `migrateThread`.
- Now a settled migrate/hand-off carries its created
  `thread_id` (`features.created_thread`, the daemon
  already returned it) and main selects it: at once
  when the row is already listed, otherwise
  `pending_select` waits for the list refresh the
  daemon already queued (`lists_dirty`) and selects
  in `apply_lists` as soon as a refresh names it —
  full `select_thread`, so page home, draft stash,
  unread clear and transcript open follow the row.
- A complete list without the created id ends the
  wait (it is gone; no later yank), an incomplete
  list keeps waiting (absence proves nothing), an
  explicit pick while waiting supersedes, and a
  refused migrate/hand-off selects nothing.

## Remaining

- Remote-machine hand-off/migrate routing (rows
  still hidden), Create-coordinator draft-purpose
  plumbing (composer/send surface), omitted/older
  daemon paging behind Show more (`omitted`
  counts), Activity children nesting and the r67
  remainder list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `migrate_and_handoff_select_the_created_thread`
in `src/main.rs` — hand-off settle before its row
lists holds selection then selects/opens on refresh,
migrate to a listed row selects at settle, refusal
moves nothing, explicit pick supersedes the wait.
Verification recorded in the lane report; full
compile/test/clippy on CI.
