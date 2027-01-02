# r95 transcript parity (vs reference-2f5f43a)

Lane `feat/r95-transcript-parity`, base origin/main
`9818a8a`. Transcript was 94.16 light / 94.18 dark in
`docs/parity-2f5f43a.md`, attributed there to glyph AA
with no geometry defect. Re-measure of the `1f17aa2`
CI snaps (run 53310687548) against the refs found a
geometry defect instead: every horizontal rule in the
seeded transcript column sat exactly 1px high —
edited-card dividers 78/123/168/213 and last-turn
card 400/459/504/549/594/639 vs ref
79/124/169/214 and 401/460/505/550/595/640
(0-based rows, both themes; vertical edges exact,
sidebar/topbar/composer best at shift 0). The dock
column was likewise 1px high (77/122/167 vs
78/123/168). The in-code geometry comments were
1-based, which masked it.

## Change

Seeded-slice framing only (`src/transcript.rs`):
Tail/Palette `mt(-13)` -> `mt(-12)`, Dock
`mt(-14)` -> `mt(-13)`; comments corrected to the
measured 0-based ref rows. Live threads are
bottom-anchored and untouched.

## Measure (lane CI run 53330108278 snaps, Δ8/255)

| Frame | Before | After |
| --- | ---: | ---: |
| transcript light | 94.16 (61293) | 95.59 (46259) |
| transcript dark | 94.18 (61088) | 95.10 (51475) |
| find light/dark | 94.28/94.19 | 95.45/94.94 |
| projects light/dark | 93.67/93.67 | 95.06/94.53 |
| dock-changes light/dark | 94.39/94.12 | 94.91/94.46 |
| dock-editor light/dark | 94.11/93.45 | 94.63/93.79 |
| terminal light/dark | 94.94/94.62 | 95.46/94.96 |
| palette light/dark | 95.99/95.89 | 96.02/95.89 |

Find/projects/palette/dock/terminal share the same
seeded backdrop, so they move with it; 30 snap
frames changed, all backdrop scenes. Palette dark
+7 bad px (backdrop mostly covered by the overlay).
Eye-checked transcript crop vs ref: rules and rows
on the ref lines; residual is glyph AA (Rune stems
lighter/thinner than v1 LCD, filename ink right edge
~4px short at 13.5px) plus sidebar AA in-frame.
Composer top edge sits 1px low vs ref (751 vs 750)
— composer slice, not touched here.

Gate: fmt clean locally; CI linux green on the lane
run (fmt + clippy -D warnings + test + snaps).
Not release-ready: unsigned, no device test.
