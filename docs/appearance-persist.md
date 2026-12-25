# Appearance persistence (r33)

Audit vs efrizalde/koko `3a8730e` (latest main at lane
start; rune pin still f568c48, chase is a parallel lane).
The Light/Dark/System choice flipped locally and recorded
an `appearance=…` patch that reached neither the daemon
doc nor any file: pick Dark, relaunch, back to Light.
System also resolved to Light unconditionally, and the
fresh default painted Light where v1 defaults to System.

## Record (v1 judge)

- `settings/appearance.ts`: choice persists per
  environment in `appearance-<hash>.json`,
  `{version: 3, theme, window: {dark, light}}`, written
  on every `setAppearance`; siblings spread, so a theme
  pick keeps the window-material section. `migrate`
  keeps only explicit `light`/`dark`; missing, corrupt,
  or unknown reads as `system`, the fresh default.
  Nothing is written until the first pick.
- Writers: settings Appearance cards + "Use {variant}
  theme" (`Appearance.tsx`), palette toggle
  (`nav/Palette.tsx`), onboarding style scene
  (`onboarding/StyleScene.tsx`) — all `setAppearance`.
- Resolution: `resolvedAppearance` — explicit pick as
  is; system through the OS. Launch value from
  `platform/launchVariant.ts`: `KOKO_APPEARANCE` forces,
  macOS `defaults read -g AppleInterfaceStyle`, other
  platforms `gsettings … color-scheme` `prefer-dark`
  (on Windows that spawn fails, so system launches
  light). macOS then polls `NSApp.effectiveAppearance`
  live (`shell/appearance.ts`); no other platform does.
- Write failure throws; callers toast "Couldn't save
  the theme."

## Port

- `appearance.json` beside `device-prefs.json` in the
  own KokoRune data dir (one environment, so no hash
  suffix), v3 shape: theme picks write
  `{version: 3, theme}` preserving siblings such as a
  future `window` section, temp file + rename. Seeded
  scenes/tests have no path and write nothing.
- `Settings::load_appearance` (live setup only) applies
  the migrate rule and returns the resolved mode;
  `Settings.theme` default is now System (2), matching
  v1 and the seeded settings scenes, which already
  pinned 2 explicitly.
- All three writers persist through
  `patch("appearance", …)`: settings cards, palette
  toggle, onboarding mode segmented. System picks
  resolve through the launch-variant probe instead of
  hard Light.
- Save failure logs to stderr like the device-prefs
  write-through; the v1 toast is owed with a toast
  surface.

## Owed

- Live macOS system-appearance poll (OS switch while
  running); no Rune seam used yet.
- Window material model (`window` section): the
  Solid/Translucent segmented still records only and
  always paints Solid — separate slice, its file shape
  is preserved here.
- Icon-set choice (`koko.iconSet`, shell persist):
  rune's pack rows (Anime/Kubai/More) don't match v1's
  six predownloaded sets and glyphs don't switch, so
  persisting the pick alone would fake it.
- Theme cross-fade (`motion/themeFade.tsx`).
