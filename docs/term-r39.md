# Terminal parity r39 (seeded sidebar vs 6b5042c)

Base `aa1a9a0` (origin/main, round38 merge). Ref pin
`6b5042c` (`parity/r5/reference-6b5042c/`), Δ8/255,
whole-frame 1280x820, `xtask compare`.

## Audit first

Baseline (committed `parity/terminal{,-dark}.png`,
byte-identical scores to the r38 record):

| frame | whole | sidebar 0,0-308,820 | centre 308,46-735,812 | pane 735,46-1272,812 |
| --- | --- | --- | --- | --- |
| terminal light | 93.13 | 83.65 | 93.46 | 98.12 |
| terminal dark | 90.32 | 72.65 | 93.18 | 97.95 |

The terminal pane itself is visually identical to the
ref at 2x crop (header, tab, six seeded lines land
exactly); its 1.88/2.05 residual is text AA / LCD
fringing in the ref glyphs, not geometry or colour
(pane background sampled identical: light 241,240,234,
dark 21,21,21). Inventing a pane fix against AA noise
would be dishonest.

The whole-frame loss is the sidebar: the 6b5042c ref
carries the empty Pals section ("Pals / No Pals yet")
above Projects, pushing every project row down ~54px,
but the seeded terminal scene never seeded it, so the
snap's rows sit high and an extra Recents row shows.
Dark scores worse (72.65 vs 83.65) only because dark
card-vs-panel contrast exceeds Δ8 where light does
not; sampled backgrounds match exactly in both themes.
The projects scenes already seed this state
(`seed_pals_empty`, r38) for the same ref geometry;
the terminal scene was missed. Live behaviour is
unchanged: the app already paints the section when
the daemon reports Pals support — the seeded scene
now carries the daemon state the ref was captured
against.

## Change

`seed_rest` terminal branch calls `seed_pals_empty(s)`
before seeding the transcript, matching
`seed_projects`/`seed_add_menu`. No other scene is
touched (find/palette/transcript/dock scenes have the
same gap; their lanes own them).

## Measured

After-snaps: CI 51918415357 linux `snaps` artifact at
`04f751a`, eye-checked light + dark against the refs
(Pals section, project rows and cut-off Recents row
land on the ref geometry; pane untouched).

| frame | whole before → after | sidebar | centre | pane |
| --- | --- | --- | --- | --- |
| terminal light | 93.13 → 95.46 (+2.33) | 83.65 → 93.31 | 93.46 → 93.46 | 98.12 → 98.12 |
| terminal dark | 90.32 → 95.15 (+4.83) | 72.65 → 92.73 | 93.18 → 93.18 | 97.95 → 97.95 |

Surface mean 91.73 → 95.31 (+3.58), entirely the
sidebar share; centre and pane delta 0.00, as
predicted. Remaining whole-frame residual is the
centre transcript (93.46/93.18, text AA + action-row
glyphs, transcript lane) and sidebar text AA.

Gate: CI 51918415357 linux fmt + clippy
`-D warnings` + test green; ohmyrust audit errors
1 before and after (pre-existing
`TRIVIAL_WAIVER_REASON` in the r38 Pals code, not
this slice).

## Left (named, not hidden)

- Pane residual is text AA; literal 100 unreachable.
- Same unseeded-Pals gap in find/palette/transcript/
  dock seeded scenes (parallel lanes).
- r38 leftovers unchanged: reduced-motion blink gate,
  agent-menu anchor on resize, no machine submenu,
  context-menu keyboard nav, Ctrl+2 / Ctrl+Shift+-.
- Not release-ready: unsigned, no device test.
