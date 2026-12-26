# Terminal parity r41 (measured negatives vs 6b5042c)

Base `ef3c807` (origin/main, r40 merged). Ref pin
`6b5042c` (`parity/r5/reference-6b5042c/`), Δ8/255,
whole-frame 1280x820. Baseline, CI snaps at the r40
merge (`51943168722`): terminal light 95.4822 / dark
95.1838; header region (x732-1280, y42-92) bad px
440/488, pane text (y92-260) 7337/7988. Local CPU
painter reproduces within ~70px (95.4729/95.1744) —
all comparisons below are CI-to-CI.

## Audit

Pane geometry is exact (line x-extents within 1px,
pitch/baseline on ref, empty pane 99.997). Residual
is glyph rasterisation: ref mono glyphs are thinner
and darker-cored (ink px 6178/6418 vs ours
6630/7598 in the text box; max ink distance 613/662
vs 548/641), and the header +/panel paint 2px solid
arms (panel bars x1244-45/1252-53/1256-57, core
160/161 light, 119 dark, no fringe) where the shared
PLUS/PANEL_R render 1px cores with fringe. Alpha-only
simulation on the pane text confirms the current ink
alpha (0.90 light / 0.97 dark) is already optimal;
±1px shifts are far worse. Sidebar (93.18/92.59) and
centre transcript (94.52/94.25) carry most of the
frame's bad px but are other lanes' surfaces.

## Trials, both reverted (keep-only-positive)

1. Mono weight 300 -> 250 with ink alpha
   0.90/0.97 -> 0.96/1.0, plus local bold-stroke
   header glyphs (PLUS stroke 4 at 12.5px, PANEL
   stroke 3.2 at 15.5px, dim 0.35/0.425 — cores
   landed exact at 162/119, eye-checked chunkier
   like the ref). CI `51948369760`/`51949011909`/
   `51949763329` snaps: pane text bad px +80 light /
   +229 dark from the weight change; header bad px
   +8 light / +53 dark from the bold glyphs (bbox
   sits 1px up-left of ref and margin nudges are
   absorbed by the header grow spacer). Whole frame
   95.4814/95.1787 vs baseline 95.4822/95.1838.
2. Both reverted; the only code change kept is the
   comment recording the negatives at the mono font
   definition. PTY/scroll untouched throughout.

Net: no Δ8 gain available in the terminal pane at
this pin without a rasteriser-level change (v1's
stroke snapping / LCD fringe) or the sidebar/centre
surfaces. Not release-ready: unsigned, no device
test.
