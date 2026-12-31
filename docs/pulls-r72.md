# Pulls r72: timeline chips while loading

Base `ea26ffd`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/timeline/Timeline.tsx`.
Prior slice: docs/pulls-r71.md; owed list there named
timeline chips while the first page loads.

## Audit

The dock painted the All / Comments / Reviews /
Commits filter chips only inside the settled-timeline
branch, so while the first `github.pr.page` loaded (or
failed with nothing held) the Timeline section was a
bare loading line with no filter row. v1
`Timeline.tsx` paints the Segmented row unconditionally
above the loading / problem / entries area; each
option carries a count only when
`review.detail?.timeline_counts` exists or anything is
loaded (`...(timeline_counts || loaded.length ?
{count} : {})`), so chips are bare while loading
without totals and counted from the detail totals
alone before any event arrives.

## Landed

- `src/dock.rs` only (pulls sections):
  `timeline_chip_texts(events, totals)` ports the v1
  count condition over the existing
  `timeline_filter_counts`; the chip row now paints
  right under the Timeline heading, above the error
  line and the loading / entries match, reading held
  events when present and an empty slice otherwise.
  The settled branch keeps the opening row, items,
  empty text, and Load more unchanged. Test extended
  in `timeline_filters_and_collapses_pushes` (bare
  labels with neither source, totals-only counts
  `All 25 / Comments 9 / Reviews 2 / Commits 14`,
  held-only counts `All 5 / Comments 1 / Reviews 1 /
  Commits 3`).

Named deviations: no Inline-comments toggle (v1 paints
it beside the Segmented row), avatars, relative times,
or Send-to-agent selection; filter choice not
persisted per PR (v1 `viewState`); loading is a text
line, not v1 `PrLoading` skeleton rows.

## Verification

`cargo fmt` applied (only touched files changed);
`ohmyrust audit --changed`: PASS, 0 errors.
`CARGO_BUILD_JOBS=2 cargo clippy --tests` timed out
at 540s still checking dependencies on the shared box
(first attempt in a cold target dir also cut short) —
no local clippy/test pass claimed; branch CI run
53048491322 queued at push gates clippy/test. Parity
vs `4dcaca7` refs not measured in this lane.

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, checks folding/bar/glyphs and check links,
  head-copy button, rename (docs/pulls-r68.md list).
- Inline comment bodies (count only today) and the
  Inline-comments toggle beside the chips.
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring.

Not release-ready: unsigned, no device test.
