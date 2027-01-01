# Pulls r75: timeline relative times

Base `a86dc7e`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/timeline/Timeline.tsx` +
`timeline/model.ts` (`timelineItems` push stamp),
`apps/gpuix/src/shared/lib/format.ts` (`relativeTime`),
`packages/koko-client/src/types.ts`
(`PrTimelineEvent.created_at`). Prior slice:
docs/pulls-r74.md; its owed list named relative times
(r73 notes).

## Audit

Every v1 timeline row paints `relativeTime(when)`
right-aligned in tertiary ink: the synthesized opening
row (detail `created_at`), each event, and each push
(first commit's stamp). Rune dropped `created_at` at
parse for events and never carried it on the opening
row, so no row showed when anything happened. The
existing compact `relative_time` (notes/sessions) is a
different function — floored, with mo/y arms — and is
not v1's timeline format.

## Landed

- `src/dock_rpc.rs`: `TimelineEvent.created_at` parsed;
  `opened_event` carries the detail's stamp;
  `pr_relative_time` ports v1 `relativeTime` exactly
  (half-up rounding at each step, `now` under 45s and
  for future stamps, m/h/d/w, `Dec 9` date once rounded
  weeks reach five, empty when unparsable); shared
  `iso_secs` extracted under both relative-time fns.
  Tests extended in
  `pr_timeline_parse_merge_and_headlines` (parse +
  rounding boundaries) and the opening-row assert in
  `pr_detail_parse_and_issues_paging`.
- `src/dock.rs`: `timeline_headline` paints author +
  verb left and the relative time right (12px,
  `dim(0.62)`) for the opening row, pushes (first
  commit's stamp, v1 `timelineItems`), and events;
  merged-purple headline ink unchanged.

Named deviations: the date arm reads the UTC civil
date, not v1's local-timezone `toLocaleDateString`
(same stance as `commit_date`); no avatars or
Send-to-agent checkbox beside the time (r73 notes);
headline stays one dock text row, not v1's dot/avatar
card.

## Verification

`cargo fmt` applied (only touched files changed);
`ohmyrust audit`: 0 errors, 195 pre-existing warnings.
No local compile claimed (no target cache in this
worktree; prior lanes timed out compiling dependencies
on the shared box) — branch CI run 53079495506 queued
at push gates clippy/test. Parity vs `4dcaca7` refs
not measured in this lane.

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, rename (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; per-PR
  viewState persistence (filter + inline toggle);
  inline Send-to-agent checkbox and avatars; check
  Fix-with-agent / open-in-Koko / Actions link (r74).

Not release-ready: unsigned, no device test.
