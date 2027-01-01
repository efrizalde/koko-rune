# Pulls r78: remembered-timeline cache (30s)

Base `86aba80`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/timeline/useTimeline.ts`
(`remembered` map: non-empty, non-loading, error-free
states only, `until = now + 30_000`, cap 8 oldest-first;
unexpired hit paints with no fetch; the same-object
guard means a hit extends neither expiry nor order;
restoring still rebuilds past a short hit).
Prior slice: docs/pulls-r77.md; its owed list named the
remembered-timeline cache.

## Audit

Reopening a PR always refetched timeline page 1 (and
rebuilt the r77 saved extent page by page), where v1
repaints the held extent instantly inside 30s.

## Landed

- `src/dock.rs`: `pr_timeline_remembered` on the dock
  (key, held `PrTimeline`, expiry; oldest first, cap
  8), surviving detail close and context switch like
  v1's module map. Every successful non-empty settle
  remembers (newest last, +30s); the error arm leaves
  the prior entry standing; empty timelines never
  enter. Opening a PR with an unexpired hit paints it
  `Ready` with no page-1 read (detail read still
  queues); a hit short of the wanted extent keeps
  rebuilding via the shared `pr_timeline_extent`
  (extracted from the settle arm: save-deeper +
  restore-more, used by both paths). A hit extends
  neither expiry nor LRU order. Test
  `pr_timeline_remembered_reopen_expiry_and_cap`
  (hit paints, short hit rebuilds, error keeps entry,
  expiry refetches, empty unheld, cap drops oldest).

Named deviations: cache key is project/repo/number —
Rune has no revision/head-sha/connection at open (the
detail read lands behind the timeline), so a head move
inside the 30s window reads remembered pages; same
r76/r77 deviations otherwise (bare thread id in the
view key, immediate save).

## Verification

`rustfmt --edition 2024 src/dock.rs` applied.
Targeted check and ohmyrust run after the first push;
results in the lane report. Branch CI gates
clippy/test. Parity vs `4dcaca7` refs not measured in
this lane (no visual change: same timeline, sooner).

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, rename (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; inline
  Send-to-agent checkbox and avatars; check
  Fix-with-agent / open-in-Koko / Actions link (r74);
  viewState section/scroll restore with the surfaces
  that paint them.

Not release-ready: unsigned, no device test.
