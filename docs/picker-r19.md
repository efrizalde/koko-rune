# Picker parity r19 — 2026-12-24

Worst measured surfaces outside the r19 dock /
settings-appearance / terminal lanes were find 95.185,
projects 95.245, transcript 95.390, picker 95.580
(mean 95.7056, `docs/report-r17-merge.md`). All numbers
here are Δ8 whole-frame 1280x820 vs the `8b581ff`
refs — **not** latest koko main (`04b022b` v0.4.5;
refs/pin chase is the separate `feat/refs-04b022b`
lane).

Find/projects/transcript frames are mostly the shared
sidebar+transcript frame; geometry there already sits
on the v1 baselines (prose ink rows identical) and the
residual is text-AA fringe. The picker popover region
(x670-1152, y50-455) measured 89.70 light / 89.38 dark
— the worst surface-specific region — with three
honest structural deltas vs the refs:

- Model descriptions truncated ~15px early (ink ended
  x~1025; refs run to x1038-1046, e.g. "Latest
  workhorse model for coding" fully visible). Desc
  column 198 -> 208 wide.
- Ctrl/digit caps sat 7px right of the refs with a
  uniform 8px row gap; digit cap shrank to 14px.
  Ref rhythm: Ctrl x1062-1089, digit x1093-1110
  (18px), star x1124. Now: kbd px 5 + min_w 18,
  spacers 4 / 13 instead of the uniform gap; caps
  land Ctrl x1060-1088, digit x1093-1110.
- Effort thumb was a flat #00876f disc; ref is a
  glossy teal globe (centre #2c9a8a, pale top-left
  highlight). Fill to #2c9a8a + white alpha highlight
  disc under the globe glyph.

Local seeded snaps (`--snap picker-open{,-dark}
--scale 1`, before = committed `parity/picker-open*`
exactly):

- light 95.69 -> 95.75 (popover region 89.70 -> 90.04)
- dark 95.47 -> 95.54 (popover region 89.38 -> 89.73)
- picker surface mean 95.580 -> 95.645 vs `8b581ff`

Eye-checked light side-by-side vs ref: description
truncation points now match, caps on the ref rhythm,
globe closer (still flatter than v1's rendered
globe). Noted, not faked: the seeded GPT-6-Astra
description text differs from the ref's visible
"Frontier intelligence for the most d…" — full v1
catalog text unknown, seed left alone.

ohmyrust: 2 pre-existing SILENT_ERROR_DROP errors on
base `d7c3d4e`, unchanged by this diff (changed-file
audit 0 errors). Unsigned, Grope device test zero —
not release-ready.
