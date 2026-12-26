# Report: r40 measure vs koko `6b5042c` — 2026-12-26

Lane feat/measure-r40 off origin/main `885522e`
(merge r39: palsdesk/palsrcpt/palsdetail/
palstransfer/palslearn/palsmenu/dock/term/find/
behav/deliver lanes + pals export gate fix). koko
main re-verified `6b5042c` (v0.5.0,
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`) at lane
start and end; no chase owed. Every number below
is vs the `6b5042c` refs, nothing stale-pin.

## Reference frames: 48/48 filed, no capture owed

All 48 `reference-6b5042c` frames (24 light + 24
dark) are already filed on main (sidebar 2,
transcript 2, composer 4, dock 14, r4 12, r5 14;
manifests carrying `v1_rev 6b5042c...`, tree-count
verified on `885522e`). No missing frames, so no
refs capture workflow was triggered this lane.

## Exact measure vs 6b5042c refs

Seeded snaps from main CI 51932924890 linux `snaps`
artifact (93 scenes; 20 new pals scenes) at
`885522e` — linux success; windows still in
progress at measure time. Δ8 whole-frame 1280x820,
48 frames, per-frame 2dp (same method as r39;
re-running it over the r39 snaps, CI 51917298275
at `aa1a9a0`, reproduces 94.3487 / 93.6271
exactly, every surface).

- **18-surface mean 94.7585% — 5.2415 behind**
- **per-image mean 93.9385% — 6.0615 behind**
- worst surface dock 91.4786, transcript 92.0900,
  picker 92.5300, settings-agents 92.6400
  (96.62/88.66 — worst frame settings-agents-dark),
  requests 93.1200, palette 93.5800, composer
  94.2550, sidebar 94.3950, terminal 95.3200
  (95.47/95.17), find 95.4950 (95.65/95.34),
  projects 95.6100 (95.75/95.47), settings-general
  95.8300, onboarding 95.9500 (96.38/95.52),
  settings-appearance 96.1400, machines 96.6100,
  schedules 96.6650, tasks 96.9650,
  settings-accounts 96.9800.
- dock tabs light/dark: changes 92.90/90.01,
  history 92.75/89.75, files 93.55/90.69, editor
  92.71/89.46 (worst dock frame editor-dark),
  pulls 92.91/90.06, previews 93.22/90.32, notes
  92.65/89.72.

Delta vs r39 measure (94.3487 / 93.6271 at
`aa1a9a0`): +0.4098 mean, +0.3114 per-image. The
jump is find (91.8900 -> 95.4950; light
93.30 -> 95.65, dark 90.48 -> 95.34, find-r39)
and terminal (91.7250 -> 95.3200; light
93.13 -> 95.47, dark 90.32 -> 95.17, term-r39).
Every other moved frame is +0.01..+0.03 (sidebar,
transcript, composer, picker, all 14 dock frames,
requests, schedules-dark, palette, projects,
tasks — the Pals sidebar section now rendering in
the seeded scenes); 13 frames score-identical to
r39 (schedules-light, all 8 settings frames,
machines, onboarding — onboarding snaps
byte-identical). Eye-checked find-dark and
terminal-dark snaps vs refs: `Pals / No Pals yet`
section, find popover and terminal pane content
now match v1; residual diff is inline-code chip
background and text AA. settings-agents-dark is
still the worst frame (88.66, unchanged — dark
nav/tabs gap from the 0.5.0 redesign), with dock
dark frames behind it; that is where the 5.2415
behind lives. No frames missing, nothing
projected or rounded up. Not release-ready:
unsigned, no device test.
