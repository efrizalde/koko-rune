# Pulls r95: PR Guide tab (delta P1.3)

Base `9818a8a`, judge koko `2f5f43a` v0.5.9 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/guide/Guide.tsx`,
`.../guide/guideModel.ts` + `guideModel.test.ts`,
`.../PrDetail.tsx` (tab row, `go`, `guideFile`),
`.../viewState.ts` (`PrSection`), and
`docs/v1-11d3987-delta.md` P1.3. Prior slice:
docs/pulls-r93.md; its owed list named the Guide tab.

## Audit

Rune had the `github.pr.guide.get` contract parsed
(`src/protocol.rs`, storage slice) but no surface:
the dock detail stacked Summary over Timeline with
no section tabs, so a stored guide never painted
and the saved view's `section` never restored.
v1 tabs are Summary / Guide / Changes / Timeline;
Guide reads the guide once per head
(`current_head_sha` always sent, `repo` only when
named), paints summary, the stale-head warning
naming both 8-char heads, numbered story steps
with Look closely marks and mono path anchors that
open the file in Changes, then Mechanical changes.
Empty is "No guide for this pull request yet." with
no write action; a failed read is "The guide could
not be read. …" with Retry.

## Landed

- `src/protocol.rs`: `guide_groups`,
  `guide_step_anchor`, `guide_step_label`,
  `guide_stale_line` (v1 `guideModel.ts`), tested
  against the v1 fixture.
- `src/dock_rpc.rs` / `src/daemon.rs`:
  `DockFetch::PullGuide` / `DockData::PullGuide`
  over `github.pr.guide.get` (params via
  `pr_guide_get_params`, answer via
  `parse_pr_guide`; no guide is a result).
- `src/dock.rs`: `PrSection` tab row in the live
  detail pane; section + guide file restore/save
  through `pulls.views` (`guide` joins the section
  words); Summary and Timeline paint under their
  tabs; Guide reads once per head while shown
  (restored Guide tab included, moved head
  re-reads, Retry is the one same-head re-read,
  stale-head answers drop), paints loading / empty
  / error+Retry / stale warning / story +
  mechanical steps; a step press saves its file
  and opens Changes on it, another tab drops it.

Named deviations: rows sit in the single dock
column (as r86-r93), not v1's 680px reading column;
loading is the dock text line, not v1's skeleton;
the tab row is dock buttons, not the kit Tabs
underline, and carries no Changes +/− or Timeline
count extras; Changes paints the guide file, the
changed-file count and +/− only — the per-file
diff list is still owed, nothing stands in for it.

## Verification

Pending at first push; updated after targeted gates.

## Owed still

- Changes per-file diff list (`initialFile` scroll
  included), verdict card / merge-review-close
  actions, issue comment box, avatar picture arm,
  viewState scroll restore, row hover cards.

Not release-ready: unsigned, no device test.
