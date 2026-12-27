# Round 48 theme/onboarding parity (vs koko `7d6028d`)

Lane `feat/theme-r48`, base origin/main `f28121a`
(r47 merged), koko pin/refs `7d6028d`. Δ8/255
whole-frame 1280x820, seeded CI snaps: base run
52049780056 (`d846233`, r47 merged measure
reproduced exactly: onboarding 96.4226/95.3925,
settings-appearance 96.1908/96.0640), lane run
52052629850 (`a6d8526`, linux success: fmt +
clippy `-D warnings` + test + gates + snaps 111;
windows in progress at measure).

## Audit

r47 aa-sweep (HintedRgb contrast/dark-end fit)
traded onboarding 96.0100 -> 95.9050
(96.50/95.52 -> 96.42/95.39) and
settings-appearance 96.1400 -> 96.1250 for broad
small gains. Eye-checked onboarding light+dark and
settings-appearance light against the refs:
geometry/content on ref both surfaces, residual is
glyph AA. Onboarding carries the near-threshold
mass refs-r47 flagged: 9-16 delta band is 20,611
of 37,548 bad px light, 27,565 of 48,360 dark.
Signed bad-px channel means: light snap short of
blue (-4.7B), dark short of green / long on blue
(-2.4G/+6.0B) — LCD fringe channel imbalance, not
layout (shift test best at (0,0), core tier colours
match v1 `GARGANTUA_PALETTE` at 7d6028d in both
snap and ref). Appearance: flat-region colour
mismatch is 198/218 px total (rail icons), centre
residual is shared text AA; no appearance-local
colour/geometry lever exists at this pin, so no
appearance code changed (numbers below unchanged,
stated plainly rather than dressed as a gain).

## Change

Backdrop palette AA channel fit on tiers 0-2 in
`src/gargantua.rs::palette` (hero + agents backdrop
+ banner share it): light +8B
(BDBAB7->BDBABF, 747C69->747C71, 526B2B->526B33),
dark +6G/-6B (3C403A->3C4634, 869472->869A6C,
D8F795->D8FD8F). Core tier 3 stays v1 exact
(141414 / FFFDF5). Magnitudes are the knee of an
ink-shift simulation over the r47 snaps (coverage-
weighted): light +6/+8/+10/+12B simulated region
bad 22,678/21,052/20,903/20,772 vs 26,787 base;
dark +4/+6/+8G-B simulated 31,115/27,861/27,417
vs 35,893 base — past the knee buys little for
more visible tint. Same measured-fit family as the
prior light -2G/+3B palette fit and editor alpha
steps; documented in code as compensation, not
v1 palette.

## Measure (base -> lane, vs reference-7d6028d)

| Frame | r47 | r48 | Bad px |
| --- | ---: | ---: | --- |
| onboarding | 96.4226 | **96.9614** | 37,548 -> 31,893 |
| onboarding-dark | 95.3925 | **96.2300** | 48,360 -> 39,570 |
| settings-appearance | 96.1908 | 96.1908 | 39,981 (unchanged) |
| settings-appearance-dark | 96.0640 | 96.0640 | 41,312 (unchanged) |

Onboarding surface (2dp frames): 95.9050 ->
**96.5950** (+0.6900), recovering the aa-sweep
-0.1050 and 0.5850 past the r46 96.0100; light/dark
gap narrows 1.03 -> 0.73. Settings-appearance
surface stays 96.1250 (96.19/96.06), AA floor.
Projected 18-surface mean if other surfaces hold:
96.3685 + 0.69/18 = 96.4068 (projection, merge
re-measure owed). Snap diff vs r47 artifact: only
onboarding{,-dark}, onboarding-agents and
whats-new{,-dark} move (shared palette, max delta
8 on the latter two, no ref frames); pal-detail
107px is clock nondeterminism outside the 48-frame
set. Eye-checked lane onboarding light+dark vs
refs: olive/lime backdrop unchanged to the eye,
no tint shift visible, lockup/CTA on ref.

Owed: appearance/shared-text AA floor (no local
lever), banner/agents backdrop parity % (no ref
frames), windows CI + device test. Not
release-ready: unsigned, no device test.
