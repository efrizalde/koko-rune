# Find parity r39 (empty Pals section in seeded scene)

Lane `feat/find-r39` off origin/main `aa1a9a0`
(round38 merge). v1 judge / ref pin `6b5042c`
(`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`, v0.5.0,
re-verified koko main at lane time; no chase owed).

## Audit first

r38 measure put find at 91.8900 (light 93.30, dark
90.48 vs `reference-6b5042c`). r36 region scores had
already proven where that drop lives: find panel
816,54-1256,220 at 96.13/95.67 and body 96.52 light,
while the sidebar scored 83.65 light — the seeded
find scene omitted the Pals section ("Pals / No Pals
yet") that every 6b5042c ref sidebar carries, so all
project/recents rows sat a section-height above the
ref. Eye-check of the panel crop (query, date row,
both hits, 1 of 2) shows it landing exactly on the
ref; its residual is text AA, not geometry, so no
panel code was touched.

The projects scenes already seed the empty section
(`seed_pals_empty`, r38 projects 92.00/87.01 ->
95.73/95.44); the find scene was the same fixture
gap. Live behaviour is unchanged: the section
already paints when the daemon reports Pals support
— the seeded scene now matches the connected-daemon
state the refs were captured in.

## Change

- `seed_rest` find branch calls `seed_pals_empty`
  before `seed_transcript`, same order as
  `seed_add_menu`. No other scene moves.
- Frame test `seeded_find_scene_carries_empty_pals_section`
  guards `pals-header` painting in the seeded scene.

## Measured (Δ8/255, whole-frame 1280x820)

Baseline: committed `parity/find*.png`, reproducing
the r38 numbers exactly (93.30/90.48). After: CI
51920715734 linux `snaps` artifact at `d9ed634`,
eye-checked light + dark against the refs (Pals /
No Pals yet above Projects, Recents cut at the same
row as the ref).

| frame | baseline | after |
| --- | --- | --- |
| find light | 93.30 | 95.63 |
| find dark | 90.48 | 95.31 |
| find mean | 91.89 | 95.47 |
| sidebar 0,0-308,820 light | 83.65 | 93.31 |
| sidebar dark | 72.65 | 92.73 |
| find panel 816,54-1256,220 light | 96.13 | 96.13 |
| find panel dark | 95.67 | 95.67 |

Panel and body are byte-for-byte the same scores as
baseline — the whole gain is the sidebar geometry,
as r36 predicted (~95.4 whole-frame estimate).
Residual is sidebar text AA/glyph shapes plus the
panel AA. Same fixture gap remains in the other
seeded scenes whose refs carry the section
(palette, terminal, transcript, dock, composer,
settings…); those are their own lanes, not claimed
here.

Gate: CI 51920715734 linux fmt + clippy
`-D warnings` + test + snaps green. ohmyrust audit
identical before/after (1 pre-existing error
TRIVIAL_WAIVER_REASON in `src/pals_create.rs:417`
from r38, 82 warnings; none from this lane).

## Left (named, not hidden)

- Find behaviour owed list unchanged (r36/r38):
  placement third-down, reading-row first jump,
  older-history paging, closing-find position
  restore, local dates.
- Not release-ready: unsigned, no device test.
