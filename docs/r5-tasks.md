# R5 tasks CRUD daemon wiring — record

rust-anything: v1 `b482d8f` is judge. Recorded from
`apps/gpuix/src/tasks/{store,TasksPage,QuickAdd,LoadFailure,
loadFailure,TaskMenus}.tsx`, `shared/state/tasksModel.ts`,
`shared/lib/format.ts` (`relativeTime`), and the wire types
in `packages/koko-client/src/types.ts` (`TaskItem`,
`TaskItemsCreateParams`, `TaskItemsUpdateParams`). The
daemon methods exist — no RPC was invented:

| Call | Params (v1) | Answer |
| --- | --- | --- |
| `tasks.items.list` | `{}` (local; `{machine:"all"}` federation owed) | `{tasks: TaskItem[]}` |
| `tasks.items.create` | `{scope, project_id, title, status:"inbox"}` | `TaskItem` |
| `tasks.items.update` | `{id, status}` / `{id, priority}` / `{id, body, expected_revision}` | `TaskItem` |
| `tasks.items.delete` | `{id}` (soft delete) | — |
| `tasks.items.restore` | `{id}` (delete Undo) | `TaskItem` |
| `tasks.items.changed` (notification) | `{task?}` upsert / `{deleted_id?}` | — |

Statuses: `inbox/todo/running/needs_review/done/canceled`;
only inbox/todo/done/canceled are user-settable
(running/needs_review are daemon-owned). Priorities 0–4
(none/urgent/high/medium/low). Title/body edits guard on
`expected_revision` (CONFLICT on drift).

## Landed (feat/r5-tasks)

- `src/rest.rs`: `Task` carries daemon id/project_id/
  revision/rank/created_at/updated_at; `TaskCall` outbox
  (list/create/set-status/set-priority/set-body/delete/
  restore) drained in `poll` like the settings outbox.
  Folds mirror v1 `store.ts`: list replace, upsert freshness
  guard (revision, then `updated_at`), changed-fold guard
  (`>=` tiebreak), delete drops + Undo notice, create
  failure keeps the quick-add draft. No optimistic paint:
  rows change on settle, as v1.
- `src/daemon.rs`: `Command::Tasks` / `Event::TasksList` /
  `TaskSettled` / `TasksChanged`; bootstrap
  `tasks.items.list` at connect (v1 `useTasksFeed` mount),
  retry via the page; `tasks.items.changed` folds live.
  RPC errors settle named, session stands; transport loss
  mid-call settles connection-lost (draft/row kept, change
  may not have applied — never faked). Calls queued while
  disconnected run on the next session (dock/settings
  precedent; v1 throws "Reconnect to add a task" instead).
  Rows with no id or a future status are skipped, never
  painted wrong.
- Page states (v1): first load "Loading tasks…" (pad 32);
  first-load failure is `LoadFailure` ("Couldn’t load
  tasks", busy/can't-reach/generic sentence, Try again
  paints busy, error kept until the answer lands); loaded
  refresh failure is a problem line over rows that stay;
  empty state unchanged ("No tasks yet" / "No matching
  tasks"). Mutation failures paint an inline problem line
  ("Couldn’t save the task: …", v1 toast action phrases) —
  this app has no toast surface yet.
- Quick-add create scope: Global filter → global, else the
  selected thread's project, else global (v1 `quickAdd`
  subset). Detail status/priority cycle and criterion
  toggle (checklist line rewrite under revision guard)
  update live; delete confirms, then soft-deletes with
  Undo restore. Row `when` is v1 `relativeTime(created_at)`
  at fold time; project name resolves from the project
  lists ("Global" fallback, renamed when lists land).
- Seeded `--snap` scenes unchanged: `tasks_seeded` rows
  mutate locally, never dial, paint the same consts
  (loading/failure/problem/notice rows paint nothing when
  idle). Palette Tasks group now reads live rows too.
- Tests: fake-daemon session (bootstrap failure → retry
  list, create/update-status/update-body/delete/restore
  params + settles, RPC error settle, changed fold),
  parse/params units, rest fold/state/criteria/relative
  units.

## Landed (feat/tasks-r25, vs v1 `04b022b`)

Recorded from v1 `04b022b` `tasks/{RunComposer,TaskDock,
TasksPage,store,batch}.tsx`, `shared/state/tasksModel.ts`,
`shell/persist.ts`, wire types (`TaskItemsSendParams` /
`TaskItemsFollowupParams`), and daemon
`orchestrator/tasks.rs` (send adds the task mention +
saved follow-up for `message`; live run refuses a second
send; global task needs `project_id`).

- Send to agent (detail) opens the run composer panel
  (v1 dock field/composer subset; no collapsed field, so
  seeded detail paint is unchanged). Submit queues
  `tasks.items.send {id, provider{kind,instance}, model?,
  effort?, permission_mode, project_id, message{parts:
  [text]}, note_ids}` with the app composer's current
  picks (catalog fallback = first available, else v1
  "Install a coding agent, then try again."), project =
  task's own else first project (v1 default; picker
  owed), notes = attached + source deduped. When the
  latest run is live or the task needs review, submit is
  `tasks.items.followup {id, text}` instead (v1 default
  kind). Settles upsert + notice ("{key} started" /
  "Queued|Sent to Run N" / "Saved for the next run",
  v1 toast copy; Open action owed, no toast surface),
  composer closes and draft clears; failure keeps both.
  `Task` now folds `note_ids`/`source_note_id`/
  `pending_followup`/latest run (`latestRun`).
- Hide hints is v1 `prefs({showHints:false})`: local
  only, never a daemon call. Persisted device-locally in
  `<app root>/task-prefs.json` (`{"showHints":bool}`, v1
  `koko.tasks.prefs:local` subset), folded on first live
  list answer/failure (startup hook is main-owned; seeded
  scenes keep the default and never read/write). The
  hints bar paints nothing while off; Display gains
  Show/Hide keyboard hints (v1 DisplayMenu row).

## Owed (honest)

- RunComposer tray: provider/model/effort/permission/
  worktree/branch/project pickers, per-project send prefs
  (`koko.tasks.send:local`), batch send
  (`tasks.items.send_batch` + selection bar), follow-up/
  new-run toggle, pending-follow-up Clear, notes Remove,
  attachments/completions in the prompt, optimistic
  thread/message ids, toast Open action, collapsed dock
  field + ⌘↵. `use_worktree`/`base_branch` omitted
  (daemon default) until the worktree chip lands.
- Federation: all-machines list (`{machine:"all"}`),
  foreign-owner routing, federation footer.
- Quick-add scope chip menu (project picker), board/list
  inline quick-add rows, drag reorder (`before_id`),
  selection/batch bar, status/priority menus (cycle buttons
  stand in), project filter rows in the sidebar (inert),
  title/body in-place editing (autosave), notes attach.
  Keyboard landed r33 (docs/tasks-keyboard-r33.md);
  selection keys (x/⌘A/⇧ range) stay with the batch bar.
- Counts/filter semantics still the R4 subset: sidebar
  counts include done/canceled (v1 counts open only),
  Recently done is status-only (v1: done within 14 days),
  search is title-substring (v1: key/title/body ranked;
  ranked search landed r45, docs/tasks-search-r45.md).
  Changing these would move the seeded snaps; they belong
  with the tasks ref capture.
- Structured daemon problems (`data.problem` kind/subject)
  are not parsed by this client anywhere yet, so the
  LoadFailure sentence keys off the message text only.
- No v1 reference PNG for the tasks page yet (R4 owed), so
  no Δ8 claimed; seeded snaps judged visually as before.
