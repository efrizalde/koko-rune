# Pulls r69: timeline filters and push collapsing

Base `17815aa`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin:
`apps/gpuix/src/pulls/timeline/{model.ts,Timeline.tsx}`.
Prior slice: docs/pulls-r68.md; owed list there named
timeline filters + commit collapsing.

## Audit

The dock timeline painted one row per event, no filters,
commits as `pushed a commit` plus a sha row each. v1
`timeline/model.ts` filters All / Comments / Reviews /
Commits (`matchesFilter`: force pushes ride Commits),
then collapses consecutive same-author commits into one
push (`timelineItems` = filter, then `collapseCommits`),
paints `pushed N commit(s)` with at most six commit rows
(`COMMITS_SHOWN`) and `and N more`, counts chips by
`filterCounts` (All = comments + reviews + commits;
force pushes count in neither), and names the empty
state per filter (`emptyText`).

## Landed

- `src/dock.rs` only (pulls sections): `TimelineFilter`
  held on the dock, reset to All on open/close/context
  reset; filter chips with held counts once anything
  has loaded; `timeline_items` / `timeline_filter_counts`
  ports of the v1 model; push rows with the six-row cap;
  per-filter empty text (`No comments in what has
  loaded so far.` while pages remain, else `No comments
  on this pull request.`). Test
  `timeline_filters_and_collapses_pushes`.

Named deviations: chip counts are held-only — the
detail's `timeline_counts` (which covers unloaded
events) is not in the `github.pr.detail` parse yet, so
counts grow as pages load where v1 shows the full
totals; no Inline-comments toggle, avatars, relative
times, or Send-to-agent selection (dock-sized, as
before); filter choice is not persisted per PR (v1
`viewState`).

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, checks folding/bar/glyphs and check links,
  head-copy button, rename (docs/pulls-r68.md list).
- `timeline_counts` in the detail parse for full chip
  counts; inline comment bodies (count only today).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring.

Not release-ready: unsigned, no device test.
