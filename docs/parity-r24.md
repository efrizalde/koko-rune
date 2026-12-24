# Parity r24: sidebar faint rows (vs koko `04b022b`)

Base `origin/main` `8f42c37` (r22 merges landed during
the lane: dock/terminal/find/sweep; lane rebased onto
it, dock/terminal files untouched). Latest koko main
re-verified `04b022b` (v0.4.5) at lane start. All
numbers Δ8 whole-frame 1280x820 vs
`parity/r5/reference-04b022b/`, local seeded snaps
`--scale 1`.

Worst surfaces outside dock/terminal at base: find
95.3126 (just lane'd in r22), projects 95.3422. The
fixable residual in both frames is the shared
sidebar: its Archived/Recents rows painted far
stronger than v1.

## Diagnosis (measured before changing anything)

- Archived label dim 0.52: glyph core 118 light /
  145 dark vs ref 153 / 105. Archive icon at pack
  strength (dim 0.72): core 73 / 189 vs ref 164 / 99.
- Recents label dim 0.38: core 149 / 114 vs ref
  153 / 105 (same faint ink as Archived). Its
  chevron dim 0.52: core 118 / 145 vs ref 183 / 92.
- Recents ink sat x70/y708 vs ref x69/y707.
- Neighbouring sidebar ink was already exact
  (Projects header, This computer, thread rows cores
  within 1), so this is row-local, not a token shift.

## Changes (`src/main.rs`, sidebar only)

- Archived icon `t.dim(0.29)`, label dim 0.34.
- Recents label dim 0.34, chevron dim 0.22 light /
  0.30 dark, row `pl(9)`, label `mt(-2)` (nets -1px
  in the centred row; rows below unmoved).
- `parity/{projects,find}{,-dark}.png` refreshed
  from the local snaps.

After cores: Archived icon 166/94, label 154/106,
Recents 155/105, chevron 181 light — on the ref.
Eye-checked Archived/Recents crops light vs ref:
v1-like faint rows, no clipping, no placeholder UI.

## Parity (Δ8 vs 04b022b refs)

| surface | before L/D | after L/D | mean |
| --- | --- | --- | --- |
| projects | 95.4954 / 95.1889 | 95.5606 / 95.2647 | 95.3422 -> **95.4127** |
| find | 95.4743 / 95.1509 | 95.5433 / 95.2333 | 95.3126 -> **95.3883** |

Bad px: projects 97,777 -> 96,298; find 98,398 ->
96,808 across both frames. The sidebar is shared, so
other surfaces carrying it should gain similarly
(not re-measured whole; projected 18-surface mean
gain at least (0.0705+0.0757)/18 = +0.0081 from
these two alone).

## Residual

Projects/find residual is again the shared
sidebar+prose text-AA fringe (docs/text-aa.md) and
glyph-pack marks; no structural delta left at this
depth. Brainstorm truncation fits one char less
than ref ("rel..." vs "rele...") at the same row
width — glyph-width residual, left alone.

Not release-ready: unsigned, no Grope device test.
