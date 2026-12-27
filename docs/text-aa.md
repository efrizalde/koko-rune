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

## Subpixel experiment (2026-12-23, lane AA): measured, rejected

The gate above is not the CPU painter — it blends LCD
masks channel by channel in software (`gather_lcd`).
LCD masks are gated on dual-source blending state,
which only Rune's GPU renderer notes
(`note_dual_source`); headless/CPU runs never note it,
so `WindfoilRgb` silently drew as `WindfoilChromium`.
Noting it up front in `main`
(`rune::text::note_dual_source(true)`; a GPU without
dual-source re-notes false at device init) makes LCD
engage deterministically in headless snaps: CI snap
byte-identical to local, fringe share (whole frame,
`|R-B| > 25`) sidebar light 1.44% vs ref 1.37%
(Hinted 0.09%), picker 2.27% ref, editor 4.49% ref.

It still loses. Δ8/255 whole-frame, all 48 reference
frames vs `reference-62b5248`, same code (`cb5f133`),
CI snaps both sides (main 51325269934 vs lane
51334395440):

| mode | mean Δ8 | vs Hinted |
| --- | ---: | --- |
| **Hinted** (shipped) | **93.651** | — |
| WindfoilRgb + note | 93.306 | -0.345, 47/48 worse |
| HintedRgb (fork, below) | 93.375 | -0.276, 0/48 better |

WindfoilRgb's unhinted quarter-pixel pens lose more
than fringe gains (worst dock-editor -0.68/-0.67,
settings-general -0.64/-0.65; only palette light
+0.10, a layer surface). A fork variant was measured
too: `efrizalde/rune` branch `koko-hinted-rgb`
(`050205a`, on the pin) adds `FontSmoothing::HintedRgb`
— autohint + whole-pixel pens + per-subpixel box
coverage, Hinted fallback in layers / without
dual-source, 6 files / +18 lines. Fringe share then
matches refs exactly (sidebar 1.37% = ref, editor
4.52% vs 4.49%) and Δ8 still drops on every frame
(editor -0.48/-0.46, sidebar -0.15/-0.14). Zoomed,
Rune's fringe is stronger/more saturated than v1's:
exact per-subpixel box coverage, no LCD filter, and
glyph phase differs from v1's rasterizer, so fringe
lands on the wrong channels at Δ8 tolerance.
Attenuating fringe offline
(`hinted + k*(hintedrgb-hinted)`, k = 0.1..1.0) is
monotonically worse than k = 0; BGR channel swap is
worse again (92.063 at k = 1), so RGB order is right
and amplitude is not the fix. `ClearType` headless on
Linux draws grayscale (fringe 0.09%) and also trails
Hinted on the 4 scenes probed (sidebar 96.79 vs
96.84, editor 90.22 vs 90.58, picker 93.49 vs 93.60,
transcript 94.21 vs 94.27).

