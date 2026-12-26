# Terminal/find parity + 6b5042c refs check (r36)

Lane `feat/parity-termfind-r36` off main `176bad9`.
koko main re-verified 2026-12-26 by `git ls-remote`:
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85` (v0.5.0).
Pin/bundled kokod on main still `3a8730e` v0.4.6, STALE;
pin chase is the parallel `feat/pin-6b5042c` lane.
Every number below names its pin. Nothing here is a
release-ready claim: unsigned, no device test.

## 6b5042c capture check

First capture round on `feat/pin-6b5042c` `271dd38`:
refs-sidebar 51849331616 success, refs-r2 51849331426
success, refs-r4 51849331394 success, refs-dock
51849331467 success, refs-r5 51849331395 FAILURE,
CI 51849331455 success (docs-only head `3afc532` CI
51850833735 also success). Frames are not yet filed
under `parity/*/reference-6b5042c/` — filing is the pin
lane's; this lane measured from the run artifacts.

r5 is the workflow that captures terminal + find. Its
artifact (`r5-refs-6b5042c`) holds all seven LIGHT
frames and no dark frames: dark died at
`transcript-tail never appeared` before any dark scene.
So terminal/find have exact light numbers vs 6b5042c
and no dark number vs 6b5042c exists yet. Dark numbers
below are vs 3a8730e refs and are stale-pin.

Root cause, from the artifact debug shot
`debug-r5-dark-transcript-tail.png`: the seeded-thread
row click selected "Approval fixture" (empty thread,
"Send a message to start the conversation"), not
"Transcript parity fixture". At 6b5042c the sidebar
Pals section ("Pals / No Pals yet") loads async and
shifts every project row down ~54px; a click dispatched
at pre-shift bounds lands on the row above the seeded
one. Light won the timing race, dark lost it.

Fix in this lane: `selectThread` retry in
`tools/refs/capture-r5.ts` (and the same latent race in
capture-dock/r2/r4, which passed this round by timing):
click the seeded row, probe for the scene that only the
seeded thread paints (transcript tail / approval
panel), re-click with fresh bounds up to 6 attempts;
the existing `until` still owns the final debug shot.
capture-sidebar has the same click but no
selection-state probe (row count only), so it is left
alone and owed an eye-check of the selected row in the
filed frame.

Verification limit, stated plainly: the refs workflows
trigger on `feat/pin-*` branches, and this branch's
harness still targets 3a8730e, so a dispatch from here
can only prove no regression at the old pin. That
dispatch ran: refs-r5 51884761977 success on this
branch, all 14 frames captured, terminal/find both
themes byte-identical to the filed 3a8730e refs. The
6b5042c dark completion happens when the pin lane
merges/rebases with this fix and retriggers refs-r5.
Until then there is no dark terminal/find number vs
6b5042c.

## Exact measure: terminal + find

Seeded snaps: main `176bad9` CI 51850496859 linux
`snaps` artifact. Δ8/255 whole-frame 1280x820,
`xtask compare`, per-frame 2dp.

| frame | vs 6b5042c ref | vs 3a8730e ref (stale-pin) |
| --- | --- | --- |
| terminal light | 93.13 | 95.38 |
| terminal dark | no frame | 95.07 |
| find light | 93.30 | 95.54 |
| find dark | no frame | 95.23 |

Stale-pin surface means from these frames: terminal
95.225, find 95.385 (unrounded lineage quoted
95.2238 / 95.3878). No 6b5042c surface mean exists
until dark frames capture.

The whole-frame drop vs 6b5042c (-2.25 terminal,
-2.24 find) is entirely the sidebar, proven by region
scores on the light frames, same snaps:

| region | vs 6b5042c | vs 3a8730e |
| --- | --- | --- |
| terminal pane 735,46-1272,812 | 98.12 | 98.12 |
| terminal centre 308,46-735,812 | 93.46 | 93.46 |
| find panel 816,54-1256,220 | 96.13 | 96.13 |
| find body 308,220-1272,812 | 96.52 | 96.52 |
| sidebar 0,0-308,820 | 83.65 | 92.97 |

Eye-checked terminal + find light side-by-side vs the
6b5042c refs: terminal pane (tabs, prompt lines, test
output) and find panel (query, date row, both hits)
land exactly on the reference; the only structural
difference in frame is the Pals sidebar section pushing
Projects down. Residual in-surface is text AA.

So no terminal/find app code change in this lane:
the surfaces did not move at 6b5042c, and inventing a
fix against AA noise would be dishonest. Whole-frame
recovery is the Pals sidebar port (parallel lane);
if the sidebar matches, terminal/find should return to
~95.2 / ~95.4 whole-frame (estimate, not measured).

Context, other r5 light frames same snaps (vs 6b5042c /
vs 3a8730e): projects 92.00/95.56, palette 93.91/96.36,
tasks 97.06/97.06, machines 96.06/96.75, onboarding
84.09/96.35. Onboarding's -12.26 is a real surface
change at 6b5042c, owed to its lane, not measured
further here.

## Owed

- Pin lane: file 6b5042c frames, merge/rebase this
  harness fix, retrigger refs-r5, capture dark
  terminal/find, then quote 6b5042c surface means.
- Pals sidebar port recovers the -2.25/-2.24
  whole-frame terminal/find drop.
- capture-sidebar selection probe (latent same race).
- Onboarding surface change at 6b5042c (84.09 light).
