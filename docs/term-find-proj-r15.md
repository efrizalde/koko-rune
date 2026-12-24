# Round 15 terminal/find/projects parity

Lane `feat/term-find-proj-r15`, base main `0238e8f`,
v1 judge refs `reference-4f45f35` (exact mean 95.9803
vs those refs, **not vs latest koko main** `8b581ff`).
Inherited a dirty 7+/7- slice from a cancelled worker
(`src/projects/overlay.rs`, `src/rest.rs`); each piece
was measured before/after locally (seeded `--snap
--scale 1`, CPU painter, `xtask compare` Δ8 whole-frame
1280x820 vs `parity/r5/reference-4f45f35/`, PSNR as the
finer tiebreak) and only the piece that measured
positive was kept.

Kept:

- Terminal glyph (`TERM`, `src/rest.rs`): dropped the
  duotone `fill-opacity 0.3` rect fill. The 4f45f35 ref
  tab icon is outline-only (eye-checked 2x crop, dark).
  Terminal Δ8 light 94.80 -> 94.80, dark 94.57 ->
  94.58; PSNR light 24.4165 -> 24.4181, dark 23.5257
  -> 23.5266. Find/projects frames byte-identical
  scores (glyph not painted there).

Measured and rejected (reverted, not committed):

- Projects add-menu geometry `gap 8->7, pl 9->10` plus
  dark menu/add icon dim `0.80 -> 0.74`: projects Δ8
  light 94.96 -> 94.95, dark 94.75 -> 94.74; menu
  region (260,180,580,340) light 90.32 -> 90.11, dark
  90.08 -> 90.04. Geometry shift is the wrong
  direction vs 4f45f35 (light isolates it: icon dim
  was dark-only).
- Find active-row wash light `0.035 -> 0.030`: find
  Δ8 flat 94.86, region (800,0,1280,320) light
  95.37 -> 95.33, PSNR 24.4623 -> 24.4620.
- Terminal dark text alpha `0.70 -> 0.77`: Δ8 flat
  94.57, PSNR dark 23.5257 -> 23.5049. Consistent
  with r12: alpha sweeps around 0.70 were flat/worse;
  residual is glyph family/AA, not ink strength.

Small and stated plainly: one glyph fill. These
surfaces sit at the text-AA ceiling (docs/text-aa.md);
no release-ready claim: unsigned, Grope device test
zero, refs pin 4f45f35 behind latest koko main.
