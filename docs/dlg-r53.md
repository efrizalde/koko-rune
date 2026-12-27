# Round 53 dialogs: NetworkIntro host

Lane `feat/dlg-r53` off `origin/main` `4ac3d56`;
v1 judge `7d6028d` re-verified latest koko main
(ls-remote + gh api; v0.5.1, pin = refs = bundled
kokod), read as text via `gh api` (not run).

## Audit (export/fork/report/crash, WhatsNew/banner,
theme, onboarding)

- Export thread dialog + entries landed r46/r50
  (streaming + problem-row treatment owed).
- Fork/fork-turn/move still absent, federation-sized
  (`fork/ForkSheet.tsx` over machine agents, provision
  plan, remote model catalog); not bounded for one
  lane.
- Report + crash landed r51; outside-press for every
  nav-Dialog host landed r52.
- WhatsNew overlay/banner/startup arm landed r41.
  Its named host remainder: update surface proper
  (`platform/update.ts` 940 lines + UpdateSurface,
  rail badge/announcement/details — no updater seam
  yet) and NetworkIntro. NetworkIntro existed only
  as an in-flow explainer card in Settings > Machines
  (copy + Turn on, no hero, no startup decision, no
  remembered answer, no on step).
- Theme: material persisted/read, OS translucency is
  substrate-owed; image backdrops paint dominant tint;
  theme fonts preserved not rendered; catalog contrast
  values are v1's own 0s (verified in `theme/catalog.ts`
  — no gap there).
- Onboarding: style picks persist/apply + composer
  flat/legacy/translucent paint landed r49; probes/
  install actions, import polling/cancel/ImportSummary
  still owed (daemon seams).

Picked slice: **NetworkIntro host end to end**
(`machines/NetworkIntro.tsx` 234 lines +
`machines/intro.ts` 99), the biggest bounded complete
remainder.

## Landed

- `src/network_intro.rs`: `introAction` decision
  (decided / no-network daemon / unknown / already-on
  records silently / onboarding waits / show),
  `network-intro.json` answer persistence beside the
  other device prefs (temp + rename, damaged file =
  not answered), 1200ms settle after connect +
  onboarding handoff, `KOKO_NETWORK_INTRO=1|on` forced
  once per run, Escape/scrim/X = "Not now" recorded
  only when self-opened, Settings "What is this?"
  reopens recording nothing (in-flow card deleted).
- Dialog: 560/radius-24 nav-Dialog host, Gargantua
  hero (176) with the machine-list card over it (self
  + Windows PC/Linux server examples on intro; joined
  members up to 3, or the "Looking for your other
  machines" spinner row, on the on step), four feature
  cards with composer-chip pills verbatim, Tailscale
  requirement row from the full `tailscaleNote`/
  `tailscaleGuide` port (issue > older-daemon detail
  sentence, Get Tailscale only when missing), Turn on
  queues the real `network.set_enabled` (busy dims,
  settle moves to the on step + records `on`, refusal
  names itself on the notice pill), on step copy
  (joined count / next-setup / Open Machines), Done
  when already enabled.
- Tailscale re-read while open (v1
  `useTailscaleSetup`: 6s until running, 30s after,
  paused on unavailable/failed/busy).
- Wire: `network.status` parse now carries the raw
  `tailscale` state (`installed`/`running`/`issue`/
  `detail`); rest folds it plus `statusFailed` /
  method-not-found `unavailable` (v1
  `refreshNetwork` catch), cleared on the next good
  status.
- Seeded `network-intro{,-dark}` scenes + CI snaps.
  No v1 ref frame, no parity number claimed; seeded
  parity scenes unchanged (dialog closed there).

## Still owed (honest)

- Rise/stagger motion, machine-setup runtime v1
  starts on enable (`setupRuntime.ts`), artwork
  radial scrim, focus return to opener.
- Fork/move/provision/folders/repositories/group
  dialogs; WhatsNew update-surface host depth;
  export streaming/problem-row; onboarding probes/
  install, import polling/cancel/ImportSummary;
  toast motion/hover-pause/actions; theme image
  backdrop paint + fonts rendered.

Not release-ready: unsigned, no Grope device test.
