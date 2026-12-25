# v1 reference captures at `3a8730e` (v0.4.6)

Pin chase `f568c48` ->
`3a8730e9bbb70a4644c31d86534159748ba04df5` (koko main,
merge PR #1780). Delta audit:
`docs/v1-3a8730e-delta.md` (19 commits, PRs #1759 /
#1777 / #1779 + 0.4.6 release bump; seed version
strings moved to 0.4.6). Bundled kokod pin and the
five refs workflows + `tools/refs/` harness retarget
to 3a8730e on `feat/pin-3a8730e` (trigger branch
`feat/pin-3a8730e`, cache key `refs-addon-3a8730e-v1`,
`reference-3a8730e/` dirs). Old `reference-04b022b/`
dirs stay until the new gate is accepted, then delete
in a separate commit. Every parity number stays
labelled vs 04b022b refs until captures below complete
and are re-measured — nothing here is a 3a8730e
number yet.

## Capture + re-measure

Pending: push of this branch triggers all five refs
workflows (sidebar, r2, dock, r4, r5). File the PNGs +
manifests from the reviewed artifacts under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-3a8730e/`,
eye-check, re-measure Δ8 vs CI snaps, and record run
ids + mean here before any number is quoted vs
3a8730e.

## r34: capture filed + first measure vs 3a8730e

The pending capture had in fact run on `feat/pin-3a8730e`
but never landed: refs-r2/dock/r4/r5 (51711333393,
51711333427, 51711333410, 51711333392) all failed AFTER
capture, in the xtask manifest step — `manifest-r2/dock/
r4/r5` hardcoded `reference-04b022b/` while the harness
wrote `reference-3a8730e/`. Only refs-sidebar
(51711333575) succeeded. `.gitignore` also lacked the
`reference-3a8730e/*.png` whitelist, so the frames could
not even be committed. Both fixed on `feat/refs-r34`
(manifest dir derived from V1_REV + unit test); all 48
frames filed from those runs' artifacts under
`parity/*/reference-3a8730e/` with manifests regenerated
and verified by the fixed xtask. 43/48 frames are
byte-identical to `reference-04b022b/`; machines (both
themes), tasks (both), transcript-dark differ.

First exact measure vs 3a8730e refs, Δ8 whole-frame
1280x820, 48 frames, per-frame 2dp, seeded snaps from
CI 51711971956 linux `snaps` artifact at `056892d`
(main `d104a15` linux CI 51742504726 failed at cargo
test, no snaps artifact; r32 merges since `056892d`
touch stash/archive-jump/dock-labels, seeded-scene
impact unmeasured until a green main snaps artifact):

- **18-surface mean 96.3048% — 3.6952 behind**
- **per-image mean 95.9925% — 4.0075 behind**
- dock 95.0557 (worst surface; editor tab 94.5400,
  worst frame editor-dark 94.14), terminal 95.2250,
  find 95.3850, projects 95.4100, transcript 95.5600;
  best composer 97.8500, sidebar 97.7350.

Cross-check: same snaps vs 04b022b refs reproduce the
previously quoted old-pin numbers (96.3053 / 95.9929 /
dock 95.0557 at 2dp rounding vs 96.3057 / 95.9930 /
95.0551 unrounded). The pin move itself costs 0.0005
mean — tasks 96.9650 -> 96.9550 is the only surface
that moved; machines/transcript-dark ref changes score
identical at 2dp.

Eye-checked dock-editor and terminal (both themes)
side-by-side vs 3a8730e refs: layout, gutter, tabs,
breadcrumb, prompt lines all land on the reference;
residual is text AA / syntax-shade fringe, not layout.
No bounded structural fix taken this lane — inventing
one against AA noise would be dishonest. Dock editor
remains the worst tab for the next parity slice.
Not release-ready: unsigned, no device test.
