# Usage page layout — r60 lane 2 (pin 52d4680)

## v1 recorded (52d4680, `apps/gpuix/src/usage/`)

`UsagePage.tsx` is one `virtual-list` (`usage-scroll`)
of sections, each centered at maxWidth 960, px 40,
pt 28 (toolbar 26), last pb 64:

1. toolbar (period/provider menus left; Prices,
   Refresh, Usage/Limits segmented right)
2. ActivityChart
3. unreadable line (when present)
4. Breakdown: heading + group segmented, column
   labels (group name / Day (UTC), then Turns..Cost
   right-aligned), hairline rows (py 13, name 32%
   with metric share bar, values 11%, cost 13%)
5. footnote (tokens/cost semantics + cache saved)
6. Most active (`UsageProfile.tsx`): heading +
   total turns, hairline three-column strip — title
   + share %, winner (provider mark for Top agent),
   2px share bar; empty/failed/skeleton states.
   No calendar here anymore.
7. Activity (`ActiveHours.tsx`, unified): heading +
   subtitle, week nav (By hour) or token caption
   (By day), By hour/By day segmented
   (`usage-activity-view`, persisted
   `usage.activity-view`, default By hour). By day
   is the daily token calendar (width-adaptive
   weeks, up to 52), Less/More legend, Unmeasured
   day outline.
8. PlanValue (gated as before)

Profile/hours/plan mount only when breakdown rows
exist. The profile sits below chart + breakdown —
below the fold at 1280x820 (refs-v052 capture
scrolls to it).

## Ported

- `usage_view`: single section scroll
  (`usage-scroll`, max-w 960 centered, pt 26,
  pb 64, gap 28); breakdown table no longer
  scrolls/shrinks internally, so Most active /
  Activity / plan flow below instead of squeezing
  into one viewport. Group segmented moved from
  above the chart into the Breakdown heading;
  rows are v1 hairline rows with share bars and
  right-aligned values; v1 footnote added.
- `usage_profile_view`: Most active hairline strip
  (share %, total turns, provider mark, share bar
  in provider/project/model ink), v1 empty/failed
  copy. Calendar removed from the profile.
- `usage_hours_view`: unified Activity header with
  By hour/By day segmented; By day renders the
  calendar (`usage_calendar_view`, existing
  `day_hour` profile rows, hover + Unmeasured day
  + Less/More). Legend "Fewer tokens" -> "Less".
- `features::UsageHighlight` gains `share`,
  `total_turns`, `winner_key` (v1 Highlight);
  `usage_activity_days` state (default By hour).
- Seeded `usage-profile` scene: same data, By day
  preselected so the calendar paints in its new
  home; scene still opens chart + breakdown first.

Data wiring unchanged: same `usage.summary`
breakdowns, profile project/model rows, profile
`day_hour` rows, hours snapshot.

## Owed tail

- Toolbar still title + period buttons; v1 period/
  provider menus not ported here.
- Calendar fixed 26 weeks; v1 width-adaptive
  `calendarWeeks` up to 52 + month labels owed.
- `usage.activity-view` persistence owed (state
  only, resets to By hour per run).
- Empty state: v1 paints chart with empty message;
  Rune still a label. Breakdown name column is
  flexible, not v1 32%; values fixed 76px, not
  11%/13%.
- Seeded snap opens at top (chart first) while the
  v052 ref frame is scrolled to Most active;
  seeded scroll offset owed before parity compare.
- Not release-ready; no device test.
