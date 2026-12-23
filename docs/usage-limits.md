# Usage Limits tab (round2 owed-features lane)

Highest-value live RPC from the owed list (file-icon
registry, Activity markers, and Tools sheets already
landed; Properties fold / edit menu / OS protocol /
pull-follow poller carry no single live RPC of this
weight). Recorded from v1 `62b5248` (bundled kokod pin):
`apps/gpuix/src/usage/{UsagePage,fillMode,accounts}.ts(x)`,
`apps/gpuix/src/nav/live.ts` (`askLimits`),
`apps/gpuix/src/shared/lib/providerUsage.ts`,
`packages/koko-client/src/{types,limitLabel,limitPace,
limitFill}.ts`. Nothing cloned; shapes in
`src/features.rs`, paint in `src/main.rs`
(`limits_view`/`limit_card`), wire in `src/daemon.rs`.

## What landed

- Usage|Limits segmented tabs on the usage page (v1
  TABS, Usage default). Each tab entry re-reads (v1
  effects); Refresh on Limits forces a re-read.
- Live `usage.limits {cached, all_accounts, pooled}`
  on entry, plus `refresh: true` on Refresh (v1
  askLimits + pooled refetch in one call), sequenced
  after `providers.accounts.list {}` for card titles
  (its failure ignored, v1: titles fall back to the
  account-key suffix, then "CLI account").
- `usage.limits.changed` re-asks pooled cached while
  the Limits tab is open (v1 effect). Transport loss
  settles connection-lost via `feature_in_flight`;
  RPC errors paint named with last cards kept (v1
  silently drops the pooled error — deviation, ours
  never fakes an empty read).
- Groups per provider kind (first-seen order): pooled
  account cards when present, else the global entry;
  windowless entries paint no card. Heading "Account
  limits" + "Updating…" while loading/refreshing, else
  "Updated {ago}". Machines row when pooled across
  >1 machine (live / last-seen stale).
- Cards (v1 LimitCard): title, Default tag (multi-card
  groups), plan (entry, else identity), per-window
  plain label (5h/Weekly/model-alone/machine-id scope/
  custom untouched), "38% used · 62% left" (or
  "Not read since reset"/"Unavailable"), 4px bar
  filling by remaining (default) or used via the
  "Limit bars fill by" segmented, warning/critical
  tones at 75/90% used, even-pace tick + label
  ("12% in reserve"/"Runs out in …"/"Limit reached",
  first 5% skipped), reset line (relative within a
  day; beyond that UTC-spelled date — v1 paints local
  time, no tz database here), reset-credit count,
  stale caption per reason (login_refresh/throttled
  with next-check UTC/unavailable/signed_out/
  from_last_run/network_edge), "Pooled · N machines"
  or "On {machine}".
- Quota sources section: empty copy, else per-source
  reading/error line with updated-ago.
- Empty state v1 copy ("No account limits yet…"),
  loading "Reading account limits…", offline named.

## Owed, honestly

- Tracked-providers menu (`usage.untracked_providers`
  settings write + exclusion fold), cross-account
  forecast section, pricing/quota-source dialogs
  (Manage button omitted, never dead; pooled + redeem
  dialogs landed round8, docs/usage-dialogs-r8.md),
  sign-in action on signed-out cards (caption
  paints), fill-mode + tab persistence across restarts
  (session state; v1 local prefs), provider marks on
  group/card headers, entry motion on bars.
- No v1 reference PNG for the Limits tab, so no Δ8 is
  claimed; judged by eye against the recorded v1
  layout. Seeded scenes unchanged.
