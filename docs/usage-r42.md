# Usage lane r42 — activity chart + provider filter

Base `4f67de0` (origin/main), v1 judge `efrizalde/koko`
`6b5042c` (v0.5.0). Audit source: behaviors-left audit
2026-12-26 §12 — "Usage page: no activity chart, no
plan-value dialog, no provider filter; … no toast
surface generally …; No timezone database: … usage
reset line, transcript clock all UTC/as-is".

Re-verified at `4f67de0`: the Usage tab painted a
six-stat strip (Cost/Turns/Tokens/Input/Output/Cached)
over the breakdown table — no chart, no metric switch,
no provider filter, split-by-provider rows uncombined
in the table. `UsageRow` dropped `provider`,
`unmeasured_turns`, and `partial_turns`, so unknown
cost painted as $0. Default period was 30 days; v1
defaults to 7. `since` was a rolling `now - days` for
every period; v1 `rangeStart` starts 7/30 at the UTC
day boundary. Picked the chart over plan-value (needs
the limits plan names + price store dialog), toast
actions (repo-wide surface, other lanes' notices), and
local-time conversion (`rune::LocalTime` exists and
pals/pull-follow already use it; transcript clock /
reset line are a separate small slice).

## v1 record (6b5042c, read via `gh api`)

- `apps/gpuix/src/usage/UsagePage.tsx`: default period
  `'7'`, metric `'cost'`, provider `''`. Two
  `usage.summary` calls with `{since: rangeStart,
  pooled, split_by_provider, api_equivalent}` — table
  `group_by` the selected group, timeline `day_hour`
  for 24h, `day` otherwise (the day group reuses the
  summary). Providers = `combine(rows, '', provider)`
  sorted by metric amount; selecting one filters
  total, rows, and chart. Rows `combine`d by key,
  sorted amount desc (day: key desc).
- `activity.ts`: `amount` (cost / input+cache-write+
  output / turns), `missing` (unknown cost/tokens
  paints "—"), `rangeStart` (24h rolling; 7/30 UTC
  day boundary `days-1` back), `combine`, and
  `activity` buckets — 25 hourly, 7/30 daily, calendar
  months coarsened to ≤30 buckets all-time, all UTC;
  `unknown` turns excluded and counted; per-provider
  parts, missing providers, incomplete flag.
- `ActivityChart.tsx`: left 288px stats (36px headline,
  turns/tokens + cost note, unmeasured/partial
  warnings, clickable provider rows with colour dot,
  mark, share %, detail; Input/Output/Cache-read split
  under 3 providers), right plot with grain title
  (Hourly/Daily/Monthly/Every N months), Cost/Tokens/
  Turns segmented, 5 axis ticks from the `ceiling`
  ladder, per-provider monotone curves in stable
  dark/light colours, first/mid/last axis labels,
  "UTC · First and last hours are partial" and
  unknown-turns footnotes.

## Landed (feat/usage-r42)

- `UsageRow` parses `provider`, `unmeasured_turns`,
  `partial_turns`. Pure ports in `features.rs`:
  `usage_amount`, `usage_missing`, `usage_since`
  (v1 `rangeStart`), `combine_usage`, `activity_buckets`,
  `usage_ceiling`, `provider_color` (v1 colour pairs).
  Default period 7 days.
- `Call::Usage` gains `timeline`; the tick issues the
  v1 second call (`day_hour`/`day`, skipped when the
  day group already is the timeline) and stamps
  `usage_now` for bucket edges. Timeline settle fills
  only the chart series; summary settle owns
  loading/error, so the table never relabels.
- Usage tab paints `usage_chart` in place of the stat
  strip: headline/note/warnings, provider rows that
  toggle the filter (total, chart, and breakdown all
  follow), metric segmented, axis ticks/labels,
  footnotes. Rune has no SVG path element, so v1's
  curves paint as stacked columns — segment heights
  are the same per-provider amounts against the same
  ceiling; hover curve/tooltip and draw-in motion are
  not ported (bucket a11y label carries the v1 tooltip
  text). Breakdown rows are now combined by key,
  provider-filtered, and sorted as v1.
- Test `activity_buckets_match_v1`: rangeStart edges,
  daily/hourly/monthly buckets, unknown exclusion,
  provider filter, ceiling, combine.

## Still owed (§12 remainder)

Plan-value section/dialog, ActiveHours heatmap,
provider menu in the toolbar (chart rows toggle
instead), curve hover/tooltip + motion, rail-ring
UsageCard hover, Limits entry motion, toast surface
with Undo/Open actions, agent-toast rootOf/close/
hover-pause, OS notifications, and local-time
conversion for transcript clock / usage reset line /
snooze presets (substrate exists: `rune::LocalTime`).
