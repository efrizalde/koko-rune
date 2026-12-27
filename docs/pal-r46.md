# Palette/projects/requests r46: bell attention dot + filter

Lane `feat/pal-r46` off origin/main `09a1116`, v1 judge
`7d6028d` (`Sidebar.tsx` `NotificationBell` +
`packages/koko-client/src/threadAttention.ts` read as
text). Eye-check first: projects/transcript/picker refs
paint a yellow dot at the sidebar bell (ink x292-297
y61-66, `#f0b100` light / `rgba(255,223,32,.9)` dark)
that our snaps lacked entirely — the sidebar comment
still claimed the refs carry a bare bell, true at
6b5042c for scenes without a pending row, false wherever
the pending Approval fixture is seeded. Requests refs
paint a bare bell: their only claim would be the failed
Beta row, whose fakedaemon stamp (2026-12-09) is past
v1's four-hour failed-attention bound. Palette refs
carry the dot under the scrim.

## What landed

- `attention_rank` (main.rs) is v1 `attentionKind`
  whole: blocked (pending) > failed > done (unread);
  children, subagents, archived and settled never ask;
  snoozed claims nothing except blocked, which wakes;
  failed expires four hours after `updated_at`, an
  unreadable stamp keeps the claim. One rank now feeds
  the bell dot, the bell filter and palette
  next-attention (which also gains v1 `attentionItems`
  newest-`updated_at`-first within a rank).
- Bell: dot in v1 `KIND_DOT` inks (yellow/red/blue,
  dark alpha 0.9), glyph 17 -> 15 (v1 `glyph={15}`),
  press toggles the attention filter with the active
  tint, label `Show threads that need attention` /
  `Show all threads`. Filter narrows Projects and
  Activity together with the status filter (v1
  `buildRows` `shown` set); empty reads v1's
  `You're all caught up. No threads need attention.`
  with Show-all clearing both filters.
- Seed rows carry the fakedaemon stamp
  `2026-12-09T12:00:00Z` (equal everywhere, so palette
  order stays sidebar order; the Activity scene clears
  it except its three marker rows, snap unchanged).
  That is what makes the seed failure expired and the
  requests/sidebar bell bare like the refs, while the
  pending fixture paints yellow.
- Owed, named: right-click bell menu (dismiss-all,
  mention reminders) — no dismissal/mention state
  reaches the sidebar yet; below-fold attention pill.

## Measure (Δ8/255 whole-frame 1280x820 vs reference-7d6028d)

Seeded snaps from CI linux `snaps` artifact; baseline
is the r45 merged measure (CI 52024287422 snaps at
`45cafa5`), reproduced exactly before the change
(projects 95.76/95.48, palette 96.46/96.18, requests
96.66/96.42, transcript 95.81/95.54, picker
96.33/96.11 at 2dp).

Exact, light/dark, bad pixels past Δ8 in parentheses:

- projects 95.7573/95.4761 (44531/47483) ->
  **95.7628/95.4816** (44474/47425), +57/+58 px,
  surface 95.6222
- palette 96.4617/96.1779 (37138/40117) ->
  **96.4676/96.1834** (37076/40059), +62/+58 px,
  surface 96.3255
- requests 96.6648/96.4247 (35006/37526) ->
  **96.6672/96.4272** (34981/37500), +25/+26 px
  (glyph shrink only; bell stays bare like the ref),
  surface 96.5472
- transcript 95.8057/95.5356 (44023/46858) ->
  **95.8112/95.5412** (43966/46800), +57/+58 px,
  surface 95.6762
- picker 96.3300/96.1070 (38520/40861) ->
  **96.3355/96.1125** (38463/40803), +57/+58 px,
  surface 96.2240

Every measured frame positive; the dot ink bbox now
matches the ref exactly (x292-297 y61-66, 24 amber px
both). The same bell step rides every sidebar-bearing
snap (changed-pixel counts 87-138 vs the r45 CI snaps,
all in the bell box; pal-detail's larger diff is its
clock-seeded rows ageing between CI runs, not this
lane). First CI attempt landed the dot 6px high
(-7 px/frame, recorded, fixed in `67f5963`); a stale
next-attention test expecting the expired seed failure
to claim was corrected to v1's bound.

Gate: CI 52031584094 linux success at `67f5963`
(fmt + clippy `-D warnings` + test + snaps 107;
windows still building at measure). Local fmt clean,
ohmyrust audit 0 errors (6 pre-existing large-file /
clone-density warnings on the touched files); local
check/test not run, machine memory-starved with 12
lanes compiling, CI is the gate stated plainly. New
unit tests: attention expiry/snooze/archived/child
ranks, bell filter narrowing both views.

Residual on these surfaces stays text AA (transcript
paragraph line y325-332 is the single heaviest band,
glyph weight, geometry on ref; ±1px shift scans lose).
Not release-ready: unsigned, no device test.