Conclusion: the ~3pt text-AA ceiling is not
recoverable through Rune LCD modes at this pin;
grayscale Hinted is the measured best and stays.
Recovering it would need v1's actual LCD raster
(filtered subpixel coverage at v1's glyph phase) in
both the CPU mask fill and the GPU outline shader —
upstream territory, not a mode switch. The fork
branch is kept for that experiment; the pin stays
`anomalyco/rune` `82a32042`. Inside layers LCD modes
also fall back to grayscale, so popovers would fringe
differently from the page behind them regardless.

Also owed a device check, not a code change: on Windows
`FontSmoothing::DirectWrite`/`ClearType` may match v1's
Windows paint better than Hinted, but both fall back to
lighter modes off Windows, so adopting either breaks
the one-rendering parity gate. Revisit only with
Grope's device in hand.

## Filtered LCD (2026-12-23, lane filtered-lcd): landed

The upstream-territory raster above, implemented in the fork
(`efrizalde/rune` `koko-hinted-rgb` `31dec5542`, on the pin;
pin moves to the fork). What v1 actually draws, read from
efrizalde/zed `cce15e4` (the GPUIX fork's zed): cosmic-text/
swash hinted glyphs, `Format::subpixel_bgra`, four subpixel
variants (quarter-pixel pens), shader gamma 1.8 (DirectWrite
ratios) with subpixel enhanced contrast 0.5. Swash/zeno's
subpixel coverage is the pixel-wide box about centres offset
±0.3px, not ±1/3 — the filtered LCD the unfiltered
experiment missed.

`HintedRgb` is now that: light autohint, quarter-pixel pens,
±0.3px filtered coverage (CPU mask fill anchored to the mask,
filled CPU-only like BGR since the ±0.3 grid is not
page-translation invariant; outline shader modes 6/7 for
moving text), GPUI gamma/contrast fitted as a coverage
exponent by text luma (light-text end ×1.15, measured).
`note_dual_source(true)` in `main` so headless snaps engage
LCD deterministically; layers still fall back to Hinted.

Δ8/255 whole-frame, all 48 reference frames vs
`reference-62b5248`, CI snaps, same base (`e35f0b1`):

| mode | per-image mean | light | dark |
| --- | ---: | ---: | ---: |
| Hinted (was shipped) | 93.874 | 93.981 | 93.766 |
| **HintedRgb filtered** | **93.889** | **94.033** | **93.746** |
| filtered, Skia exponent | 93.744 | 93.869 | 93.619 |
| filtered, exponent ×0.85 | 93.771 | 93.911 | 93.631 |
| filtered, exponent ×1.15 | 93.848 | 93.949 | 93.747 |
| filtered, whole pens | 93.677 | 93.815 | 93.539 |
| unfiltered ±1/3, quarter | 93.822 | 93.926 | 93.718 |

Quarter pens are the big term (+0.21 over whole), the GPUI
curve next (+0.15 over Skia), the ±0.3 filter +0.07 over
±1/3. Fringe share now sits just under the refs (sidebar
light 1.25% vs ref 1.37%, editor 4.18% vs 4.49%, Hinted
0.09%); zoomed sidebar text reads v1-like, stems snapped
with faint colour edges, not the saturated fringe of the
unfiltered experiment. Dark frames still trail Hinted
slightly (settings/dock dense text); light frames gain.
Net +0.016 per-image — small, but it is v1's actual raster,
and the remaining gap is glyph phase/hinting (swash TT
hinting vs Rune light autohint), not AA mode.

## Unhinted outlines (2026-12-24, lane aa-r15): landed

The filtered-LCD section above left "glyph phase/hinting
(swash TT hinting vs Rune light autohint)" as the remaining
gap. It was neither: GPUI/cosmic-text draws its glyphs
**unhinted**. Sweeped on CI snaps (one build, env knobs in
the fork, since removed), 16 text-dense frames (sidebar,
transcript, picker, dock editor/history, terminal, find,
settings-general, light+dark) vs `reference-4f45f35`,
Δ8/255 whole-frame mean:

| variant | mean | light | dark |
| --- | ---: | ---: | ---: |
| shipped (light autohint) | 94.9431 | 95.0512 | 94.8350 |
| **unhinted** | **95.3975** | 95.5787 | 95.2162 |
| TrueType / mono hinting | 94.4913 | 94.6037 | 94.3788 |
| vertical-only TT (v40) | 94.8306 | 94.9387 | 94.7225 |
| offset ±0.27 / ±1/3 | 94.9212 / 94.7813 | | |
| exponent light/dark-end ±10% | ≤94.9419 | | |

Every frame improves unhinted (dock editor 93.19→94.56
light, 92.84→93.93 dark; sidebar +0.29/+0.20). Refining
around unhinted: exponent dark-text end ×0.95 fading with
luma is the one further gain (95.4713; ×0.925 95.4444,
×0.975 95.4381, whole-curve ×0.95 95.4656, light-end and
offset 0.285/0.315 refinements all worse).

Landed in the fork (`efrizalde/rune` `koko-aa-r15`
`447f8e0`, pin bumped): `HintedRgb` look hint
`Auto`→`None`, GPUI exponent ×(1−0.05·(1−luma)), stale
`// ABLATION B` comment removed. Full 48 frames, same
base, CI snaps vs `reference-4f45f35`: per-image mean
**95.5227 → 95.9000** (light 95.6271→96.1125, dark
95.4183→95.6875), 18-surface **95.9891 → 96.2714**
(dock 94.12→94.79). 44/48 frames better; regressions are
schedules −0.04/−0.15, onboarding-dark −0.01, tasks-dark
−0.02 (layer-heavy surfaces, grayscale `Hinted` fallback
unchanged). Eye-checked dock-editor light: clean, v1-like,
no breakage. Residual is now mostly layer-fallback
grayscale text + brand glyphs; LCD-in-layers remains the
known unmeasured lever (needs opaque-background blending
guarantees on the GPU path, not just headless CPU).

## LCD in layers (2026-12-27, lane aa-layers-r47): measured, not landed

The known unmeasured lever above, measured. Where the
fallback actually lives: smoothing is global per frame
(the mask is always the `HintedRgb` LCD mask); inside a
layer the CPU painter (`rune-cpu-boot` `raster/glyph.rs`)
used the mask's mean coverage because `by_channel`
required `depth == 0`, and the GPU renderer picks the
dual-source LCD pipeline only for the window target
(`draw_pipeline` `target: None`), grayscale
`lcd_gray` pipeline in isolated layers.

Two CPU variants in the fork (`efrizalde/rune`
`koko-aa-layers-r47`, off pin `447f8e0`), each measured
on CI snaps vs `reference-7d6028d`, baseline first
reproduced exactly (r46 merged CI 52036366103 snaps:
96.3334 mean / 96.0267 per-image):

- Opaque-gated (`bf83eb4`): per-channel blend in a
  layer only where the layer pixel already painted is
  opaque and non-additive — exact, compositing cannot
  change it. CI 52038055253 linux green (fmt/clippy
  `-D warnings`/test/snaps 109). Result: **zero pixels
  changed in all 109 snaps** (3 pal-detail frames
  differ only by the seeded scene's live clock,
  2:15→2:35). 48/48 reference frames byte-identical,
  96.3334 / 96.0267 unchanged.
- Ungated (`817196e`): per-channel blend in any
  non-additive layer, transparent pixels included
  (fringe bakes against nothing, composites with mean
  alpha — approximate, exact only on opaque bg).
  CI 52039241759 linux green. Result: 6/109 snaps
  change (pal-move 350px, pal-settings-chat-apps
  380px light / 453px dark, max channel diff 4 light /
  49 dark, plus the clock frames); **0/48 reference
  frames change**, 96.3334 / 96.0267 unchanged,
  schedules 96.6650 / onboarding 96.0100 / tasks
  96.9650 identical.

So layer-fallback text barely exists in the seeded
scenes: dialogs/popovers paint inline at depth 0
(already LCD), and the schedules/onboarding-dark/
tasks-dark regressions from the unhinted change were
not layer fallback — their text is not in isolated
CPU layers in these frames. LCD-in-layers is not a
parity lever for the reference set, and the ungated
variant's only effect is on non-reference pal scenes
with no v1 judge frame.

GPU: cannot gate on opaque background — dual-source
blending cannot read destination alpha, and no
layer-level opaque-bg guarantee exists in `LayerSpec`
(opacity/blend/blur only). Enabling GPU LCD in layers
would be the ungated approximation on Grope's device
for zero measured gain, and would diverge from the
CPU snaps either way. Not landed: pin stays
`447f8e0`, fork branch kept as the experiment record.
Revisit only if a reference frame with real isolated-
layer text appears, or upstream grows an opaque-layer
guarantee the GPU path can key on.

## Finer grid (2026-12-27, lane aa-sweep r47): landed

r46 audit (`docs/refs-r46.md`): residual is text
rasterization, sidebar ~16.6k bad px in every dark frame.
Re-sweeped the shipped `HintedRgb` params (unhinted,
±0.3px filter, GPUI exponent dark-end ×0.95 luma fade) on a
finer grid than r15, temporary env knobs in the fork
(stripped before landing), CI snaps (linux 52037584409 /
52039778317), Δ8/255 whole-frame, 16 text-dense frames
(sidebar, transcript, picker, dock editor/history,
terminal, find, settings-general, light+dark) vs
`reference-7d6028d` (koko pin = latest main at lane start).
Base reproduces r46 frame scores (sidebar 97.7755/97.6042,
dock-editor 95.0541/94.3086): mean **95.7256**
(light 95.8984, dark 95.5527).

Round 1, single knobs (mean / vs base / better-worse):

| variant | mean | Δ | frames |
| --- | ---: | ---: | --- |
| dark-end 0.965 | 95.7440 | +0.0184 | 8/8 |
| contrast 1.05 | 95.7429 | +0.0173 | 14/2 |
| offset 0.29 | 95.7388 | +0.0132 | 10/6 |
| contrast 1.025 | 95.7381 | +0.0125 | 14/2 |
| dark-end 0.9575 | 95.7373 | +0.0117 | 8/8 |
| light-end 0.98 | 95.7332 | +0.0076 | 7/9 |
| mid 1.03 | 95.7312 | +0.0056 | 8/8 |
| offset 0.295 | 95.7304 | +0.0049 | 9/7 |
| fade-pow 2 / 1.5 | 95.7290 / 95.7282 | +0.0034 / +0.0026 | 8/8 |
| light-end 0.99 | 95.7277 | +0.0021 | 5/11 |
| base (0.95, ±0.3) | 95.7256 | — | — |
| mid 1.015, fade 0.75/0.5 | ≤95.7254 | ≤-0.0002 | |
| whole-exp 1.005 / 0.995 / 0.99 / 1.01 | 95.7185 / 95.7177 / 95.7163 / 95.7074 | -0.0070..-0.0182 | |
| mid 0.985 / 0.97 | 95.7172 / 95.7159 | -0.0084 / -0.0097 | |
| dark-end 0.9425 / 0.935 | 95.7161 / 95.7117 | -0.0095 / -0.0138 | |
| offset 0.305 / 0.31 | 95.7063 / 95.6797 | -0.0193 / -0.0458 | 0/16 |
| light-end 1.01 / 1.02 | 95.6895 / 95.6849 | -0.0361 / -0.0407 | |
| contrast 0.975 / 0.95 | 95.6671 / 95.6580 | -0.0585 / -0.0675 | |

Contrast here = exponent deviation from 1 scaled
(`1 + c·(exp-1)`), distinct from whole-exponent scaling,
which loses both ways. Dark-end optimum moved up from
r15's 0.95 (refs moved since); offset optimum sits just
under 0.3, steeply worse above it.

Round 2, extensions + combos (same base/refs):

| variant | mean | Δ | light | dark | frames |
| --- | ---: | ---: | ---: | ---: | --- |
| **dark 0.965 + contrast 1.05** | **95.7560** | **+0.0304** | 95.9459 | 95.5661 | 13/3 |
| + offset 0.29 | 95.7537 | +0.0281 | 95.9557 | 95.5517 | 13/3 |
| dark 0.965 + offset 0.29 | 95.7506 | +0.0250 | 95.9622 | 95.5391 | 8/8 |
| dark-end 0.98 / 0.9725 | 95.7490 / 95.7462 | +0.0235 / +0.0206 | | | |
| all five knobs | 95.7458 | +0.0202 | | | 11/5 |
| contrast 1.05 + offset 0.29 | 95.7448 | +0.0192 | | | 14/2 |
| contrast 1.075 | 95.7429 | +0.0173 | | | 12/4 |
| fade-pow 4 / 3 | 95.7416 / 95.7346 | +0.0160 / +0.0090 | | | |
| dark 0.98 + contrast 1.075 | 95.7382 | +0.0126 | | | 11/5 |
| dark-end 0.99 / 1.0 | 95.7374 / 95.7366 | +0.0118 / +0.0111 | | | |
| offset 0.2875 / 0.285 / 0.28 | 95.7340 / 95.7275 / 95.7110 | +0.0084 / +0.0019 / -0.0145 | | | |
| contrast 1.05 + light 0.98 | 95.7328 | +0.0072 | | | 12/3 |
| contrast 1.10 / 1.15 | 95.7314 / 95.7027 | +0.0059 / -0.0229 | | | |
| mid 1.045 / 1.06, light 0.97 / 0.96 | ≤95.7307 | ≤+0.0051 | | | |

Landed the pair only (`efrizalde/rune` `koko-aa-r47`
`8ed148e`, pin bumped): exponent
`(1 + 1.05·(base-1)) · (1 - 0.035·(1-luma))`, offset stays
±0.3 (combining 0.29 gains light, loses dark, worst
dock-editor-dark -0.080 vs -0.033 for the pair; shader
untouched). Per-frame Δ vs base: sidebar +0.053/+0.024,
transcript +0.080/+0.023, picker +0.088/+0.014,
dock-editor +0.008/-0.033, dock-history +0.032/+0.048,
terminal +0.079/+0.015, find +0.056/+0.021,
settings-general -0.017/-0.006. Eye-checked sidebar-dark:
clean, v1-like. Landed pin re-measured whole-set from
its own CI snaps (linux 52041578187, success; subset
reproduces 95.7560 exactly): 48-frame per-image
**96.0463** (3.9537 behind), 18-surface **96.3490**
(3.6510 behind) vs r46 merged 96.0267 / 96.3334 —
+0.0196 / +0.0156. Small, measured-positive. Residual
remains glyph phase/AA vs v1's
rasterizer plus layer-fallback grayscale. Literal 100
still unreachable. Not release-ready: unsigned, no device
test.
