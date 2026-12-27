# Round52 usage/toasts/time — local-clock tail

Lane `feat/usage-r52` off origin/main `30853b7`. Judge:
koko main re-verified `7d6028d` (ls-remote HEAD =
refs/heads/main) at lane start; v1 files read as text
from a shallow clone at that exact commit
(`providerUsage.ts`, `koko-client/snooze.ts`,
`schedules/format.ts` + `proposalTiming.ts` +
`ScheduleEditor.tsx`, `shared/lib/format.ts`,
`shell/toasts.tsx`, `usage/UsagePage.tsx`).

## Audit (owed, verified against src)

- Usage: activity chart + provider filter landed
  (r42; buckets UTC, matching v1 `activity.ts`
  `timeZone: 'UTC'` formatters — correct as-is).
  Still owed whole: plan-value section/dialog
  (`usage/planValue.ts` + `PlanValue` in
  `UsagePage.tsx`, gated on rows + no provider filter
  + cost present), ActiveHours heatmap
  (`usage/ActiveHours.tsx` + `activeHours.ts`, local
  hour grid), rail hover UsageCard, draw-in/entry
  motion, forecast by-model sort approximation. No
  v1 ref PNG for Limits/dialogs/forecast.
- Toasts: agent toast stack paints (356px
  bottom-right, newest three, Open thread pill) and
  delivery rules landed r7. Still owed vs v1
  `shell/toasts.tsx` (556 lines): enter/exit/glide
  motion + reduced-motion fade, hover-pause timers,
  collapsed-stack expansion, action/secondary/cancel
  buttons repo-wide (Undo/Open; notice pill stands
  in), progress toasts, delegated-child `rootOf`,
  summoned-card waiting lines, `describeTurnFailure`,
  snooze-end reminder + archive-undo snooze restore,
  OS notification while unfocused (substrate).
- Time: behaviors-r48 §9 named one root cause — no
  tz database — across usage reset line, transcript
  clock, snooze 9am presets, find bounds/dates,
  schedule once/`fullWhen`. r51 closed find via
  Rune's pinned `LocalTime` (OS zone + DST, no new
  dep). The rest was still UTC/as-written at lane
  start; that tail is this slice.

## Slice: §9 local-clock tail

All conversions go through `rune::LocalTime`
(OS zone, DST included) with the r51 test seam:
inner `*_at` functions take the zone offset (fixed
or `offset_at` closure) so tests pin Tokyo / UTC-5 /
US DST instead of reading the host zone.

- Usage reset label (`src/features.rs`
  `limit_reset_label`, v1 `resetIn`/`resetLabel`):
  was "Resets Dec 30, 15:04, 2026 UTC" — wrong
  format and zone. Now v1's words on the reader's
  clock: relative under a day, "Resets Wed 3:04 PM"
  (local weekday + clock) inside six days, "Resets
  Dec 30" (local month + day) beyond. Harness
  `resets_text` trimmed, blank paints nothing (v1).
  en-US Intl shapes verified with node.
- Snooze presets (`src/rest.rs`, v1
  `morningAfter`/`snoozePresetLabel`): tomorrow /
  next week were 9am UTC; now 9am local wall-clock
  (offset iterated, DST-gap resolves to first
  instant at/past 9am as JS `Date`). Dialog label
  for a week-out choice names its local date:
  "Next week · Dec 29".
- Schedules (`src/settings.rs`): `full_when` paints
  the instant on the reader's clock ("Wed, Dec 23,
  6:00 PM" in Tokyo for a 09:00Z run) instead of the
  stamp as written. Once timing fields are v1
  `localParts` (local date + HH:MM), typed fields
  fold back through local wall-clock to a UTC
  instant (v1 `new Date(dateTtime)`; overflow rolls
  like JS — Feb 30 → Mar 2, 24:00 → next midnight;
  unreadable fields keep the old timing, v1's
  invalid guard), `timing_for` carries the once
  instant's local clock and starts once tomorrow at
  that local clock (v1 `timeOf`/`timingFor`).
- Transcript footer clock (`src/transcript.rs`, v1
  `clockTime`): live-folded turns paint the instant
  in the reader's zone instead of the stamp's UTC
  fields; unparseable paints empty. Seeded scene
  turns carry clock literals, so seeded snaps do
  not move; no Δ8 claimed.

## Still owed (named)

- Named-zone conversion: a schedule's `time_zone`
  (v1 `fullWhen(iso, timeZone)`, zoned once parts)
  needs a tz database Rune's `LocalTime` does not
  provide; OS-zone only here.
- Snooze wake words: v1 `wakeLabel` /
  `wakeCountdown` / composer snooze strip and the
  snooze-end reminder are absent (no wake label
  paints anywhere yet).
- Usage plan-value + ActiveHours + rail UsageCard,
  toast motion/hover-pause/actions (audit above).
- Not release-ready: unsigned, no device test.
