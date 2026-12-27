# Round 54 sidebar/projects/tasks (koko 7d6028d -> a29d4c6)

Base: koko-rune `ed716f2` (r53 merge). Judge: koko
`a29d4c6` (832 commits past the `7d6028d` pin; v0.5.2
line), read as text in the v1 checkout. This lane ports
the biggest sidebar slice; the pin/refs/bundled-kokod
chase itself is not this lane's.

## Audit (sidebar/projects/spaces/tasks/schedules delta)

Desktop (`apps/gpuix/src`) files changed in lane scope,
7d6028d..a29d4c6: Sidebar.tsx +14, sidebar/rows.tsx
+81/-?, sidebar/model.ts +20, sidebar/worktreeGroups.ts
new (54) + tests, dialogs/CloneProject.tsx new (117),
spaces/{DeleteSpace,SpaceEditor,current}.tsx/ts plus new
spoken-result modules + tests, schedules/{format,store,
ScheduleEditor} small, settings/Projects.tsx skeleton
rows, requests/ScheduleCard.tsx spoken results,
onboarding/StyleScene.tsx default sidebar view choice.

Slices, biggest first:

1. **Group sidebar threads by worktree (#267, PR #2139,
   `4fd73d17`)** — filter-menu checkbox, cluster rows,
   fold state persisted, model grouping. Ported here.
2. Clone a repository into a new project (PR #2133/
   #2134): new CloneProject dialog + `projects.clone`
   RPC + daemon clone. Not ported: needs the dialog
   surface and RPC wiring together; owed whole.
3. Spaces spoken results + delete-navigation generation
   guard (`spaces/current.ts` +50, DeleteSpace/
   SpaceEditor spoken modules): owed; touches the
   delete-space flow end to end.
4. Schedule cleanup (#1523, PR #2121): `cleanup_at` on
   finished one-time schedules — list line "Done ·
   removed <date>", cleanup note, cleanup-due sort
   last. Owed; needs `cleanup_at` plumbed from the wire
   (daemon is bundled, so it arrives with the pin chase).
5. Onboarding Look & Feel: choose default sidebar view
   (Projects/Activity, PR #2146). Owed to onboarding.
6. Settings -> Projects worktrees loading skeleton
   rows. Owed to settings.
7. Tasks: no desktop surface change in scope (daemon/
   store one-liners only); tasks spoken results already
   landed pre-pin.

## Ported: group by worktree (#267), 1:1

- `src/projects.rs`: `worktree_place` (v1 `worktreeOf`:
  key = `worktree.path || cwd`, label = branch else
  folder name, never blank; no worktree = main
  checkout), `worktree_clusters` (v1
  `worktreeClusters`: first-appearance order, child
  rows follow the top-level thread above them, count =
  top-level threads, `None` when no worktree row so the
  plain list is untouched), `worktree_fold_key`
  (`{project}:{cluster}`), `Ui::toggle_worktree_fold`
  / `worktree_open` (the open chat's cluster stays
  open). `group_by_worktree` + `worktree_folded`
  persist in `sidebar-prefs.json` beside hide-empty
  (v1 nav prefs; only `true` folds read back).
- `src/daemon.rs` / `src/main.rs`: `worktree_path`
  carried from wire `worktree.path`; `Some("")` when a
  worktree is recorded without a path, so grouping by
  `cwd` still happens exactly as v1.
- `src/projects/overlay.rs`: "Group by worktree"
  checkbox in the filter menu, Projects view only,
  beside "Hide empty projects" (v1
  `filter-group-by-worktree`); menu stays open.
- `src/main.rs` `project_block`: grouping applies to
  the plain list only — any filter or the bell lists
  matches flat (v1 `!shown`). Main-checkout threads
  keep the plain list; clusters follow in
  first-appearance order, before Settled/Archived
  (v1: before snoozed/older; settled threads stay in
  Settled, as v1's Older group is outside clusters).
  Cluster row is v1 `WorktreeRow`: 28px, chevron slot,
  13px git-fork glyph muted 0.58, branch label muted
  0.72 truncating, count (12px, muted 0.5) only while
  shut, aria "Worktree <label>, <n> chat(s),
  expanded/collapsed", press folds/unfolds. Hover is
  the local disclosure wash (Settled row), not v1's
  accent hover.

Named gaps vs v1: no sidebar keyboard cursor exists in
rune yet, so v1's Enter/Left/Right on cluster rows has
no host (same for Older/Snoozed rows); the 8-thread
project cap/`more` row interaction (main list keeps
the cap, clusters uncapped) rides on the still-owed
cap itself; child-thread nesting is flat in rune's
project block, so the child-follows-parent rule is in
the pure cluster function and its test but rows paint
flat as before.

## Gate

- `cargo fmt -- --check` clean.
- `cargo check --all-targets` clean.
- Targeted tests pass: `group_by_worktree_clusters_
  match_v1` (v1 `worktreeGroups.test.ts` cases + fold/
  prefs) and `parse_lists_decodes_sidebar_rows_and_
  head` (now asserting `worktree_path`). Full suite
  not run in this lane (shared-machine OOM/quota under
  the 12-worker round; merge lane owns the full gate).
- `cargo clippy --all-targets -- -D warnings` clean
  (one `fn_params_excessive_bools` on the first pass,
  fixed by moving the holds-selected rule to the
  render call site).
- `ohmyrust audit --changed`: 0 errors (pre-existing
  file-size/clone-density warnings only).
- No snap: seed rows carry no worktree and grouping
  defaults off, so seeded parity frames are unchanged
  by construction; a cluster scene needs a seeded
  worktree thread + the pref on, owed with the next
  refs capture at the new pin.
