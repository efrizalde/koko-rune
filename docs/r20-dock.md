# Round 20 dock geometry (vs 04b022b refs)

Lane `feat/dock-r20`, base origin/main `1c5845b`.
Latest koko main re-verified `04b022b` at lane start
(pin/refs/bundled kokod). Local seeded snaps
`--scale 1`, Δ8 whole-frame 1280x820, light/dark,
against `parity/dock/reference-04b022b`. Base local
numbers reproduced the CI measure exactly.

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 94.8749/94.0669 | 94.8749/94.0669 |
| dock-history | 94.8058/94.3053 | 94.8343/94.3444 |
| dock-previews | 94.8104/94.4552 | 95.1737/94.7417 |
| dock-pulls | 94.8660/94.5057 | 94.9392/94.5855 |
| dock-changes | 94.9227/94.5192 | 95.0605/94.6536 |
| dock-notes | 95.5437/95.1508 | 95.5437/95.1508 |
| dock-files | 95.6096/95.1595 | 95.6096/95.1595 |

Dock mean (14 frames, local) 94.8283 -> 94.9099;
bad px 759955 -> 747963. No frame below base.

Eye first: dock region already v1-like side by side;
band/region diff found the fixable deltas were 1px
geometry, not ink (editor tab/breadcrumb/code rows
all on ref baselines, its residual is text AA/LCD
fringe; r19 already exhausted dark syntax ink).

Landed, measured:

- **Artifact card inner content sat 1px left.**
  Card outer x747 matched, but title/status/button
  pills started x758 vs ref x759 (band shift test:
  every card band preferred dx-1). Card padding
  12 -> pl13/pr11: previews +0.363/+0.287.
- **Env commit detail + files header ink 1px low.**
  "1 staged only" ink y222 vs ref y221 (pt3 -> pt2,
  row height kept); files header ink y522 vs 521
  changes and y794 vs 793 history (pb2 recentres
  the 38px row). Changes +0.138/+0.134, history
  +0.029/+0.039.
- **Pulls header geometry.** State segmented track
  ended x888 vs ref x890 (pad 9 -> 9.35), Sort pill
  2px left and 1px narrow (pr6 -> pr7), Sort-to-
  search gap is ~2px in the refs not the row's 8
  (search x956 -> x952 via ml-6), header right edge
  1px wide (pr12 -> pr13), kind segmented track
  y106-129 vs ref y105-128 (mt-2 -> mt-3; the state
  row below was already aligned). Pulls
  +0.073/+0.080 total. Moving the whole pulls
  header up 1px (pt11/pb13) measured worse and was
  reverted: only the kind track was low.

Gate: `cargo fmt --check` clean, clippy
`--all-targets -D warnings` clean, `cargo test`
287 passed, ohmyrust audit --changed 0 errors
(3 pre-existing warnings on dock.rs). Eye-checked
previews light and changes dark lane snaps vs the
04b022b refs: v1-like, no clipping. Not
release-ready: unsigned, no device test.
