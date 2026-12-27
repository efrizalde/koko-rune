# Round 49 theme/onboarding: composer style paint (vs koko `7d6028d`)

Lane `feat/theme-r49`, base origin/main `53e4a79`
(r48 merged: onboarding 96.5950, appearance 96.1250),
koko pin/refs `7d6028d` (latest re-verified at lane
start). Behaviors-r48 §3 slice: "Composer style shape
persists; flat/legacy + translucent paint effect owed."

## Audit

The pick was real end to end except paint:
`composer_style` (0 attached / 1 flat / 2 legacy) and
`composer_translucent` persist from onboarding +
Settings and reload from the prefs doc, but nothing in
`composer()` read either — every shape painted the
attached pill + hanging tab, and the translucent switch
changed no pixel. v1 judge read as text at `7d6028d`:
`composer/surface.ts` (`COMPOSER_SHAPES`,
`useComposerSurface`, radius 14, tint/frostMenu fill),
`Composer.tsx` (legacy card radius 19.2 / 14 compact,
padding 14/8/16/16, border ink 0.052 dark / 0.076
light, add+send+permission in the footer inside the
card, legacy placeholder + `muted(0.4)`, minRows 2;
flat = all-corner pill + plain footer, tab paddingLeft
4, no tab fill), `platform/translucency.ts` (frostMenu
recipe dark rgb(46,46,46) 0.66 / light white 0.72,
Surface-opacity scale over 55/70, cap 1).

## Change (`src/main.rs::composer` only)

- Flat: pill corners all 14, footer tab plain
  (transparent, no border, radius 14, pl 10/pr 6 —
  our tab contents keep their attached offsets).
- Legacy: one card — pill paints the card top
  (radius 19.2, 14 narrow; padding 14/8/16/16; border
  ink 0.052/0.076; no shadow), strip paints the card
  bottom (same fill/border, bottom corners, h 46 with
  pb 10, pl/pr 6, gap 4); add, permission and send
  move into the footer; editor minRows 2, mb 0, legacy
  placeholder copy at `muted(0.4)`. Chat-only (Pal)
  legacy keeps add/send in the editor row (v1
  `chatOnly`) with the legacy radius/padding/border.
- Translucent: `composer_fill` — solid unless the pref
  is on and something can show through (window material
  translucent or an active window backdrop; Rune has no
  backdrop-blur substrate, so the alpha tint paints
  over what is under it instead of blurring it, stated
  in code). Whole-window glass (material translucent,
  not sidebar-only) takes the frostMenu recipe scaled
  by Surface opacity; otherwise v1's tint
  rgba(49,49,50,0.82) dark / rgba(255,255,255,0.86)
  light. Pill + attached tab + legacy card share it.
- Attached + solid material + no backdrop (every seeded
  parity scene) paints exactly as before: same
  geometry, same solid fill, same tab/overlay.
- Seeded `composer-flat{,-dark}` +
  `composer-legacy{,-dark}` scenes (seed_composer +
  style) added to CI snaps; no v1 ref frames, no Δ8
  claimed for them.

## Proof

- Unit `composer_fill_translucent_gates`: pref-off and
  nothing-underneath stay solid; backdrop/sidebar-only
  tint alphas 0.86/0.82; frostMenu 0.66 default,
  0.36 at surface 35 light, cap 1.0 at 100 dark.
- Frame `composer_shapes_place_footer_controls`:
  attached/flat add+send in the editor row, permission
  in the tab below; legacy add/send/permission in the
  footer below the editor.
- CI 52071891245 (`7db7d31`) linux green: fmt +
  clippy `-D warnings` + test (both new tests) +
  gates + snaps incl. the 4 new scenes; windows in
  progress at record. Local ohmyrust audit 0 errors
  (101 warnings, pre-existing classes; the first
  `composer_fill` bool-param warning was refactored to
  the `ComposerUnderlay` enum).
- Δ8 no-regression vs reference-7d6028d from the lane
  snaps, exact r48 reproduction: onboarding
  96.9614 / 96.2300 (31,893 / 39,570 bad px),
  settings-appearance 96.1908 / 96.0640
  (39,981 / 41,312), composer-draft 97.9948 /
  97.7819. Surfaces stand: onboarding 96.5950,
  appearance 96.1250.
- Eye-checked lane `composer-legacy` +
  `composer-flat-dark` snaps: legacy is one card with
  footer controls inside, flat all-corner pill over a
  plain footer, no tab slab.

Owed: Settings Composer-style preview cards (v1
`settings/ComposerStyle.tsx` three shape cards; ours
is still a 2-way segmented row painting legacy as
Flat — settings lane surface), backdrop blur proper
(substrate), delivery pill placement in legacy,
contrast catalog values + image backdrop paint (§3
rest), windows/device test. Not release-ready:
unsigned, no device test.
