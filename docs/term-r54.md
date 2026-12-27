# Round54 terminal/machines/usage — Usage Profile

Lane `feat/term-r54` off origin/main `ed716f2`
(r53 merged, 96.4069/96.0898 vs koko `7d6028d`,
stale vs `a29d4c6`). Judge: koko `a29d4c6`
(re-verified `gh api` main at lane start), delta
`7d6028d..a29d4c6` = 832 commits, read as text.

## Audit (lane delta, biggest first)

- **Usage Profile (picked)**: `37015bfb` show what
  you work on most + tokens by day —
  `usage/profile.ts` (127) + `UsageProfile.tsx`
  (104) + UsagePage mount. Whole new visible
  section, no new RPC (three `usage.summary`
  reads), no substrate. Biggest complete slice.
- Usage pricing `7e3c0b46`: one-hour cache writes +
  fast tier recorded daemon-side (bundled kokod
  carries it once pin moves); client delta is the
  UsagePage footnote sentences + `(fast)` model
  rows. Rune has no such footnote to amend; owed
  with the pin chase, named.
- Requests/dialogs: delta is overwhelmingly
  spoken-a11y modules (`approvalSpoken`,
  `deadlineSpoken`, `promptRequestSpoken`,
  `heldMessageSpoken`, `permissionSpoken`, …,
  ~20 files) plus busy-lock guards. Real but
  speech-only; owed as a spoken sweep, not mixed
  into this slice.
- Terminal: `f91b06ca` perf (scroll trim, decode),
  `229ae7e1` scrollback-search counter spoken,
  daemon `4d9cd047` never store secret-like
  command text (kokod-side). No visible surface.
- Machines: picker announcer mount fixes, Add a
  machine / machine picker / Updates spoken,
  `a5dfc3c3` queue remote new chat when machine
  drops mid-create (composer lane). Speech-only
  here.
- Dialogs: `CloneProject.tsx` (117, projects
  lane), CrashOffer/MergeBranch spoken.

## Landed

- Model (`src/features.rs`, v1 `profile.ts`):
  `most_worked` (by turns, tie = smaller key),
  `usage_highlights` (Most-worked project / Top
  agent / Top model, `Unknown project` /
  `Default model` / `Unknown model`, share of
  turns), `token_calendar` (day_hour folded to
  local days, Monday-first columns, future days
  empty, undated turns apart), `day_level` 0–4
  sqrt scale, `day_unknown`, `day_summary`,
  `calendar_caption`. Unknown never paints as 0.
- Wire: `Call::UsageProfile` — `usage.summary
  {group_by: project|model, since?, pooled,
  split_by_provider, api_equivalent}` for the
  period + `{group_by: day_hour, since: local
  Monday 25 weeks back, utc_offset_minutes}` for
  the calendar, dispatched with the page fetch
  (period change / Refresh re-asks; provider
  filter recombines client-side, as v1). Top
  agent recombines model rows by provider,
  unnamed as `unknown` (v1).
- Paint (`src/main.rs` `usage_profile_view`,
  between breakdown table and Active hours as
  v1): highlight tiles (min 160, radius 10,
  11/14/11 labels), Tokens by day header +
  caption, 26×7 calendar of 11px cells gap 2
  with Mon/Wed/Fri gutter, shared `GREENS`
  (hoisted `usage_greens`, Active hours reuses),
  hover border + footer summary line, outlined
  unknown days, Fewer/More legend, skeleton and
  `Could not load daily usage…` failure states
  (tiles hide on failure, as v1).
- Test `usage_profile_highlights_and_calendar`
  mirrors v1 `profile.test.ts`: turns-not-tokens
  winner, unknown names + shares, hour folding,
  future marking, levels, summaries, caption,
  RPC shapes.

## Owed / deviations

- Hover summary is the footer line (v1 same);
  entry motion owed as elsewhere on the page.
- Spoken sweep for requests/dialogs/machines/
  terminal-sheet/usage-dialogs (delta above),
  pricing footnote + `(fast)` rows with pin
  chase, CloneProject (projects lane).
- Parity vs `a29d4c6` refs not re-measured this
  lane (refs still `7d6028d`); no % claimed.
