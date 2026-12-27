# Find+projects parity r53 (vs v1 7d6028d)

Lane `feat/findproj-r53` off origin/main `4ac3d56`
(r52 merged 96.4069/96.0898 vs koko `7d6028d`,
find 95.5400, projects 95.6700). Koko main
re-verified `7d6028d` = pin = refs, no chase.
Baseline re-measured Δ8 whole-frame from merged
CI 52111425417 snaps: find 95.7127/95.3729,
projects 95.8398/95.5024 (light/dark), matching
the r52 measure at 2dp. Eye-checked both
surfaces light+dark crops vs refs: panel/menu
bounds, fills, field fills, active-row fill,
row ink bands and menu edges already exact;
residual is mostly shared sidebar/transcript
text AA (sidebar ~93.1, transcript ~94.2
region scores inside both frames).

## Landed

- Find-bar header glyphs at v1 artwork. Audit
  vs v1 source at the pin (`find/FindBar.tsx`,
  `kit/SearchField.tsx`, `motion/actionGlyphs.ts`,
  `nav/glyphs.ts`, `icons/artwork/line.ts`,
  `icons/current.ts`): prev/next are Line
  `chevron-up`/`chevron-down` (M6..18, stroke
  1.75), close/clear are identity `cancel-01`
  (Current set in every pack, M6..18, stroke
  2.66), field lead is Line `search-01`
  (circle c10.5 r7, stroke 1.75). Rune painted
  the shared marks instead: chevrons M5.5..18.5
  stroke 2.1/2.6 (10px ink vs ref 8px), X
  stroke 2.1 (8x8 ink vs ref 10x10), SEARCH
  c11 r6.5 stroke 2.1/2.4. Local `FIND_*`
  glyphs in `src/rest.rs`; shared
  CHEV_D/X/SEARCH untouched for other
  surfaces. Icon ink alphas already matched
  ref cores (0.55 buttons, 0.34 search lead).
- Projects add menu audited, no code change:
  copy is v1 `GROUP_COPY` verbatim (ellipsis
  glyph, not three dots), icons are Line
  `folder-01`/`folders` stroke 1.75 at dim
  0.8 (= v1 `ink(t,0.8)`), desc ink
  dim 0.44/0.42 vs v1 `muted(t,0.72)` =
  0.431/0.418, menu bounds/fills/edges exact.
  First desc line sits +1px vs ref while the
  second item aligns — fractional row-height
  accumulation, not a geometry constant;
  v1 gap1 would misalign the second item.

## Measured

CI 52116402462 green (linux fmt + clippy
`-D warnings` + test + gates + snaps, windows
success) at `f896562`; Δ8 vs `7d6028d` refs
from its snaps artifact:

- find light 95.7127 -> 95.7255 (+0.0128,
  -135 bad px), dark 95.3729 -> 95.3827
  (+0.0098, -103 bad px); surface mean
  95.5400 -> 95.5541.
- projects light/dark unchanged
  95.8398/95.5024 (no paint change claimed).

Local build/gate blocked by disk quota on the
shared VM (os error 122 in every target dir);
gate evidence is CI above.

## Owed

- Residual on both frames is the shared
  text-AA floor (sidebar/transcript/composer
  inside the frame), plus find result-row
  ink weight in dark; no further surface-local
  layout/ink/fixture gap found this round.
- Projects first-desc +1px phase (above);
  sidebar header icon ink (checks/filter/
  trigger rest cores darker than ref) is
  shared sidebar territory, not this lane.
- Not release-ready: unsigned, no device test.
