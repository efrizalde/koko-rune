# Text AA vs v1 (investigation, 2026-12-23)

Recurring ceiling: Rune text reads lighter/greyer than the
v1 `b482d8f` refs, worst in text-dense crops (picker panel
~80 Δ8, sidebar region ~86.5, dock editor/history ~89).
Measured at Rune pin `82a32042`, scale 1, 1280x820 seeded
scenes vs `parity/**/reference-b482d8f/`.

## What is not wrong

- **Weights resolve.** Embedded Geist faces carry
  `OS/2.usWeightClass` 400/500/600/700 (Mono 400); Medium
  and SemiBold declare typo family (name ID 16) `Geist`
  with subfamily Medium/SemiBold, which is what Rune's
  face scan keys on (typo family first, weight from OS/2).
  600 headings paint visibly bolder than 400 rows in snaps.
  No weight-mapping fix exists to make.
- **Gamma/blending.** Rune blends in sRGB space by default
  (`App::srgb_blend` on), matching CSS/v1; WindfoilChromium
  already applies Skia's luminance-keyed text gamma. No
  gamma knob is exposed at the pin beyond the smoothing
  mode itself.
- **Size/line-height/scale.** Snaps and refs are both
  1280x820 at scale 1; glyph advances land on the same
  rows (Δ8 losses are edge pixels, not shifted text).

## Root cause: two AA differences

1. **v1 refs are LCD subpixel, Rune default is grayscale.**
   Fringe share (pixels with `|R-B| > 25`) in text regions:
   picker panel light 4.97% (ref) vs 0.72% (Rune), sidebar
   light 6.63% vs 1.03%, transcript light 3.47% vs 0.15%,
   editor dark 5.26% vs 1.79%. Zoomed, v1 stems carry
   orange/blue channel fringes; Rune stems are neutral
   grey. That spread is most of the remaining text-crop
   Δ8 loss and part of the "lighter" read (ink spread over
   three channels instead of one grey stem).
2. **Rune's default is unhinted.** Off macOS the default
   is `FontSmoothing::WindfoilChromium`: exact box coverage
   of the design outline (Geist ships `fpgm/prep/cvt` +
   `gasp` 15, but this mode only runs TrueType hints
   vertically where `gasp` asks), quarter-pixel pens.
   At 12-14px that greys stems. Ink coverage (mean
   normalised distance from region background) confirms
   the dark-mode lightness: picker-dark 0.0361 vs ref
   0.0411 (-12%), editor-dark 0.0252 vs 0.0292 (-14%);
   light regions are at parity (picker-light 0.0345 vs
   0.0348), so it is stem placement/AA, not colour/alpha.

## Modes measured (same binary, `--font-smoothing`)

Δ8/255 whole-frame / text region, 4 scenes x light+dark
(sidebar, picker, transcript, dock editor), mean:

| mode | whole | region | note |
| --- | ---: | ---: | --- |
| default (WindfoilChromium) | 92.36 | 86.99 | baseline |
| windfoil-rgb | 92.36 | 86.99 | byte-identical snaps (see below) |
| on (CoreText dilation) | 92.14 | 86.56 | heavier ink, worse shapes |
| windfoil (dilation) | 92.10 | 86.51 | same |
| hinted-gpu | 92.51 | 87.21 | autohint, quarter pens |
| **hinted** | **92.52** | **87.27** | autohint, whole-pixel pens |

Per scene, hinted vs default (whole / region):
sidebar 96.36/86.47 -> 96.48/86.92 light,
96.18/85.74 -> 96.28/86.07 dark;
picker 92.87/80.24 -> 93.05/80.65 light,
92.38/78.68 -> 92.54/79.07 dark;
transcript 91.54/92.83 -> 91.67/92.86 light,
91.32/92.72 -> 91.36/92.67 dark;
editor 89.12/89.61 -> 89.43/89.98 light,
89.14/89.64 -> 89.38/89.93 dark.
Every scene improves whole-frame; zoomed crops read
crisper, stems snapped like v1's, not just a score move.
Dilation modes (`on`/`windfoil`) add ink (picker-dark
0.0419, matching ref) but grow glyph shapes and lose Δ8
everywhere — fake boldness, rejected.

## Fix landed

`App::new(spec).font_smoothing(FontSmoothing::Hinted)`
in `src/main.rs` (was `rune::run(spec)`): FreeType light
autohint, whole-pixel pens, grayscale box coverage
through Skia gamma — Chromium-on-Linux text, the closest
grayscale match to how the v1 refs were captured, and
deterministic across platforms so Linux snaps predict
the Windows build.

## Remaining ceiling: subpixel

`WindfoilRgb` (per-subpixel coverage, dual-source
blending) is the mode that could reproduce v1's fringe,
but at this pin it cannot be verified or gated here:
headless snaps on GPU-less machines fall back to
CpuPainter, where it draws as WindfoilChromium —
byte-identical PNGs in the table above. Inside layers it
also falls back to grayscale, so popovers would fringe
differently from the page behind them. Shipping it blind
for Grope's Windows GPU (unknown scale factor; fringe
also assumes RGB stripe order) trades a measured gain
for an unmeasured one.

Upstream ask (Rune, no PRs — issue): CPU/headless
dual-source-equivalent subpixel blending so
`WindfoilRgb`/`ClearType` snaps are deterministic and
gateable in CI, or a documented snap flag that forces
LCD masks through the CPU painter. Until then the
fringe share above (~3.5-6.6% of text-region pixels in
refs vs ~0.2-1.8% grayscale) is the quantified ceiling
on text-crop Δ8; whole-frame scores are no longer
text-AA-bound at the same rate.

Also owed a device check, not a code change: on Windows
`FontSmoothing::DirectWrite`/`ClearType` may match v1's
Windows paint better than Hinted, but both fall back to
lighter modes off Windows, so adopting either breaks
the one-rendering parity gate. Revisit only with
Grope's device in hand.
