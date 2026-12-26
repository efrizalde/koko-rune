# Onboarding/settings r40 (vs koko `6b5042c`)

Base `origin/main` `885522e`, branch `feat/onbset-r40`.
Judge: v1 `efrizalde/koko` `6b5042c` (v0.5.0), refs
`parity/r4/reference-6b5042c/` (settings-agents was
92.6400 at the r39 measure: light 96.62 / dark 88.66,
the worst frame in the set).

## Settings-agents 0.5 redesign: Cursor behind Grok

Eye-check of the r39 snap vs the ref: ours painted
eight installed rows, the ref seven. v1 0.5 turned
Cursor into Grok Build (`unifiedProviders.ts`
`selectableProviders`, wired in `settings/primary.tsx`
with an `acp` filter): Cursor's own entry lists only
where it is still needed — Cursor working and no Grok
Build yet. The installed section now applies exactly
that (`listed_providers`, unit-tested: both available
hides Cursor, Cursor-only keeps it, no Grok row keeps
it, `acp` never lists here). The seeded catalog still
carries all eight daemon rows; seven list, so "More
agents" lands where the ref paints it instead of one
row low.

## Startup gate (onboarding-r38 owed)

`should_onboard`/`is_returning_user` port v1
`model.ts` exactly, wired where the lists land
(`apply_lists`, v1 `useOnboardingGate`): brand-new
install (connected, no projects/threads, no restored
thread, no completion mark) opens the flow;
`KOKO_ONBOARDING=1` forces it and
`KOKO_ONBOARDING_SCENE` picks the start scene
(`prefs` = style, v1 `resolveStartScene`); a window
with data and no mark writes the mark so deleting
everything later does not bring the flow back.
Latched once settled or while open; seeded scenes
hold no client and never gate.

## Agent probes (onboarding-r38 owed, partial)

Entering the agents scene now probes detection once
per run (v1 `startDetection`): force-refresh
`providers.list` through the existing catalog-refresh
seam; account summaries already ride the startup
limits read the tiles fold from. `reopen` resets the
probe (v1 `resetAgents`). Still owed: the reveal
stagger, waiting/installing overrides,
install/sign-in/update terminal sheet, browser
sign-in actions, enabled switch, Cursor SDK status
probe (Cursor is not a tile in v1's `AGENT_ORDER`).

## Still owed (honest)

- Banner/What'sNew host (`platform/WhatsNew.tsx`,
  `UpdateSurface.tsx`, `machines/NetworkIntro.tsx`):
  needs release-history data, update state and the
  once-per-version gate; not faked onto a surface.
- QR/invite dialog (pair open still lands in
  Settings Devices); connect panel two-column
  anatomy; geometry still fixed at 1280x820.
- Agent actions above.
