# Pulls r77: timelinePages restore + save

Base `21914ef`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/timeline/Timeline.tsx`
(`restorePages` from `readView(viewKey).timelinePages`;
save effect `page > readView(viewKey).timelinePages`),
`timeline/useTimeline.ts` (`wantedPages` clamp,
`restoring` while page < wanted + hasMore + under
`TIMELINE_LIMIT`, stops on error, cursor page chain),
`viewState.ts` (`timelinePages` clamp 1..300).
Prior slice: docs/pulls-r76.md; its owed list named
viewState timelinePages restore.

## Audit

r76 normalized and round-tripped `timelinePages` but
never read or wrote it: reopening a PR whose timeline
had been paged deep restarted at page 1, and paging
deep again saved nothing, so the reading extent was
lost every close. v1 rebuilds the saved extent page
by page on open and saves any deeper extent reached.

## Landed

- `src/dock.rs`: `pr_timeline_pages_wanted` restored
  per PR in `restore_pr_view` (normalized clamp
  1..300, default 1, reset on close/context switch,
  never inherited by another PR). On a timeline settle
  for the open PR: an extent past the saved one saves
  through `save_pr_view_field` (never shrinks, v1 save
  effect), and while the held page is short of the
  wanted extent the next cursor page queues itself
  via `queue_pr_timeline_more` — so `has_more` end
  and the held-events cap stop it, and the error arm
  queues nothing until Retry resumes at the cursor,
  after which the rebuild continues. Manual Load more
  past the wanted extent still works and saves.
  Test `pr_timeline_pages_restore_save_and_stop_on_error`
  (3-page rebuild, stop at wanted, manual 4th page
  saves, reopen wants 4, error stops + Retry resumes,
  per-PR isolation).

Named deviations: same as r76 (bare thread id in the
view key, immediate save not v1's 400ms debounce);
section/file/query/lines/scroll still round-trip
unpainted; no 30s remembered-timeline cache (v1
`useTimeline` `remembered`) — reopen always refetches
from page 1 up to the wanted extent.

## Verification

`rustfmt --edition 2024 src/dock.rs` applied, then
`--check` clean; `ohmyrust audit`: 0 errors, 198
pre-existing warnings. Targeted `CARGO_BUILD_JOBS=2
cargo test --bin koko-rune
pr_timeline_pages_restore_save_and_stop_on_error`
timed out at 540s still compiling dependencies on
the shared box (no errors in the log) — no local
pass claimed; branch CI run 53086143060 queued at
push gates clippy/test. Parity vs `4dcaca7` refs
not measured in this lane (no visual change: same
timeline, restored extent).

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, rename (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; inline
  Send-to-agent checkbox and avatars; check
  Fix-with-agent / open-in-Koko / Actions link (r74);
  viewState section/scroll restore with the surfaces
  that paint them; remembered-timeline cache (above).

Not release-ready: unsigned, no device test.
