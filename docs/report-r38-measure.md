# Report: r38 refs/measure vs koko `6b5042c` — 2026-12-26

Lane feat/refs-r38 off origin/main `28ce2f9`
(merge r37: pals/dock/behav lanes). koko main
re-verified `6b5042c` (v0.5.0,
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`) at lane
time; no chase owed. Every number below is vs the
`6b5042c` refs, nothing stale-pin.

## Reference frames: 48/48 filed, no capture owed

All 48 `reference-6b5042c` frames (24 light + 24
dark) are already filed on main by feat/refs-r37
(`289e23c`, ancestor of `28ce2f9`): sidebar 2,
transcript 2, composer 4, dock 14, r4 12, r5 14,
manifests carrying `v1_rev 6b5042c...`. Verified by
tree count on origin/main (48 PNGs). No missing
frames, so no refs capture workflow was triggered
this lane; the r37 filing (pin-lane artifacts
51849331616/51849331426/51849331394/51849331467 +
re-dispatched refs-r5 51893285559) stands as the
capture record (docs/refs-6b5042c.md).

## Exact measure vs 6b5042c refs

Seeded snaps from main CI 51897643138 linux `snaps`
artifact (72 scenes) at `28ce2f9` — linux success;
windows still in progress at measure time. Δ8
whole-frame 1280x820, 48 frames, per-frame 2dp
(same method as r37; re-running it over the r37
snaps, CI 51892686500 at `9112cb4`, reproduces
93.3411 / 92.8594 exactly, every surface).

- **18-surface mean 93.3431% — 6.6569 behind**
- **per-image mean 92.8702% — 7.1298 behind**
- worst surface onboarding 83.9400 (light 84.09,
  dark 83.79 — worst frame onboarding-dark),
  projects 89.5050 (92.00/87.01), dock 91.4514,
  terminal 91.7250, find 91.8900, transcript
  92.0650, picker 92.5150, settings-agents 92.6400
  (96.62/88.66), requests 93.0900, palette 93.5650,
  composer 94.2450, sidebar 94.3700,
  settings-general 95.8300, settings-appearance
  96.1400, machines 96.6100, schedules 96.6600,
  tasks 96.9550, settings-accounts 96.9800.
- dock tabs light/dark: changes 92.89/89.98,
  history 92.73/89.72, files 93.52/90.66, editor
  92.70/89.39 (worst dock frame editor-dark),
  pulls 92.89/90.02, previews 93.21/90.27, notes
  92.64/89.70.

Delta vs r37 measure (93.3411 / 92.8594 at
`9112cb4`): +0.0020 mean, +0.0108 per-image. Byte
diff of the two snap sets: only dock-notes
light+dark changed (92.40 -> 92.64, 89.42 -> 89.70)
— the dock-r37 notes author/section-counts work;
eye-checked dock-notes light snap vs ref: Pinned 1 /
Recent 3 counts and `You ·` author lines now match
v1. The pals-r37/behav-r37 merges do not move any
seeded scene. The standing visible gap in every
frame is still the missing Pals sidebar section
(ref shows `Pals / No Pals yet`, shifting Projects
down), which with the onboarding/projects/
settings-agents 0.5.0 redesigns is where the 6.6569
behind lives — recovery is those lanes, not a
measure change. No frames missing, nothing
projected or rounded up. Not release-ready:
unsigned, no device test.
