# r60 refs-v052 finish — 12 frames landed

Lane `feat/r60-refsv052` off `origin/main` `b0cec00`,
pin koko `52d4680` (v0.5.3).

## Root cause (run 52406709283)

Light projects-worktrees / queued-tray /
composer-skill-insert / usage-profile captured, then
Settings/Storage painted "Something went wrong in this
page". `seed_v052::storage_stats` was still the
`a29d4c6` shape: at `52d4680` `StorageStats.reclaim`
is required and v1 `reclaimView`
(`apps/gpuix/src/settings/Storage.tsx`) reads
`reclaim.state` unguarded, so the absent field threw
into the error boundary. `storage.worktrees` shape was
already correct; `terminals.history.list`'s generic
`{items: []}` is nullish-handled in v1
`CommandHistory`, not the crash.

Fix: `reclaim: {state: "idle"}` in the seed, mirroring
the Rune scene's `Reclaim::Idle`, plus a shape test.
Usage-profile capture also scrolls past mount so
"Most active" tiles sit inside the frame instead of
at the bottom edge (backing off if the virtual list
unmounts the section).

## Capture

`refs-v052` dispatched on this branch: run
52413844687, green first try, light + dark +
startup-failed. Artifact `v052-refs-52d4680`
eye-checked frame by frame and landed under
`parity/v052/reference-52d4680/` (12 PNGs +
`manifest.json` from `xtask manifest-v052`).

Notes for whoever restates parity over 48 + 12:

- `projects-worktrees` and `queued-tray` frames are
  byte-identical per theme: the fixture thread is
  already selected at launch, so one screen shows
  both the worktree-group sidebar and the queued
  tray. Honest capture, but the denominator counts
  that screen twice against two Rune scenes.
- Usage Activity calendar is near-empty: seed day
  rows end 2026-12-28 (Rune scene's pinned
  `usage_now`) and capture ran 2026-12-29, so only
  the Dec 28 cell paints in the Dec 28–Jan 3 view.
  Re-pin seed + Rune scene together if that gap
  matters for the compare.
- Startup-failed paints "Koko 0.5.3 couldn't start"
  from the real no-daemon launch, both themes.

Not release-ready: unsigned, no device test.
