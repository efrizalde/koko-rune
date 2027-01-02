# Usage profile r94 — seeded scene matches ref frame

Lane `feat/r94-usage-profile`, base `8decc2a`
(judge koko `4dcaca7` v0.5.8 = pin). Worst r93
frame: usage-profile 72.39 dark / 72.71 light vs
`parity/v052/reference-4dcaca7/`.

## Diagnosis (ref frame vs seeded scene)

The ref frame shows: breakdown note at top, Most
active, Activity on **By hour** (week Dec 28, 2026 –
Jan 3, 2027, "Busiest around 12:00", one lit cell
Dec 28 12:00), Subscription value **unset**
("Set plan cost" per agent, $173.04 / $112.56, no
combined multiple).

The seeded scene painted a different state on all
three counts, by seed choice rather than app paint:

- `usage_activity_days = true` seeded By day, so
  the 26-week calendar filled the Activity slot
  where the ref shows the week hour-grid; the
  hour-grid data (`usage_hours`) was never seeded.
- Hand-set `plan_costs` ($200/$20) painted the
  combined multiple the ref never shows.
- The reveal centered Most active in the viewport;
  the ref lands its head ~124pt below the viewport
  top with note above and Activity + Subscription
  value below, so centering pushed both down/off
  frame.

## Ported

Seed/reveal only, no app paint change
(`seed_usage_profile`, `take_usage_profile_reveal`
in `src/main.rs`):

- Activity stays on v1's By hour default;
  `usage_hours` seeded with `day_hour` rows
  mirroring the fakedaemon answer v1 was captured
  against (`xtask/src/seed_v052.rs` `day_rows`:
  local-noon rows, turns `2 + i % 5`). Calendar
  rows stay seeded, so By day still paints on
  toggle.
- No hand-set plan costs; Subscription value
  paints the ref's unset state. The combined
  multiple keeps its unit coverage.
- Reveal uses `scroll_key_to("usage-profile",
  124.0)` (retried 30 polls as before) instead of
  centering.

## Left (named, not hidden)

- Parity re-measure owed at land time; no new
  percentage claimed here. Segmented active-pill
  tint (ref: accent-tinted "By hour") still paints
  the port's neutral wash.
- Not release-ready: unsigned, no device test.
