# Settings r54 — Storage worktrees (a29d4c6 delta)

Lane `feat/set-r54`, base `origin/main` `ed716f2`
(r53 merged, 96.4069/96.0898 vs `7d6028d`, stale vs
`a29d4c6`). Judge: koko `a29d4c6` (v0.5.2, re-verified
latest main at lane start), delta `7d6028d..a29d4c6`
read as text. Pin/refs/bundled kokod stay `7d6028d`
(pin lane's slice; no fake bump here).

## Audit (settings/accounts/providers/appearance)

Delta in scope, by size: settings loading skeletons
(`skeletons.tsx` +546, wired through Accounts/About/
Storage/primary/secondary/Tools/Memory/InstalledAgents
etc. — paint-only, no persistence), Storage worktrees
(`StorageWorktrees.tsx` +135, `storageWorktrees.ts`
+94, daemon `storage_worktrees.rs` +295, client types
+ feature flag), account-offer spoken results
(+334 with tests), settings-recovery spoken (+46),
`installedAgentsModel` (+56), pricing 1h-cache/fast
(daemon store), theme palette-import perf. Providers
delta is daemon-side Muse context fixes, nothing in
the settings pane. Biggest functional slice with real
persistence: Storage worktrees — taken whole.

## v1 record (a29d4c6)

- Section paints only when `daemon.info.features`
  carries `storage.worktrees.v1`
  (`supportsStorageWorktrees`), between the sizes card
  and Terminal command history. Search section
  `storage-worktrees` (Worktrees; keywords verbatim).
- `storage.worktrees {}` on mount: rows by project
  (daemon order), branch title, detail line
  (health label + reasons + "Used by …" with
  `(archived)`), path tertiary, health word right
  (green when safe) over estimated size. Total row:
  "All worktrees"/project name, "`{n} worktrees ·
  about {size}[, still measuring]`. Sizes are
  estimates.", error line on refusal, skeleton while
  loading. Group header rows only in all-projects
  view ("about {size}", "Measuring…" while any row
  unmeasured).
- Unmeasured non-missing rows fill via
  `cleanup.worktree.usage {path}`, one at a time;
  a refusal settles that row at 0 (blank size).
- Filters (rows exist): project Select (All projects +
  groups, only when >1 project) and Show segmented
  All/Can be freed/Kept with counts. Safe set is the
  project view's safe rows regardless of Show.
- Free up: button `Free up N worktree(s)` when safe
  rows exist; 448 confirm dialog, title
  "Free up N worktrees?", body names checkouts/scope/
  size + build-output loss + branches/conversations
  stay + re-check before removal; Cancel / Free up
  (destructive, busy while freeing).
  `storage.worktrees.free {paths, project_id?}` —
  daemon re-checks each; outcome line
  "Freed N worktrees, about X. Kept 1 that changed
  since the list: {reason}" / "Nothing to free.",
  then the list refreshes. Refusal toasts in v1.

## Ported

- `src/storage_rpc.rs`: health parse/labels (unknown
  word = Kept, never safe), row parse, grouping,
  total/free-label/free-body/free-outcome/detail
  wording — v1 `storageWorktrees.ts` cases as unit
  tests.
- `src/settings.rs`: `Call::{StorageWorktrees,
  StorageWorktreesFree, WorktreeUsage}` with exact
  wire shapes (free is the mutation), state + fold
  (list/error, one-at-a-time measuring with
  refusal-settles-0, free success closes + outcome +
  refresh, refusal keeps dialog with reason — no
  toast surface here, same as history clear), tab
  entry re-asks the list when supported, section +
  filters + confirm dialog painted as above, search
  entry `storage-worktrees`.
- `src/main.rs`: `daemon.info` features set
  `worktrees_supported` beside `acp_supported`.
  Against the bundled `7d6028d` kokod the feature is
  absent, so the section stays hidden — real, not
  faked; it lights up with the a29d4c6 pin bump.
- Deviations named: project filter cycles on press
  (house select seam; popover owed with the other
  cycle selects), loading paints the "Loading
  worktrees" label where v1 paints a skeleton bar
  (settings skeletons owed whole), announcer/live
  region for the outcome not painted.

## Left (named, not hidden)

- Settings loading skeletons (the delta's biggest
  paint slice), account-offer + settings-recovery
  spoken results, installedAgentsModel changes.
- r53 tail unchanged: HelperHealthNotice, Source
  control, Preview folders, live provider options,
  remaining cycle selects, icon-set artwork,
  hardcoded reads, OS translucency, theme cross-fade.
- Not release-ready: unsigned, no device test; the
  section is unverifiable live until bundled kokod
  reaches a29d4c6.

## Gate

- Tests: `worktree_groups_totals_and_wording_match_v1`,
  `free_up_outcome_matches_v1` (storage_rpc),
  `storage_worktrees_list_measure_and_free_fold_like_v1`
  (settings). fmt/clippy/ohmyrust + CI in lane report.
