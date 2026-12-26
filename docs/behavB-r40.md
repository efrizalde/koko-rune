# Behavior lane r40 B — tasks batch send to agent

Base `885522e` (origin/main), v1 judge `efrizalde/koko`
`6b5042c` (v0.5.0, still latest main at lane start).
Audit source: behaviors-left audit 2026-12-26 §8 —
"Batch Send to agent + batch composer
(`tasks.items.send_batch`, combined/separate, BatchChips)
missing; bar paints no send button; status-menu
'Send to agent…' row missing". Re-verified at `885522e`:
selection set + bar + menus landed r36, but the bar still
painted no send button and no `send_batch` existed in
`src/`. r37 (schedules model/effort), r38 (composer
secret catcher), r39 (settings settle rows) did not touch
tasks; r40 behavA/onbset/dock/find/pals/term/transcript
lanes are other surfaces, so tasks batch is the
non-duplicating daemon-write slice.

## v1 record (6b5042c)

- `tasks/SelectionBar.tsx`: "{n} selected", primary
  "Send to agent" (`task-batch-open`) before Status /
  Priority / Delete / Clear; press =
  `setTasks({composer: ids})`. Bar + hints give way to
  the composer (`tasks/batch.ts` `footVisible`).
- `tasks/TaskMenus.tsx`: status menu tail is a separator
  + "Send to agent…" (`composer: ids`).
- `tasks/RunComposer.tsx`: a run opened on several tasks
  stays a batch when removals leave one (never a
  follow-up); draft keyed by the opening set
  (`task-batch:{ids}`); mode state defaults `separate`;
  notes = union of picked tasks' linked + source notes,
  deduped; `incompatible` = combined over >1 effective
  project; guards in order: provider ("Install a coding
  agent, then try again."), global task without project
  ("Choose a project to run these tasks in."),
  incompatible ("Combined tasks must belong to the same
  project. Choose separate runs."). Send =
  `tasks.items.send_batch {ids, mode, ...common}` where
  common is the single-send params (provider, model,
  effort, permission_mode, project_id, message,
  note_ids). Result `{started: [{task, thread_id}],
  skipped: [{id, reason}]}`: started upsert, toast
  "{n} tasks started" with skipped "key: reason" lines
  as description, selection becomes the skipped ids,
  composer closes; none started throws the skipped lines
  (or "No tasks started.") and the composer stays.
- `tasks/BatchChips.tsx`: tasks chip "{n} tasks" with a
  remove control per task ("Tasks in this run"); mode
  chip "Separate runs" / "One run" ("Run tasks as",
  hints "One agent per task" / "One agent for all
  tasks"). Removing a task also drops it from the
  selection; removing the last closes the composer
  (`removeFromRun`).
- Placeholder "Tell an agent what to do with these
  tasks…"; incompatible line "Choose separate runs for
  tasks in different projects."

## Landed (feat/behavB-r40)

- Selection bar paints primary "Send to agent"
  (`task-batch-open`, v1 order) opening the batch
  composer on the selection; status menu gains the
  separator + "Send to agent…" tail (one target opens
  the single composer in its detail, several open the
  batch); Cmd/Ctrl+Enter on a multi-selection opens the
  batch composer instead of the focused task's single
  one. Bar + hints hide while the batch composer is open
  (`footVisible`); Esc closes it before clearing the
  selection.
- Batch composer over the list: "{n} task(s)" + mode
  button (Separate runs / One run, press cycles — the
  repo-wide select substitute), one row per task
  (key + title + Remove, v1's chip menu inline),
  incompatible + linked-notes lines in v1 copy, prompt
  field with v1 placeholder, Send. Draft belongs to the
  opening set; mode resets to separate on a fresh set;
  removals drop from batch + selection, last removal
  closes, a batch reduced to one stays a batch.
- Submit queues `TaskCall::SendBatch` through the
  existing `task_outbox` drain: wire
  `tasks.items.send_batch {ids, mode, provider,
  permission_mode, project_id, message, note_ids,
  model?, effort?}` (common params shared with single
  send; unset model/effort omitted). Provider/model/
  effort/permission are the app composer's picks, as
  single send (tray pickers + per-project send prefs
  still owed). Guards run in v1 order with v1 copy;
  seeded rows refuse as single send does. Nothing
  paints as sent before the settle.
- Settle: daemon parses `{started, skipped}`; started
  rows upsert (project-named in main like single send),
  selection becomes the skipped ids, composer closes,
  draft clears, notice "{n} tasks started" plus
  "key: reason" skipped lines. None started settles as
  the v1 failure (skipped lines / "No tasks started."),
  composer + draft kept; transport/RPC failure likewise
  keeps both and names "Couldn't send the tasks to an
  agent".

## Still owed (audit §8, re-verified at 885522e)

- BatchChips popover menus (tasks list + mode menu with
  hints; inline rows + cycle button stand in), toast
  Open action on the started notice (no toast surface,
  as single send), tray provider/model/permission/
  project/worktree pickers + per-project send prefs
  (`koko.tasks.send:local`), notes Remove control.
- ProjectMenu, MoreMenu (schedule / move up-down), drag
  reorder, cmd/shift-click row pick, board-card hover
  checkbox, menu click-outside close + anchored
  position + keyboard nav, scroll-into-view.
- Not release-ready: unsigned, no device test. Seeded
  scenes start unselected with no batch composer, so
  seeded paint is unchanged; no parity % claimed.

## Gate

Unit tests `task_batch_composer_opens_submits_and_settles`
(open/draft-key, combined-project refusal, separate
submit ids/mode/notes-union, settle upsert + skipped
selection + notice, removeFromRun, failure keeps
composer) and daemon wire/parse assertions in
`parse_task_skips_unpaintable_rows` (send_batch params exact,
started/skipped parse, junk dropped). CI run
51940367440 linux green (fmt + clippy `--workspace
--all-targets -D warnings` + workspace tests); first CI
run caught a `clippy::panic` in the new test, fixed in
`b774f43`. Local `cargo check`/targeted test starved
under parallel-lane load (link unfinished at 50min,
killed once CI linux went green). ohmyrust audit: 1
error, pre-existing in untouched `src/pals_create.rs`
(TRIVIAL_WAIVER_REASON), 88 warnings; no new findings
in touched files. `CARGO_BUILD_JOBS=1` throughout.
