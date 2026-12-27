# Round53 usage/toasts/accounts — Active hours heatmap

Lane `feat/usage-r53` off origin/main `4ac3d56`
(r52 merged, 96.4069/96.0898 vs koko `7d6028d`).
Judge: koko `7d6028d` = pin, v1 read as text
(`usage/ActiveHours.tsx`, `usage/activeHours.ts`,
`usage/UsagePage.tsx`, `usage/planValue.ts`,
`shell/toasts.tsx` audit via docs/usage-r52.md).

## Audit (candidates, verified against src)

- Usage chart + provider filter: landed r42.
  Send test notification: real OS post landed
  (`notify::post_test`). OS notification while
  unfocused: landed (`src/notify.rs`).
- Still owed whole: plan-value section/dialog,
  ActiveHours heatmap, rail hover UsageCard, toast
  motion/hover-pause/collapsed/actions, account
  sheet default switch + flash (acct-r52 audit).
- Picked ActiveHours: biggest complete bounded
  slice — own RPC read, week navigation, provider
  filter reuse, no dialog/prefs substrate needed.
  Plan-value needs preference persistence + legacy
  migration; toast actions need a repo-wide notice
  model change; account default needs summary
  account resolution. All three stay owed, named.
- Also updated `~/workspace/koko-rune-behaviors-left.md`
  (outside repo) from the r36 audit to r52 state:
  r49–r52 landed excluded, stale lines corrected
  (OS notifications, account rows, palette order),
  remaining grouped §§1–10.

## Landed

- Model (`src/features.rs`, v1 `activeHours.ts`):
  `local_week_start` (Mon of reader's week via Rune
  `LocalTime`, offset seam for pinned tests),
  `usage_hours_since` (local Monday midnight of the
  cached window, DST offset re-read), `hour_grid`
  (Mon–Sun × 24 cells, unknown-turns apart, busiest
  hour earliest-on-tie), `hour_cell_level`
  (0.18 + 0.82·√ratio, unknown = no fill),
  `hour_cell_summary` (v1 words incl. usage-unknown).
- Read: `Call::UsageHours` =
  `usage.summary {group_by: day_hour, pooled,
  split_by_provider, api_equivalent, since,
  utc_offset_minutes}` (v1 ActiveHours call).
  Poll asks once per cached-window `since` when the
  Usage tab has breakdown rows; week nav past the
  cache expands it +3 weeks (v1 `move`), Refresh
  re-asks (v1 revision). Settle keeps the last grid
  on failure and names it (v1 failed states).
- Paint (`usage_hours_view`, under the breakdown as
  v1 sections order): "Active hours" + "Busiest
  around HH:00 · Local time", prev/next week buttons
  (next disabled at current week), range label,
  7×16px rows with v1 GREENS palettes (light/dark),
  level = ceil(level·4), unmeasured outline, hover
  border, 00/06/12/18 axis, Fewer/More legend,
  unknown-hour note, skeleton 124px while loading,
  "Could not load hourly usage…" on first failure.
  Provider filter combines rows locally (v1
  `combine(rows, provider)`), no refetch.

## Deviations / still owed

- Hover detail paints as a line under the header
  with v1 HourTip figures, not the floating popover
  (no anchored tooltip substrate in this surface).
- Week-slide entry motion owed (v1 paintTransform,
  reduced-motion gated); range label is en-US
  formatRange shape, not locale Intl.
- Plan-value, rail UsageCard, toast
  motion/hover-pause/actions, account default
  switch/flash: still owed (audit above).
- Seeded scenes: usage summary is live-only, hours
  section paints only with breakdown rows; no v1
  ref PNG for this surface, no Δ8 claimed.
- Not release-ready: unsigned, no device test.
