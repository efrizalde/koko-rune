# Requests parity r41 (empty Pals section)

Lane `feat/requests-r41` off origin/main `ef3c807`
(r40 merged report). v1 judge / ref pin `6b5042c`
(`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`, v0.5.0),
re-verified at lane start and end; no chase owed.

## Audit first

r40 merged (`docs/report-r40-merged.md`): requests
worst surface at 93.1100 (94.47 light / 91.75 dark),
the only regression (-0.01), named cause: its seeded
scene still omits the empty Pals section the ref
sidebar carries. Region split on the committed
`parity/requests*.png` vs `reference-6b5042c` confirms
it is fixture, not card code: sidebar region
0,0-308,820 scores 84.98 light / 74.05 dark, main
pane 308,0-1280,820 scores 97.46 / 97.33. Every
project/recents row sat a section-height above the
ref; the card stack itself was already on ref
geometry.

## Change

- `seed_requests` calls `seed_pals_empty`, same as
  find/palette/picker/composer/projects/terminal.
  No other scene moves.
- `seeded_scenes_carry_empty_pals_section` test list
  gains the requests seed (`pals-header` paints).
- Live behaviour unchanged: the section already
  paints when the daemon reports Pals support — the
  seeded scene now matches the connected-daemon
  state the refs were captured in.

## Measured (Δ8/255, whole-frame 1280x820)

Before: CI snaps at r40 merged head `b6cfb29`
(`ef3c807` is docs-only on top), per
`docs/report-r40-merged.md`. After: CI 51946143929
linux `snaps` artifact at `ff3ae8a`, compared with
`xtask compare` against
`parity/r4/reference-6b5042c/requests-{light,dark}`.
Local snap build OOM-killed under parallel r41 lanes
(load 10+, 1.5 CPU / 6 GiB shared), so after-numbers
are CI snaps, not local; find-r40 established local
seeded snaps reproduce CI numbers exactly.

| frame | before | after |
| --- | --- | --- |
| requests light | 94.47 | 96.51 |
| requests dark | 91.75 | 96.30 |
| requests mean | 93.1100 | 96.4050 |
| sidebar region light | 84.98 | 93.49 |
| sidebar region dark | 74.05 | 92.95 |
| main pane light | 97.46 | 97.47 |
| main pane dark | 97.33 | 97.36 |

Mean +3.2950; requests is no longer the worst
surface (dock 95.0714 was next at r40 merged).
Region before-numbers are off the committed snaps
(94.45/91.73 whole-frame, 0.02 stale vs CI); the
whole-frame before/after is CI-to-CI. Guard:
sidebar-selected from the same artifact scores
97.77/97.60 vs its 6b5042c refs, identical to r40
merged — no shared-sidebar regression.

Eye-checked requests light + dark CI snaps against
the refs: Pals / No Pals yet above Projects, project
and Recents rows on ref geometry (Recents cuts at
the same row), card stack/slivers, 1-of-3 badge,
/seed chip, well, highlighted Run once, hint/kbd
row, Ask + Claude Code composer chips all land on
the refs. Residual is shared-sidebar text AA/glyph
phase (bell dot, row truncation) and card text AA,
not requests geometry.

Gate: CI 51946143929 linux green — fmt, clippy
`-D warnings`, workspace test, no-JS/Python gate,
snaps (windows job still in progress at record
time, no windows claim). Local `cargo fmt --check`
clean; ohmyrust audit --changed 0 errors (2
pre-existing main.rs warnings: file size, clone
density). Not merged; not release-ready: unsigned,
no device test.
