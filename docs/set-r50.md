# Settings r50 — Storage live: reclaim progress + media poll

Lane `feat/settings-r50`, base `origin/main` `3e9c4c7`
(r49 merge). Judge: koko `7d6028d`, read as text via
`gh api` (`settings/Storage.tsx` `useStorageStats`,
koko-client `STORAGE_RECLAIM_PROGRESS_NOTIFICATION`).
Audit source: `docs/behaviors-r49.md` §3 (storage
`storage.reclaim.progress` subscription, media-rewrite
poll), re-verified against code at `3e9c4c7`: the
notification was dropped in `daemon::on_notification`
(no arm), so a running reclaim's meter never moved
and done/failed painted only on tab re-entry or the
start settle; the media-rewrite meter likewise froze
until re-entry. Basics audit of the rest of the lane
scope: appearance Light/Dark/System persists
(`appearance.json`) and takes effect, shortcut
recording/rebind registry is real (`keybindings.rs`),
settings switches patch the daemon document — the
storage live leg was the biggest owed basic.

## v1 record (7d6028d)

- `useStorageStats`: subscribes
  `storage.reclaim.progress`; params are a bare
  `StorageReclaimStatus`. Each push merges into the
  held stats (`current && { ...current, reclaim }`);
  a non-running state also refreshes `storage.stats`.
- While `media_rewrite.done` is false and the page is
  open, `storage.stats` re-reads every 4000ms; the
  interval dies when the rewrite finishes or the
  page unmounts.

## Ported

- `storage_rpc::RECLAIM_PROGRESS_NOTIFICATION`
  (`"storage.reclaim.progress"`); daemon
  `on_notification` parses params with the existing
  `Reclaim::parse` and posts
  `Event::StorageReclaimProgress`.
- `Settings::apply_reclaim_progress`: merges into
  held sizes (running meter moves live), terminal
  states queue one `storage.stats` re-read
  (deduped against an already-queued read; v1
  refreshes unconditionally, the dedupe only drops
  a twin of the same read). No sizes held: running
  merges nowhere, terminal still refreshes.
- Media-rewrite poll in `Settings::tick` (storage
  tab, open + connected): first sight of a moving
  rewrite arms +4s (tab entry already read, no
  double-read), then re-reads every 4s, deduped
  against a queued read; disarms when the rewrite
  completes or another tab shows.
- Seeded scenes untouched (no client, no pushes,
  tick gated on connected).
- Tests: `storage_stats_and_reclaim_fold_like_v1`
  extended (running merge/no refresh, terminal
  merge/one refresh, twin dedupe, no-sizes legs);
  new `storage_media_rewrite_polls_every_4s_while_moving`
  (arm, +4s cadence, done disarm, tab-leave disarm).

## Left (named, not hidden)

- Stepped-bytes animation plain (pre-existing).
- Remaining §3: cycle-on-press selects beyond
  General's two, popover outside-press/type-ahead,
  window-material OS translucency, icon-set artwork,
  composer-style paint effect, full ranked settings
  search, hardcoded reads, theme cross-fade/macOS
  appearance poll.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` clean; `ohmyrust audit --changed`:
  0 errors (8 pre-existing warnings in touched files).
- Local clippy/test starved under 12-lane contention
  (shared-target lock); CI run 52082098716 linux job
  green: fmt check, clippy `-D warnings`,
  `cargo test --workspace`, no-JS/Python, snap capture.
  First CI run caught one clippy
  `field_reassign_with_default` in the new poll test;
  fixed in the follow-up commit. Windows job still in
  progress at lane end.
