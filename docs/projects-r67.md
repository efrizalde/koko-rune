# Projects settings revamp (r67) — v1 44e1640..4dcaca7

Judge: v1 `apps/gpuix/src/settings/Projects.tsx` (1311 lines at
4dcaca7), `projectsModel.ts`, `projectPages.ts`, `sections.ts`,
`SettingsScreen.tsx`, `skeletons.tsx`, `projects.fixture.tsx`.

## Ported

- `projectsModel.ts` pure logic in `src/settings.rs`:
  `parse_folders`/`folder_text` (pre-existing), `folder_name`,
  `project_matches_filter` (visibleProjects filter half),
  `worktree_default_choice`/`worktree_default_value`,
  `validate_task_prefix`, `project_summary_badges`,
  `roots_apply_params` (rootAccess/rootRemove payloads),
  `skip_why`. Unit-tested (`projects_model_matches_v1`).
- `projectPages.ts`: `PROJECT_PAGES` + `project_page_for`;
  settings search entries for the four Projects sections and
  the painted controls (v1 titles/keywords verbatim), deep
  links land on the right sub-page.
- Tab description/keywords = v1 SettingsScreen row.
- `source_control` writing style state: `apply_doc` reads
  `writing_style`/`custom_writing_style`, patches write nested
  with siblings kept (`settings.update` via the outbox).

## Remaining (exact)

- Accordion list UI + Global defaults pane + segmented header
  (in progress this lane, next commits).
- Per-project fields Rune's `Project` row does not carry yet
  (`src/main.rs` Project / `src/daemon.rs` ProjectRow parse):
  `members` (name/path/status), `roots` + `roots_revision`,
  `task_prefix`, `worktrees_default`, `worktree_seed`,
  `brief_in_all_threads`, `coordinator`, `worktree_copy`,
  OMP `project_profiles` paint. Their rows/actions
  (repositories + extra folders lists, root access/remove,
  task prefix, worktree override/seed, brief, coordinator
  overrides, OMP profile) need that parse + a generic
  `projects.update` intent first; model payloads above are
  ready for roots.
- `cleanup.worktrees` list + `cleanup.worktree.usage`/`clean`
  rows (ProjectWorktrees/WorktreeRow): no settings Call seam
  for it yet; the pane keeps the honest unknown-size row.
- Add project / Add group / Clone header actions and the
  folders/repositories/provision dialogs: create flows live in
  `src/projects.rs` overlay, no settings entry point yet.
- Loading skeleton (`skeletons.tsx` projects cases): Rune
  settings has no loading gate/skeleton paint yet.
- Custom writing style 600ms debounce: saves on blur/submit.
