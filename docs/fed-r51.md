# fed r51 — merged-list model seam + machine glyphs

Base `origin/main` 82dbaa8 (r50 merge). Judge
re-verified at lane start: koko main still `7d6028d`
(`7d6028db3a54f758dffb2b936c56197fc121367b`, v0.5.1)
= pin (`src/bundle.rs` `KOKOD_PIN`) = refs = bundled
kokod. No chase owed. v1 read as text via `gh api` at
that sha: `packages/koko-client/src/machineMerge.ts`,
`apps/gpuix/src/machines/merged.ts` + `merged.test.ts`,
`apps/gpuix/src/sidebar/MachineBadge.tsx` + `rows.tsx`
badge placement, `packages/koko-client/src/types.ts`
(`RepoIdentity`, `Project.repo`/`repos`),
`subagents.ts` (`isRemoteChildThread` /
`isInboundThread`).

## Slice

behaviors-r49 §1 biggest structural gap: per-machine
connections + merged threads/projects/tasks lists,
`machine_id`/`checkout_machines` never filled, no
machine glyphs on remote rows. Wiring live remote
list fetches into `fetch_lists` without the merge
model would duplicate project rows (ids are per
machine) and route remote rows at the local daemon,
so this lane lands the model seam the fetch wiring
stands on, plus the glyph paint that consumes it —
both judged against v1's own merge tests. No fake
remote rows: nothing paints until a real merged list
feeds `apply_lists`.

## Landed

- Wire inputs that were dropped: `ProjectRow.repo` /
  `repos` (`RepoIdentity`: root_commit, root_commits,
  remote; blank words absent, empty identities drop),
  `ThreadRow.origin`. Also fixed `inbound`: wire is an
  info object, parsed as bool before, so inbound
  threads never read as inbound (v1 presence check).
- `src/merged.rs` `merge_lists` (v1 `mergeProjects` +
  `ListMerger.merge`): logical grouping by repository
  identity — shared root commits union (multi-root
  histories), remote-only checkouts join the single
  root group with that remote, groups merge only with
  same-member groups, free chat never merges; local
  row wins, remote-only projects append in the default
  space; `checkout_machines` filled on every listed
  row (v1 `machinesOf`, the field the sidebar machine
  filter already reads); remote threads remapped under
  the listed row with `machine_id`, `own_project_id`,
  `own_project_name` (subfolder), offline + last-seen;
  inbound/archived/child remote threads unlisted,
  remote delegated children split out with
  `parent_thread_id` = delegating thread; newest-first
  order with scoped-key tiebreak.
- Machine glyphs (v1 `machineGlyphs`/`MachineBadge`):
  candidate letters from name segments (camel/digit
  boundaries), distinct assignment in id order with
  assigned letters kept, FNV-1a hue from machine id;
  badge paints on remote thread rows after the
  worktree marker (14px, radius 4, oklch tints both
  themes, two letters smaller, full name as accessible
  label). Local/seeded rows carry no machine, so
  seeded snaps are unchanged by construction; no Δ8
  claimed.
- `Thread` carries `own_project_id` /
  `own_project_name` / `machine_offline` through
  `apply_lists` for the routing lane, and
  `apply_lists` runs local projects through
  `merge_lists` once the local machine id is known,
  so `checkout_machines` records the local checkout
  through the real seam (filter-identical to
  none-recorded until remote lists feed in).

Deviations: replicated space placements (v1
`logicalSpace`) not ported — remote-only projects
take the caller's default space; WeakMap row-identity
memoization has no value-type analogue/consumer yet;
gone-group copies (`goneOf`) need group member
status `ProjectRow` does not carry; glyph letter
assignments are computed per paint over the current
machine set, not persisted across renames (v1 saved
record owed); badge has no hover tooltip (no row
tooltip host), accessible label only.

Tests: merged cases ported from v1 `merged.test.ts`
(same-repo one row, remote-only default space, free
chat merge + hidden kinds, offline/last-seen, remote
child, subfolder name) + identity grouping edges
(remote join, multi-root, group set) + glyph
distinct/stable/hue cases; daemon parse test extended
(repo/repos/origin/inbound-object).

Still owed (federation): per-machine list fetching +
cache/offline store feeding `merge_lists` into
`apply_lists` (then remote-row open/routing by
machine + own project), merged tasks, MachinesFooter,
borrow opener UI, update-run phases/retry/persist,
SSH-add environment dialog, clipboard-auto,
stolen-remove variant, ts_name tooltip, composer
`watchOutbox`, glyph assignment persistence + badge
tooltip, second-machine device verification (zero).
Not release-ready: unsigned, no device test.

Gate: ohmyrust audit --changed 0 errors (pre-existing
file-size/clone warnings only), `cargo fmt --check`
clean, clippy `--all-targets -D warnings` clean,
targeted tests green (6 merged + parse_lists +
machine-filter/apply-lists, 10 passed). First test
compile OOM-killed under 12-lane load (rune-runtime
SIGKILL) and one clippy run hit disk quota; `-j 1` +
`CARGO_PROFILE_DEV_DEBUG=0` landed both. Full suite
not run locally; CI gate stated plainly.
