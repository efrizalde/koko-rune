# v1 delta `93f0ef2` -> `b135e4b` (v0.4.4)

Audited 2026-12-24 via GitHub compare API:
`93f0ef2566fe1a6571210f5c6392030e36190c8e` ->
`b135e4b84e31b5a1f0030b8368b61ef71d646384` (koko main,
merge PR #1726, 2026-12-24T12:49:03Z; landed during
this lane, after the 93f0ef2 captures, so the chase
moved before filing). 6 commits, 38 files, 2 PRs.
No daemon/wire/seed/version change — version stays
0.4.4; bundled kokod pin moves with the refs anyway.

- #1721 onboarding redesign (102ca0e, fe5fba9,
  e5eab03): setup flow rebuilt — Gargantua banner
  engine (`gargantuaEngine.ts` + `Gargantua.tsx`),
  Orbital Capture agents scene, scenes hero/agents/
  projects/style/connect (prefs -> style, titles
  "Agents & Tools" / "Projects & Workflow" /
  "Look & Feel" / "Connect", visited stepper),
  Connect scene, Style scene, StepFooter, setup
  glyphs (terminalLogin/tellAgents/autoUpdateClis),
  faster agent detection (cached providers first,
  2.2s slow-probe cap), Settings About "Setup Again"
  row restarting the flow (`restartOnboarding`),
  Gargantua banners replacing static release artwork
  in update surface + network intro (artwork jpgs
  deleted, packaging scripts drop them).
- #1726 mobile first-segment stall (f42ac35):
  shared client first-response watch — a standard/
  slow call with zero inbound frames for 10s probes
  at once instead of waiting for the heartbeat tick;
  any frame keeps the original timeout.

## Port split

This lane is pin/refs/re-measure plus the 93f0ef2
desktop delta (counts/late-report/shield, already
landed on the branch). The onboarding redesign is a
parallel port lane, same split as theme studio at
8b581ff: the seeded onboarding surface will drop
against the new refs and that drop is real and
reported per-surface in `docs/refs-b135e4b.md`, not
smoothed over. Owed with it: Gargantua/Orbital
engines, new scenes/stepper, About Setup Again row
+ settings search entry, update/network Gargantua
banners, detection timing. Client first-response
probe owed with the client-liveness slice (rune
daemon client heartbeats on a tick; no per-call
stall watch yet).
