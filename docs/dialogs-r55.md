# Round 55 onboarding/dialogs/usage/toasts: startup recovery

Lane `feat/dialogs-r55` off `origin/main` `e59b61c`
(r54 merged, 96.4077/96.0904 vs `a29d4c6`). Judge:
koko `a29d4c6` re-verified latest main (ls-remote),
v1 read as text via `gh api`, not run.

## Audit (startup gate, export/fork/report/crash,
## usage chart, toast surface/OS notifications)

- Startup gate: onboarding gate + connecting/
  unavailable/reconnect shield landed earlier. The
  a29d4c6 delta's new surface is startup recovery
  (#343): `shell/startupRecovery.ts` +
  `Connection.tsx` `StartupFailed`. In rune a failed
  bundled-kokod `ensure()` only `eprintln!`d — the
  reason was lost and the generic unavailable surface
  painted (its comment claimed it named the data dir;
  it did not). Biggest bounded complete remainder.
- Export: dialog + entries + spoken landed
  (r46/r50, exportThreadSpoken wired); streaming +
  problem-row treatment still owed.
- Fork/move: still absent whole, federation-sized
  (`fork/ForkSheet.tsx`); not bounded for one lane.
- Report/crash: sheet + offer landed r51, outside-
  press r52; the crash offer had no spoken announcer
  (v1 `crashOfferSpoken.ts`, a29d4c6 delta) — landed
  here with the startup slice.
- Usage chart: chart + provider filter r42, Active
  hours r53, Profile tiles/calendar r54; plan-value
  section/dialog + rail hover UsageCard still owed.
- Toasts/OS: agent toasts + OS posts + terminal
  notices landed; motion/hover-pause/collapsed-stack
  still owed. CloneProject dialog + update-surface
  host + onboarding probes/import polling still owed
  (other lanes / daemon seams).

Picked slice: **startup recovery end to end** +
crash-offer announcer.

## Landed

- `src/startup_recovery.rs`: v1 `startupRecovery.ts`
  port — `desktop-last-started.json` in this app's
  own root (never v1's), written only on version
  change (0600 on unix), torn file = no record;
  `Failure` capture (version/error/at/last-started),
  older-started rule (strictly older only),
  `startupDiagnostics` byte-for-byte (ISO-8601 UTC
  from ms, platform in v1 `process` words), current-
  failure store with poll pickup, retry-guard hold.
- Launch: local `ensure()` success records the
  last-started version (remote override does not —
  no local service started); failure captures the
  `Failure` instead of only logging it.
- Card (v1 `StartupFailed`, 480/radius-12, over the
  connecting/unavailable surface until connected):
  logo, "Koko {version} couldn't start", v1 internal-
  problem body, "Koko {older} started on this
  computer." when an older version is recorded, Show/
  Hide details with the raw ensure error, Quit /
  Copy diagnostics (real clipboard, Copied state) /
  Try again. Try again re-runs `ensure()` off-thread
  (busy label, disabled), success clears the card and
  cuts the client backoff, failure refreshes the
  error in place. Card speaks as one status line.
- Crash offer: painted title/body now share
  `CRASH_OFFER_TITLE/BODY` with the new
  `crash-offer-announcer` live region (v1
  `crashOfferSpoken`: title + offer + choices once,
  draft never speaks).
- Seeded `startup-failed{,-dark}` scenes (dark opens
  details) + CI snaps. No v1 ref frame, no parity
  number claimed; seeded parity scenes unchanged
  (no failure seeded there).

## Deviations / still owed (honest)

- No Update / Get-older buttons: this app has no
  updater and no release page of its own, and v1's
  release page would download v1 (a different app).
  Both land with the update-surface host; the older
  line paints without the download offer.
- A daemon spawned by Try again is held in a static
  guard, not dropped on window close; the next launch
  reuses the healthy daemon on our data dir (the
  existing Reused path). Quit on the card exits the
  process; the failed ensure already killed its child,
  so no guard cleanup is skipped.
- Settings-rejection recovery card (v1 #84) still
  owed; export streaming/problem-row, fork/move,
  plan-value, rail UsageCard, toast motion/hover-
  pause, CloneProject, update host: audit above.
- Not release-ready: unsigned, no Grope device test.
