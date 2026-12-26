# Schedules editor + reload-on-last_run (feat/schedules-editor)

rust-anything record from v1 `49fe014` (0.4.3):
`apps/gpuix/src/schedules/ScheduleEditor.tsx`,
`SchedulesPage.tsx`, `store.ts`, `format.ts`,
`templates.ts`, `proposalTiming.ts`,
`packages/koko-client/src/types.ts` (ScheduleDraft /
Schedule / timing unions + method map),
`scheduleTemplates.ts`, `scheduleTiming.ts`, and the
daemon half in
`crates/koko-daemon/src/orchestrator/schedules.rs`.

## Daemon arms at 49fe014 — all present

`schedules.create` (`schedule_create_routed`),
`schedules.update` (`schedule_update_routed`),
`schedules.preview` (`schedule_preview`),
`schedules.run`, `schedules.delete`,
`schedules.approve`, `schedules.mark_seen`,
`schedules.get` (with `older_runs_exist`),
`schedules.list` (with `time_zone`),
`schedules.set_enabled`. Nothing had to be faked; every
editor action below sends the real call and a refusal
names itself in the editor.

## Landed

- Opening a schedule opens the editor (v1 page, 620
  column, gutter, top 48 / bottom 96): borderless
  28/650 name (placeholder = prompt first line), summary
  card (next/paused headline, timing phrase + place +
  missed sentence), shared/proposed/waiting/paused/
  last-failed banners with Approve / Open thread /
  Try again, prompt card, When card, runs-with card
  (Computer/Project/Agent), More options (Each run,
  If busy, If it can't run, Permissions, Time zone,
  Use a cron line), Discard/Save row, error line,
  Past runs.
- When card: Days of the week / On an interval / Once
  segments, time field, day pills + caption (seven days
  = daily), interval hours + count-from-finish switch,
  after-finish minutes, once date+time, cron line under
  More options. `schedules.preview` (count 5) drives the
  next-run tiles, the timing error, and the passed-time
  line; Save disables on a timing error.
- New schedule (sidebar +, empty-page button) opens the
  creating form with v1's initial draft (weekdays 09:00,
  first project, picked agent, supervised, home,
  new-each, missed default by kind); starter templates
  and Suggested rows prefill name/prompt/timing unsaved
  (exact v1 template copy).
- Save validates prompt/project in v1's words, then
  `schedules.create` / `schedules.update {id, draft}`.
  The draft is built from the stored schedule's draft
  fields, so script/pre-run-check/repo/proposal marks
  this build does not paint are not dropped on update.
  Settles upsert the row and leave the editor clean;
  refusals (incl. offline) name themselves, form stays
  dirty. Discard reverts to the opened copy.
- Pause/Resume, Run now, Delete (confirm card, sessions
  kept — v1's preselected choice) ride the page top;
  v1 puts them in the title bar (seam owed). Opening a
  schedule with unseen failed runs sends
  `schedules.mark_seen`. A repo-shared schedule is
  locked (edits refuse, no save row) with its review
  banner + Approve.
- Reload on last_run: `schedules.list` rows now carry
  the whole schedule, `next_run_at`, and the
  `last_run` key (id|outcome|queued — v1 PastRuns effect
  deps). A list fold that changes the open schedule's
  key re-asks `schedules.get`; an unchanged fold does
  not. `schedules.get` also upserts its schedule copy
  (v1 loadRuns putIn). A clean editor adopts an outside
  save from the list fold; a dirty form keeps the
  person's edits (v1 shown-copy rule). The home time
  zone from `schedules.list` seeds new schedules.
- Seeded scenes unchanged by construction: the editor
  only paints when a schedule is opened/created; the
  seeded schedules scene has neither. Template
  names/blurbs/timing lines paint identically.

## Residuals (honest)

- Picker menus cycle on press (Computer home/any,
  Project, Agent, Model, Effort, Each run, If busy, If
  it can't run, Permissions) — the popover seam is owed
  repo-wide; values/wire shapes are v1's. Model/effort
  picking landed r37 (feat/behav-r37, vs v1 6b5042c
  ScheduleEditor ModelPicker): Model/Effort cycle rows
  in the runs-with card over the live `providers.list`
  catalog for the draft's agent, Default = `model: null`
  / `effort: null`, picking a model carries its default
  effort (v1 `onModelChange` patches both), efforts
  follow the picked (else catalog-default) model with
  `supported_efforts` fallback, an unknown saved model
  shows by name and cycles to Default, no catalog = row
  shows saved/Default and press is a no-op (never a fake
  list), agent change still clears model+effort. No
  account picking, no fixed-machine picking (a fixed schedule
  shows its machine; cycling moves it home/any), no
  cross-machine holder/project translation (home daemon
  only), no move offer / always-on, no duplicate/share.
- Time is a typed HH:MM field, not v1's TimePicker
  popover; preview re-asks on structural timing changes
  (preset/days/cron/interval switch, open, save), not
  per keystroke in the time/date/cron fields.
- Once date+time is read as UTC (no zone conversion in
  this build yet); summary countdown ("in 2 h") and
  when-phrase ("tomorrow") are not painted — the
  headline carries the full date instead.
- Delete keeps sessions always (no archive/delete
  session choice), title-bar actions seam above, no
  toast surface (Run now outcomes land via PastRuns /
  list). Suggested dismissal landed r28 (docs/
  settings-persist.md).
- Not release-ready: Grope device test zero, unsigned.
