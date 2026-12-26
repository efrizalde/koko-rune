# Find/palette/picker parity r40 (empty Pals section, palette + picker)

Lane `feat/find-r40` off origin/main `885522e`
(r39 merge + pals export fix). v1 judge / ref pin
`6b5042c` (`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`,
v0.5.0).

## Audit first

Task baseline: find light 93.30 vs `reference-6b5042c`.
That was already fixed in r39 (seeded find scene now
carries the empty Pals section; CI-measured
95.63/95.31, `docs/find-r39.md`) — the committed
`parity/find*.png` snaps are stale and still reproduce
93.30/90.48. r39 named the same fixture gap remaining
in the other seeded scenes. Palette and picker are
this lane's share: both refs carry "Pals / No Pals
yet" above Projects, both seeded scenes omitted it,
so every project/recents row sat a section-height
above the ref. Eye-check confirms the panels
themselves land on the refs (palette rows/caps,
picker rail/pane/effort track); the drop is sidebar
geometry, not panel code.

Baseline (Δ8/255, whole-frame 1280x820, committed
`parity/*.png` vs `reference-6b5042c`, reproducing
the r37/r38 surface means exactly): find
93.30/90.48 (mean 91.89), palette 93.73/93.40
(93.565), picker 94.00/91.03 (92.515). Sidebar
region 0,0-308,820 baseline: palette light 85.46,
palette dark 84.04, picker light 83.66, picker
dark 71.73.

## Change

- `seed_rest` palette branch (which 0) and
  `seed_picker` call `seed_pals_empty`, same as
  find/projects/terminal. No other scene moves;
  composer-draft keeps its own lane's fixture.
- Frame test
  `seeded_palette_and_picker_scenes_carry_empty_pals_section`
  guards `pals-header` painting in both scenes.
- Live behaviour unchanged: the section already
  paints when the daemon reports Pals support — the
  seeded scenes now match the connected-daemon state
  the refs were captured in.

## Measured (Δ8/255, whole-frame 1280x820)

After: CI 51934906005 linux `snaps` artifact at
`a610e57` (local seeded snaps `--scale 1` reproduce
the same six numbers exactly), eye-checked palette
light + picker dark against the refs (Pals / No Pals
yet above Projects, Recents cut at the same row as
the ref).

| frame | baseline | after |
| --- | --- | --- |
| find light | 93.30 | 95.65 |
| find dark | 90.48 | 95.34 |
| find mean | 91.89 | 95.495 |
| palette light | 93.73 | 96.27 |
| palette dark | 93.40 | 96.16 |
| palette mean | 93.565 | 96.215 |
| picker light | 94.00 | 96.32 |
| picker dark | 91.03 | 96.10 |
| picker mean | 92.515 | 96.21 |
| sidebar palette light | 85.46 | 95.95 |
| sidebar palette dark | 84.04 | 95.47 |
| sidebar picker light | 83.66 | 93.27 |
| sidebar picker dark | 71.73 | 92.76 |

Find after-numbers are the r39 fix re-measured on
this lane's CI snaps (r39 CI read 95.63/95.31 at
its head; +0.02/+0.03 here is base drift since). Palette panel region
304,155-976,576 is unchanged at 94.31 light /
94.63 dark — the whole gain is sidebar geometry.
Picker popover region 670,10-1152,415: 89.71 light
/ 89.21 dark, residual text AA + effort-globe
rendering, not geometry.

Dropped negative: the palette light ref cuts the
list at "Next thread needing attention" while ours
(and the dark ref) also show "Copy link or path of
this surface". Shrinking the list `max_h` to match
light would break dark, whose ref shows the row;
left as is, named here.

Gate: CI 51934906005 linux fmt + clippy
`-D warnings` + test + snaps green (windows job
still in progress at record time). ohmyrust audit
not re-run this lane; diff is seed calls + one frame
test mirroring the r39 find test.

## Left (named, not hidden)

- Same fixture gap in the remaining seeded scenes
  whose refs carry the section (transcript, dock,
  composer-draft, settings…); those are their own
  lanes, not claimed here.
- Find behaviour owed list unchanged (r36/r38):
  placement third-down, reading-row first jump,
  older-history paging, closing-find position
  restore, local dates.
- Not release-ready: unsigned, no device test.
