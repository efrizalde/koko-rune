# Round71 sidebar: Never auto-settle + coordinator menu exclusions

Lane `feat/r71-sidebar` off origin/main `5c0401f`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/rows.tsx` `ThreadRowContextMenu`,
`sidebar/model.ts` `settleOf`, `nav/glyphs.ts`
`neverSettle`). No parity number vs `4dcaca7`
claimed; seeded scenes carry no open thread menu,
so seeded paint is unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- The thread menu had no Never auto-settle row at
  all, and `keep_out_of_older` was dropped at list
  parse, so the flag could neither paint nor toggle.
  It also offered Settle/Reopen on the coordinator,
  which v1 never does (`settleOf` returns undefined
  for `coordinator_project_id`).
- Now `daemon::ThreadRow` parses `keep_out_of_older`
  (absent = false) and `apply_lists` carries it onto
  the sidebar row. The menu paints the checked
  "Never auto-settle" row after Mark unread (v1
  order, `refresh-cw-off` glyph, trailing tick +
  selected a11y state while on) for every
  non-coordinator row; the coordinator carries
  neither it nor Settle/Reopen (v1
  `!thread.coordinator_project_id`).
- Pick toggles optimistically and queues
  `threads.update {thread_id, keep_out_of_older}`
  via `PaletteCall::KeepOutOfOlder` (coalesced like
  Pin); a refusal restores the prior state in main's
  Palette fold. Seeded rows toggle locally; a no-id
  row in a live session refuses by name. Mechanical
  `false` fills in `merged.rs`/`pals_ui.rs` test rows
  and main test rows for the new field.

## Remaining

- Create-coordinator press still has no draft-purpose
  plumbing (v1 `newThread(id, 'coordinator')` →
  draft `purpose: 'coordinator'`; composer/send
  surface), Migrate to project… menu row (v1
  excludes coordinators and child threads; the
  existing dialog targets the selected thread only),
  omitted/older daemon paging behind Show more
  (`omitted` counts), Activity children nesting and
  the r67 remainder list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: coordinator/checked asserts in
`sidebar_thread_menu_acts_on_the_row_not_the_selection`,
wire parse asserts in
`parse_lists_decodes_sidebar_rows_and_head`.
rustfmt run on touched files; targeted check/test
locally, full compile/test/clippy on CI.
