# Report: r39 measure vs koko `6b5042c` — 2026-12-26

Lane feat/measure-r39 off origin/main `aa1a9a0`
(merge r38: palschat/palsset/palsgrp/proj/set/
termfind/onb/palscreate/behav/dock lanes). koko main
re-verified `6b5042c` (v0.5.0,
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`) at lane
time; no chase owed. Every number below is vs the
`6b5042c` refs, nothing stale-pin.

## Reference frames: 48/48 filed, no capture owed

All 48 `reference-6b5042c` frames (24 light + 24
dark) are already filed on main (sidebar 2,
transcript 2, composer 4, dock 14, r4 12, r5 14;
manifests carrying `v1_rev 6b5042c...`, tree-count
verified on `aa1a9a0`). No missing frames, so no
refs capture workflow was triggered this lane.

## Exact measure vs 6b5042c refs

Seeded snaps from main CI 51917298275 linux `snaps`
artifact (73 scenes; new `pals-group-create`) at
`aa1a9a0` — linux success; windows still in
progress at measure time. Δ8 whole-frame 1280x820,
48 frames, per-frame 2dp (same method as r38;
re-running it over the r38 snaps, CI 51897643138
at `28ce2f9`, reproduces 93.3431 / 92.8702
exactly, every surface).

- **18-surface mean 94.3487% — 5.6513 behind**
- **per-image mean 93.6271% — 6.3729 behind**
- worst surface dock 91.4621, terminal 91.7250,
  find 91.8900, transcript 92.0650, picker
  92.5150, settings-agents 92.6400 (96.62/88.66 —
  worst frame settings-agents-dark), requests
  93.0900, palette 93.5650, composer 94.2450,
  sidebar 94.3700, projects 95.5850
  (95.73/95.44), settings-general 95.8300,
  onboarding 95.9500 (96.38/95.52),
  settings-appearance 96.1400, machines 96.6100,
  schedules 96.6600, tasks 96.9550,
  settings-accounts 96.9800.
- dock tabs light/dark: changes 92.89/89.99,
  history 92.73/89.73, files 93.53/90.67, editor
  92.70/89.44 (worst dock frame editor-dark),
  pulls 92.90/90.04, previews 93.21/90.30, notes
  92.64/89.70.

Delta vs r38 measure (93.3431 / 92.8702 at
`28ce2f9`): +1.0056 mean, +0.7569 per-image. Byte
diff of the two snap sets: measured frames that
moved are onboarding light+dark (84.09 -> 96.38,
83.79 -> 95.52; surface +12.0100, the onb-r38
hero work), projects light+dark (92.00 -> 95.73,
87.01 -> 95.44; surface +6.0800, proj-r38), all
14 dock frames (scores +0.00..+0.05, surface
91.4514 -> 91.4621, dock-r38 ink work) and
terminal light+dark (bytes changed, scores
unchanged at 93.13/90.32). The other 28 measured
frames are byte-identical to r38 — the pals-r38
chat/group/settings/create merges, set-r38 and
behav-r38 do not move any seeded scene in the 18
(sidebar included). Eye-checked onboarding light
snap vs ref (ASCII hero, headline, Set up Koko
CTA now match v1), projects-dark snap (`Pals /
No Pals yet` section and Repository / Group of
repositories popover present) and
settings-agents-dark snap (unchanged worst frame,
dark nav/tabs gap from the 0.5.0 redesign still
where the behind lives, with dock/terminal/find/
transcript). No frames missing, nothing projected
or rounded up. Not release-ready: unsigned, no
device test.
