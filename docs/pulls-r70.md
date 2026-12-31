# Pulls r70: full timeline chip counts

Base `83b0844`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`packages/koko-client/src/types.ts` (`PrDetailResult`,
`PrTimelineCounts`), `apps/gpuix/src/pulls/timeline/
{model.ts,Timeline.tsx}` (`filterCounts`).
Prior slice: docs/pulls-r69.md; owed list there named
`timeline_counts` in the detail parse.

## Audit

r69 filter chips counted only held events, so counts
grew as timeline pages loaded. v1 `filterCounts(events,
counts)` prefers the detail's `timeline_counts`
(`{comments, reviews, commits}`, all three required by
`PrTimelineCounts`) because it covers events not loaded
yet, falling back to held counts only when absent.
`Timeline.tsx` shows chip counts when `timeline_counts`
exists or anything is loaded. All = comments + reviews
+ commits either way; force pushes count in neither.

## Landed

- `src/dock_rpc.rs`: `TimelineCounts` + `PrDetail.
  timeline_counts`; parse requires all three fields as
  unsigned counts — a partial shape reads as absent so
  chips fall back to held counts, never a half total.
  Test extended in `pr_detail_parse_and_issues_paging`
  (full shape parses, partial reads `None`).
- `src/dock.rs`: `timeline_filter_counts(events,
  totals)` ports the v1 preference order; chips paint
  counts when totals exist even before any event loads,
  else once events load (v1 `Timeline.tsx` condition).
  Test extended in `timeline_filters_and_collapses_
  pushes` (held `[5,1,1,3]`, totals `[25,9,2,14]` win).

Named deviations: chips still paint only once the
timeline page itself has settled (dock-sized, as
before), where v1 paints the segmented row while
loading; no Inline-comments toggle, avatars, relative
times, or Send-to-agent selection; filter choice not
persisted per PR (v1 `viewState`).

## Verification

`cargo fmt` applied (only touched files changed).
Targeted `cargo test` for the two tests above timed
out at 280s still compiling dependencies on the shared
box — no local pass claimed; branch CI run
53033410614 queued at push gates clippy/test.
Parity vs `4dcaca7` refs not measured in this lane.

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, checks folding/bar/glyphs and check links,
  head-copy button, rename (docs/pulls-r68.md list).
- Inline comment bodies (count only today); timeline
  chips while the first page loads.
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring.

Not release-ready: unsigned, no device test.
