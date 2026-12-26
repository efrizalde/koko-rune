# Behavior lane r41 A — per-project settle cleanup writes

Base `ef3c807` (origin/main), v1 judge `efrizalde/koko`
`6b5042c` (v0.5.0, still latest main at lane start).
Audit source: behaviors-left audit 2026-12-26 §2/§3 —
"Extra settings rows with no v1 field flip locally,
patch only: … Stop dev servers, Clean build output"
and §3 settle rows, whose per-project half r39 left
owed ("per-project `older_after` + `clean_on_settle`").
Re-verified at `ef3c807`: Settings > Projects painted
two invented extra rows ("Stop dev servers" / "Clean
build output", local flips, `extra_4`/`extra_5` patch
records, never reaching the daemon) plus a placeholder
worktree size; no `thread_cleanup` anywhere in `src/`,
so a live daemon's per-project settle policy was
unreadable and unchangeable from rune. Picked over
Machines Tailscale/What-is-this and Send test
notification (URL-open / OS post, not daemon writes),
account Default-for-provider (needs the account sheet
write path), and onboarding style picks (device-local
appearance). Parallel r41 lanes own dock/term/palsgrp/
requests/sweep; this is the non-duplicating daemon
write.

## v1 record (6b5042c, read via `gh api`)

- `apps/gpuix/src/settings/Projects.tsx`: section
  "When a thread settles". Project select only when
  >1 project (`projects-select`); Auto-settle inactive
  threads only when `settings.older_after !==
  undefined` (`projects-older-after`, inherit = "Use
  the general setting" + `OLDER_AFTER_CHOICES`);
  Settle threads (`projects-settle-after`, never/
  thirty_minutes/two_hours/one_day = Only when
  archived / After 30 minutes idle / After 2 hours
  idle / After a day idle); switches Stop what a
  thread started when it settles
  (`projects-stop-on-settle`), Clean build output when
  it settles (`projects-clean-on-settle`), Clean build
  output when archiving (`projects-clean-on-archive`);
  Build output folders full-width field
  (`projects-folders`, blur/Enter save). Titles and
  descriptions verbatim in the pane.
- Writes: `updateSettings({ thread_cleanup: {
  ...current, [project.id]: { ...current[project.id],
  ...patch } } })`; inherit deletes `older_after`
  from the entry. `ThreadCleanupSettings`
  (koko-client types.ts): `older_after?`,
  `settle_after?`, `stop_on_settle?`,
  `clean_on_settle?`, `clean_on_archive?`,
  `build_output_folders?` (empty/absent =
  `DEFAULT_BUILD_OUTPUT_FOLDERS` target, node_modules,
  .next, .nuxt, .svelte-kit, .turbo, .parcel-cache,
  dist, build, DerivedData, .build). Everything off
  by default.
- `parseFolders`: comma/space separated, `.`/`..`/
  `.git` and path-separator names dropped, deduped;
  empty parse restores current text, unchanged list
  writes nothing, default list stores `[]`.
- No projects: section "Projects", row "No projects
  yet" / "Add a project from the sidebar, then choose
  what happens when its threads settle."
- Below: Worktrees section (`cleanup.worktrees`,
  per-row `cleanup.worktree.usage` / `.clean`).

## Landed (feat/behavA-r41)

- `Settings.thread_cleanup` mirrors the daemon map
  whole in `apply_doc` (sibling projects and unknown
  fields kept); `cleanup_of` reads one project (`{}`
  default). `set_thread_cleanup` merges a patch into
  the mirror and, live, into the held document and
  queues `Out::SettingsDoc` (`settings.update`
  outbox); a null patch value deletes its key
  (inherit). Seeded (no document / empty seed id) the
  mirror flips locally and records only — nothing
  faked as persisted, same as every seeded switch.
- Projects pane is now `projects_pane` (v1 order,
  titles, descriptions, testIds as element keys):
  project picker when >1 (press cycles, repo-wide
  select substitute; selection key is daemon id live,
  name for seed rows), auto-settle row gated on the
  global `older_after` presence exactly as v1,
  settle-after select, three switches, folders field
  (draft keyed by selected project, re-seeds on
  switch; Enter/blur save with v1 parse/default/
  empty rules). The invented extra rows are gone.
- No settings-projects reference frame exists in
  `reference-6b5042c`, so no parity number is claimed;
  seeded paint changes toward v1 (real rows, all-off
  defaults, auto-settle hidden without the field).

## Still owed

- Worktrees section: `cleanup.worktrees` list,
  per-row usage sizes, Clean build output
  (`cleanup.worktree.clean`) + kept/freed lines; the
  section keeps its unknown-size row meanwhile.
- Select popovers (repo-wide), settings-search
  entries `project-auto-settle` / `clean-on-settle`
  (+ r39's `auto-settle` / `archive-settled`; search
  routing is appearance-only today).
- Live-daemon `settings.update` exercise + device
  test; unsigned, not release-ready.

## Gate

Unit test `project_cleanup_writes_merge_into_thread_cleanup`
(mirror/sibling/unknown preservation, merge + outbox,
inherit delete, folders parse/default-`[]`/empty
restore, seeded local-only). fmt + clippy
`--all-targets -D warnings` + workspace tests +
ohmyrust audit — results in the lane report.
