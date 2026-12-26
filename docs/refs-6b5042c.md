# v1 reference captures at `6b5042c` (v0.5.0)

Pin chase `3a8730e` ->
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85` (koko main,
merge PR #1871). Delta audit:
`docs/v1-6b5042c-delta.md` (305 commits, Pals #1859 +
~90 PRs + 0.5.0 release bump; seed version strings
moved to 0.5.0). Bundled kokod pin and the five refs
workflows + `tools/refs/` harness retarget to 6b5042c
on `feat/pin-6b5042c` (trigger branch
`feat/pin-6b5042c`, cache key `refs-addon-6b5042c-v1`,
`reference-6b5042c/` dirs). `xtask` manifest dirs
derive `reference-<short7>` from `V1_REV` (same fix as
unmerged `feat/refs-r34` 12b2931, applied here so
capture can complete before that lane merges; merge
lane reconciles). Parity vs `3a8730e` refs is
stale-pin from this lane on; nothing is a 6b5042c
number until captures below complete and are
re-measured.

## Capture + re-measure

Pending: push of this branch triggers all five refs
workflows (sidebar, r2, dock, r4, r5) on harness
paths. File the PNGs + manifests from the reviewed
artifacts under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-6b5042c/`,
eye-check (Pals nav/sidebar changes expected),
re-measure Δ8 vs CI snaps, and record run ids + mean
here before any number is quoted vs 6b5042c.

First capture round, push 271dd38, 2026-12-26:
refs-sidebar 51849331616 success, refs-r2
51849331426 success, refs-r4 51849331394 success,
refs-r5 51849331395 failure (dark scene:
`transcript-tail never appeared` in capture-r5 —
harness scene drift at v0.5.0, artifact still
uploaded; fix owed in refs lane), refs-dock
51849331467 + CI 51849331455 in progress at record
time. Frames not yet filed/re-measured; parity vs
3a8730e refs remains stale-pin.

## r37: dark refs filed + first exact measure vs 6b5042c

Lane feat/refs-r37 2026-12-26 (off origin/main 9112cb4).
No `reference-6b5042c/` frames were filed on main. Filed
all 48 (24 light + 24 dark) from reviewed artifacts:
sidebar 51849331616, r2 (transcript+composer)
51849331426, r4 51849331394, dock 51849331467 — all
success on feat/pin-6b5042c 271dd38 — plus r5, whose
first capture 51849331395 failed on the dark scene;
re-dispatched refs-r5 on feat/refs-r37 (harness
selectThread retry from the termfind lane is on main),
run 51893285559 success, all 14 r5 frames light+dark.
`.gitignore` whitelist for `reference-6b5042c/*.png`
added (same trap as 3a8730e). Manifests all carry
`v1_rev 6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`.
Only schedules (both themes) is byte-identical to
`reference-3a8730e/`; the other 46 frames moved (Pals
sidebar section in every frame). Eye-checked
sidebar-selected-dark, dock-editor-dark,
settings-agents-dark, terminal-dark refs: real v1
0.5.0 dark scenes, Pals section present, seeded rows
selected as intended.

First exact measure vs 6b5042c refs, Δ8 whole-frame
1280x820, 48 frames, per-frame 2dp, seeded snaps from
main CI 51892686500 linux `snaps` artifact at 9112cb4
(linux success; windows still in progress at measure
time):

- **18-surface mean 93.3411% — 6.6589 behind**
- **per-image mean 92.8594% — 7.1406 behind**
- worst surface onboarding 83.9400 (light 84.09, dark
  83.79 — worst frame onboarding-dark), projects
  89.5050 (92.00/87.01), dock 91.4143 (editor tab
  91.0450, worst dock frame editor-dark 89.39),
  terminal 91.7250, find 91.8900, transcript 92.0650,
  picker 92.5150, settings-agents 92.6400
  (96.62/88.66 — dark nav/tabs moved at 0.5.0),
  requests 93.0900, palette 93.5650, composer 94.2450,
  sidebar 94.3700; best settings-accounts 96.9800,
  tasks 96.9550, schedules 96.6600, machines 96.6100.
- dock tabs light/dark: changes 92.89/89.98, history
  92.73/89.72, files 93.52/90.66, editor 92.70/89.39,
  pulls 92.89/90.02, previews 93.21/90.27, notes
  92.40/89.42.

Cross-check: terminal light 93.13, find light 93.30,
onboarding light 84.09 reproduce the parity-termfind
lane's artifact measure vs the same refs exactly.
The drop from 96.3048 vs 3a8730e refs is the pin move
(Pals sidebar shift in every frame + onboarding/
projects/settings-agents redesign), not a Rune
regression claim either way — recovery is the Pals/
onboarding lanes. No missing frames; nothing
projected. Not release-ready: unsigned, no device
test.
