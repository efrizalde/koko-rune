# v1 delta `5c88952` -> `8b581ff` (v0.4.4, theme studio)

Audited 2026-12-24 via GitHub compare API:
`5c889523ed4f3dfa008d4b44fd1492c7cb88a2c1` ->
`8b581ff47460bc4f7a1307dbdbca21e2eaa9c5f4` (koko main,
merge PR #1715, 2026-12-24T09:12:48Z; re-verified main
at lane start 2026-12-24 16:52 WIB). 4 commits
(467975d, 184f809, 88e5219, merge 8b581ff), 44 files,
all under `apps/gpuix/src/`. No daemon, wire, seed-shape
or version change — version stays 0.4.4, so seed strings
do not move and the bundled kokod is functionally
identical (pin still moves with the refs).

Theme studio (desktop): color themes, custom themes and
window backdrops.

- New: `background/` (LiveCanvas, WindowBackground,
  assets, liveEngine, model), `settings/BackgroundSettings`,
  `settings/ColorField`, `settings/ThemePicker`,
  `settings/ThemeStudioSheet`, `settings/appearancePages`,
  `theme/` (catalog, extractPalette, importExport, store,
  syntax).
- Changed seeded-adjacent surfaces: `settings/Appearance`
  (+119/-49), `settings/SettingsScreen`, `settings/sections`,
  `settings/ComposerStyle`, `settings/controls`, `theme.ts`
  (+86/-23), `shared/lib/kit/theme/theme.logic`,
  `theme.seed.generated`, `App.tsx`, `Draft.tsx`,
  `nav/Palette.tsx`, `kit/controls`, `ui.tsx`,
  `transcript/kit`, terminal palette, syntax palette,
  window material/translucency.
- Follow-ups: import errors worded with the shared problem
  sentence (184f809); version 2 content restore value kept
  on Linux (88e5219).

Porting split: this lane is pin/refs/re-measure only.
Theme-studio UI (appearance pages, theme picker/studio
sheet, background settings, live backdrops, catalog/store
logic) is the parallel port lane's work, not ported here.
No trivial string/version delta exists to port in this
lane. Expect settings-appearance (and any default-theme
token shift) parity to drop against the new refs — that
drop is real and reported per-surface in
`docs/refs-8b581ff.md`, not smoothed over.
