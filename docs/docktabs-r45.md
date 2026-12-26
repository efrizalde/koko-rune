# Round 45 dock tabs parity (vs 9f61367 refs)

Lane `feat/docktabs-r45`, base origin/main `cf8b560`.
Judge: `parity/dock/reference-9f61367`. Δ8/255 seeded
CI snaps: base run 52008997251 (`b744974`), lane run
52017031367 (`bdeec84`, linux green: fmt + clippy
`-D warnings` + test + snaps; windows in progress at
measure). Whole frame beside dock region x726-1280.
Editor files untouched (docked lane owns them).

| Frame | Base whole/region | Lane whole/region |
| --- | --- | --- |
| changes light | 95.24/97.99 | 95.30/98.12 |
| changes dark | 94.85/97.69 | 94.92/97.85 |
| history light | 95.09/97.63 | 95.10/97.67 |
| history dark | 94.60/97.10 | 94.61/97.14 |
| notes light | 95.04/97.52 | 95.13/97.73 |
| notes dark | 94.63/97.19 | 94.72/97.39 |

Guard frames identical at 2dp whole/region: files
95.90/99.50 + 95.54/99.29, editor 95.05/97.55 +
94.31/96.43, pulls 95.25/98.02 + 94.90/97.80,
previews 95.57/98.75 + 95.17/98.43. No dock frame
regressed.

Eye-compare first: geometry, solid fills (segmented
pill, search fields, note card, selected commit row,
chip fills) and ink scale already on the refs —
box/grid shift+ink simulation optimal at (0,0)/k=1
except the cells below. Landed, each measured off
the refs before editing:

- Changes folder label `ml(1)`: folder ink sat
  uniformly 1px left (src/payments x846-921 vs ref
  x847-922, both themes; shift sim -454 dark /
  -331 light fails in the folder box).
- Notes snippet gap 6 -> 7: snippet stems snap 1px
  left of the ref past the author (+1 shift sim cuts
  the four snippet bands ~880 dark / ~959 light
  fails; landed notes region +0.20/+0.21).
- History chip label `mt(1)` -> `mt(2)` (HEAD +
  ref chips): chip rect already on the ref row, text
  ink sat y547-553 vs ref y548-554 (dy sim -152..-171
  fails per chip box).
- Seeded notes: Backfill timings and Conflict
  counter watch read `2w`, refs read `3w`.

Residual on all three tabs is text AA/LCD fringe
(commit subjects, env rows, segmented, placeholders
all shift/ink-optimal). Eye-checked notes-dark and
history-dark lane snaps vs refs: 3w rows, snippet
gap and chip text sit naturally. Local build was
lock/disk-quota starved under the 12-lane swarm, so
CI snaps are the measure (stated plainly); local
fmt check clean. Not release-ready: unsigned, no
device test.
