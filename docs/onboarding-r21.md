# Onboarding parity r21 (vs koko `04b022b`)

Base `origin/main` `acf9bda`, branch `feat/onboarding-r21`.
Latest efrizalde/koko main re-verified `04b022b` (v0.4.5)
at lane start; all numbers vs `parity/r5/reference-04b022b/`
onboarding refs, Δ8 whole-frame 1280x820, local seeded
snaps (baseline reproduced the r20 CI measure exactly:
87.5686 / 87.2253).

## Diagnosis (measured before changing anything)

The r20 eye-check blamed mono glyph raster. It was
mostly cell phase:

- Glyph-component matching (2,143 pairs light): dx = 0
  everywhere, dy = 0 at y0 growing +1px per ~80px to
  +5px at y400. Ours painted the backdrop at the source
  line height 15.2; v1's GPUIX paints it rounded to
  whole px — a 15.0 pitch. Grid math (cols/rows/aspect)
  keeps the source 15.2, only the paint rounds.
- Hero lockup sat 4px high: the shared `ghost` is
  kit-md (h28, px10, 13px); v1 Hero uses kit ghost sm
  (h24, padX 8, 12/500 lh16, radius 8, ink 68/70%).
  Bottom-anchored, the 4px height diff shifted logo,
  headline, subline and CTA all up 4.
- Caption was left-anchored at an assumed 190 width,
  57px left of the ref. v1 pins it right 24 / bottom 18.
- Scrim was a hard-edged 920x360 stadium at alpha 0.82.
  v1 is a radial-gradient SVG, 860x390 at left 210 /
  bottom 22, centre (50%, 54%), alpha 0.94 -> 0.72 at
  56% -> 0. Alpha fitted per radius bin from the refs
  composites ~1.15x the nominal stops.
- Not wrong: ramp, tier palette, camera, font family
  (v1 mono is Geist Mono too, platform/fonts.ts),
  fringe share (|R-B|>25: 4.15% ours vs 4.12% ref
  light, 5.16% vs 5.15% dark). Mono weight is not a
  lever: only GeistMono-Regular is embedded, weight
  450 paints byte-identical snaps.

## Changes

- `src/gargantua_paint.rs`: paint line height rounded
  to whole px in `layers_el` (backdrop 15.2 -> 15.0,
  block 12.8 -> 13, banner 8.6/9.2 -> 9; grid math
  unchanged). Agents backdrop shares the paint path.
- `src/onboarding_hero.rs` (split out of onboarding.rs,
  which crossed the 800-line ohmyrust ceiling): hero
  ghost-sm buttons, caption right-pinned, radial scrim
  as 28 stacked ellipse layers cumulating to the v1
  profile at the measured 1.15 effective alpha
  (1.08/1.11/1.22 and radii x0.95 all measured lower
  on at least one theme; nominal profile alone was
  light-negative, so not kept as-is).

## Parity (Δ8 vs 04b022b refs)

| step | light | dark |
| --- | ---: | ---: |
| before (r20) | 87.5686 | 87.2253 |
| + pitch round, caption | 94.9360 | 94.0707 |
| + ghost sm | 95.9029 | 95.0594 |
| + radial scrim | **95.9248** | **95.1077** |

Onboarding surface 87.4000 -> **95.5163** (+8.1163).
Projected 18-surface mean if other surfaces unchanged:
95.7513 + 8.1163/18 = **96.2022** (not re-measured;
per-image projected 95.5208 -> 95.8591). Onboarding is
no longer the worst surface; dock (94.8293 at r20) is.

Eye-checked light/dark/agents side-by-side vs refs:
disk, lockup, CTA, ghost row and caption land on the
reference (bboxes exact to 1px), scrim soft with no
hard edge, no placeholder UI.

## Residual

- Dense disk centre (x320-480: 91.3 light / 89.1 dark)
  and headline band (y550-650 ~92): glyph raster/AA
  phase at Δ8, same ceiling as other text surfaces
  (docs/text-aa.md). Dark trails light by 0.82.
- Scrim is a stacked-ellipse approximation (Rune has
  no radial gradient fill at the pin); profile fitted,
  not exact gradient paint.
- Banner/block paint rounding is by the same rule but
  unmeasured (no host surface mounts them yet).

## Gates

- `cargo fmt --check` clean
- `cargo clippy --workspace --all-targets -- -D warnings` clean
- `cargo test --workspace`: 296 + 11 passed, 0 failed
- ohmyrust audit --changed: 0 errors (2 pre-existing
  main.rs warnings)
- Local build needed stale merged-lane target dirs
  deleted for disk quota (dockr12/theme-port/pin49f);
  built into worst-r19's target dir. Main checkout and
  src/dock.rs untouched.

Not release-ready: unsigned, no Grope device test.
