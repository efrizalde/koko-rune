# Thread lane r26 — archive/rename residual honesty

Base `8c84d1a` (origin/main), v1 judge `efrizalde/koko`
`04b022b` (v0.4.5, latest main re-verified at lane start;
end check in the lane report).

The audit item this lane was dispatched on (archive confirm
+ inline rename intent-only, behaviors-left §1) already
landed in behav-r24 (`f89a8eb`, merged `d2b9628`):
`threads.archive {thread_id}` and rename via
`threads.update {thread_id, title}` (v1 `nav/actions.ts`
`archiveThread`/`updateThread`; no `threads.rename` RPC),
optimistic rename title with rollback + named notice,
archive row drops on daemon settle, refusal keeps the row.
This lane closes the residual gaps around that wiring:

- A no-id (seeded/demo) row in a live session no longer
  fakes success: archive refuses by name and keeps the
  row, rename refuses by name and does not paint the
  title. Seeded scenes (no client) keep local behavior.
- Rename captures the daemon id at palette entry and
  resolves the commit by id, so a list refresh under the
  edit cannot rename the row that slid into its index; a
  captured id that left the list refuses by name.
- A second archive confirm while one is queued queues
  nothing twice; a rename committed while an earlier one
  is still queued coalesces onto it (newest title, the
  original `previous` stays the rollback target).
- An archive settle invalidates the palette Archived-tab
  cache, so the tab refetches including the new row.

## Still owed

- `seen_last_seq` on `threads.archive`: the row model
  carries no per-thread seq and the v1 wire field could
  not be re-verified this lane (GitHub API rate-limited),
  so it stays omitted rather than guessed.
- Undo toast (`threads.unarchive`): no toast surface yet;
  the notice pill lives in `main.rs`, outside this lane.
- F2 rename entry (palette command is the entry).
- Rename rollback ordering once a rename has drained to
  the client and a second rename commits before the first
  settles: coalescing only covers the queued window.

## Gate

New unit test `archive_and_rename_refuse_no_id_rows_live`
(live no-id refusal, archive dedupe, rename id resolution
+ coalesce + gone-id refusal, archived-cache invalidation)
beside r24's `archive_and_rename_queue_live_and_roll_back`
and the fake-daemon wire-param asserts. fmt + clippy
`-D warnings` clean.
