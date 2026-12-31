# Round69 sidebar: fold persistence across relaunch

Lane `feat/r69-sidebar` off origin/main `17815aa`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`nav/store.ts`, `nav/live.ts` Prefs,
`sidebar/model.ts`). No parity number vs `4dcaca7`
exists yet, none claimed; seeded scenes unchanged
(no prefs file is read or written there).

## Gap fixed (v1 evidence at 4dcaca7)

- Card folds were session-only: a relaunch reopened
  every collapsed project card, Settled (`olderOpen`)
  and Snoozed (`snoozedOpen`) group, and Recents.
  v1 persists all four in its nav prefs
  (`live.ts` `Prefs.collapsed` — Recents under the
  free-chat id — `olderOpen`, `snoozedOpen`, restored
  at startup), while `sidebarShowAll` is session-only
  and stays so here.
- Now `sidebar-prefs.json` carries `collapsed` /
  `older-open` / `snoozed-open` `{id: true}` maps
  beside the existing order/filter/worktree keys.
  `apply_lists` seeds a card with no session fold
  from the sets (first live list after relaunch);
  poll syncs live card flags back before the prefs
  write, so header, disclosure and reveal toggle
  sites all record without their own save. Only
  present cards move: a project missing from an
  incomplete list keeps its record, unfolding a
  present card clears it. Sync is gated on the
  first live list (`folds_live`) so seeded cards
  can never overwrite loaded prefs. Junk entries
  (non-true, blank ids, non-object maps) drop on
  read, like the activity folds.

## Remaining

- Coordinator exemption from the Snoozed group and
  the settle cap (still no `coordinator_project_id`
  on daemon/sidebar rows), omitted/older daemon
  paging behind Show more (`omitted` counts),
  Activity children nesting and the r67 remainder
  list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `project_fold_prefs_survive_relaunch`
(round-trip incl. Recents key, absent-project
record kept, junk dropped). fmt run; compile/test/
clippy on CI (memory-tight lane).
