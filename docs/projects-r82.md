# Round82 projects: worktrees scene re-seeded to the capture fixture

Lane `feat/r82-projects` off `2c0b3ae`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`parity/v052/reference-4dcaca7/projects-worktrees-{light,dark}-1280x820.png`
(r81: 92.79 light / 84.64 dark, worst v052 projects frame)
plus `apps/gpuix/src/sidebar/rows.tsx` (`WorktreeRow`) and
`worktreeGroups.ts` read as text via gh api. The 48-frame
projects surface (93.66) is at the glyph-AA floor per
`docs/parity-r81.md` — no geometry defect — so this lane
closes the worktrees frame instead.

## Gap fixed (v1 evidence at 4dcaca7)

The cluster paint already matches v1 `WorktreeRow` exactly
(28px, chevron 12 muted 0.65, fork 13 muted 0.58, label
muted 0.72, count only while shut; clusters after the
main-checkout rows, open by default). The scene seed did
not mirror the capture fixture (fakedaemon `v052` profile,
`xtask/src/seed.rs` + `seed_v052.rs::thread_worktree`):

- Alpha seeded only its 3 default rows; the ref carries
  the full list — Investigate (pinned), Approval fixture
  (Pending), Streaming fixture (running), Transcript
  parity fixture selected — with Add-retry + Fix (tid 2+1)
  in the `koko/retry-backoff` cluster below them.
- Beta's `koko/offline-queue` cluster was seeded folded;
  the ref paints it open under Crash, Turn + Offline
  (tid 4+5) inside, no count.
- The backdrop was the default state with `Fix` selected;
  the ref is the tail transcript (edited-files card,
  9:16 footer) over the fixture thread's three queued
  follow-ups, third paused — the same screen as the
  queued-tray ref, byte-identical per theme
  (`docs/refs-v052-r60.md`). The fixture thread itself is
  idle (tid 13), so no running glyph on its row.

`seed_projects_worktrees` (`src/main.rs` seed only, no
paint change) now composes `seed_transcript` Tail (full
Alpha, fixture selected), stamps the two clusters on the
same rows the fakedaemon stamps, seeds no fold, and seeds
the queued tray exactly as `seed_queued_tray` does minus
the running status. Live behaviour untouched: seeds only
run for `--scene projects-worktrees{,-dark}`.

Known approximation, unchanged and not this lane's file:
the tray paint still carries its summary header where v1's
queued-only tray is unlabelled (`ComposerTray.tsx`), which
also drags the queued-tray frame; composer lane's surface.

## Remaining

- Context-menu Settle row (`src/rest.rs`
  `sidebar_menu_rows`, shared surface) still offers Settle
  where the stamp is absent; Projects/Recents root-row
  mark dim 0.6 (`src/main.rs` thread rows, shared).
- Live run anchor for recent-activity ordering, child
  hold/Leave + visibility window, local children list,
  omitted counts, monitoring signal, manual-settled
  distinction, hover prefetch, Reveal fade,
  `threads.unread.set`, card-press split, child machine
  badge + stopped glyph.
- Settings>Projects remaining fields as recorded in
  `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `seeded_new_surfaces_paint` worktrees arm updated
(both clusters open, queued tray paints). Snap Δ8 vs
`reference-4dcaca7` and fmt/clippy/test results are
recorded in the lane return from CI snaps on this branch;
no parity % claimed here beyond that evidence.
