# Settings r42: window material real (vs koko `6b5042c`)

Base `4f67de0`, branch `feat/set-r42`.

## Audit (owed list)

- Shortcut recording: Keyboard pane is a static 8-chord
  list; v1 `Keyboard.tsx` + `nav/keybindings.ts` (record,
  validate, conflict replace, press-to-find, dropped
  warning, persist) wholly owed.
- Popover selects: `select()` cycles on press repo-wide
  in Settings (26 call sites); the picker-menu popover
  is owed.
- Material: segmented hardcoded Solid, its patch went
  nowhere (no daemon field, no file), Advanced row dead
  with a hardcoded `Contrast 0%` summary. **This slice.**
- Icon real: 3 invented cards (Anime/Kubai/More) patch
  `icon_set` nowhere; v1 `IconPacks.tsx` is six
  predownloaded sets + downloadable packs with
  download/update/delete. Owed.
- Storage reset: no Reset Koko section; v1
  `FactoryReset.tsx` two-step type-`reset` dialog +
  `shell/factoryResetRun.ts` erase/restart owed.

## Became real

- `VariantMaterial` model ported from v1
  `platform/translucency.ts`: `normalizeVariantMaterial`
  (clamp/round, legacy shared `contrastBoost`,
  `lastContentOpacity` 100 fallback, blur/surface null),
  `migrateWindow` (v3 / v2 single-opacity / unversioned
  glass switch / defaults), `defaultVariantMaterial`
  per platform (translucent sidebar-only macOS/Windows,
  solid sharp defaults on Linux), `advancedDefaults` /
  `isAdvancedDefault`, `SURFACE_DEFAULT` 55/70.
- Hydrated live in `load_appearance` from
  `appearance.json` `window.dark/light`; every edit
  rewrites the v3 file (`{version, theme, window}`,
  siblings preserved, temp+rename) like v1
  `setWindowMaterial`. Seeded scenes keep the solid
  reference state, so parity snaps do not move.
- Appearance > Window material paints the held choice
  per Dark/Light variant; Sidebar only switch appears
  while translucent with v1 remember/restore content
  opacity; Advanced disclosure toggles per variant with
  the real collapsed summary (`Contrast x% · Sidebar ·
  Content · Surface`); open rows are Contrast slider +
  Reset, Sidebar/Content/Surface opacity sliders
  (surface held while Sidebar only, v1 copy), and Reset
  to defaults disabled at the defaults. Sliders save on
  drag (v1 previews, commits on release; same end
  state).

## Left

- Native backdrop: macOS vibrancy / Windows DWM
  mica-acrylic-clear / blur radius rows and the actual
  translucent window paint have no Rune substrate yet;
  the choice persists and the Window row copy already
  says the window itself stays solid on this system.
  Contrast boost likewise stored, not yet applied to
  token paint.
- Save failure keeps the shown value + stderr (theme
  pick behaviour); v1 reverts and toasts.
- Shortcut recording, popover selects, icon packs,
  factory reset: still owed, audited above.
