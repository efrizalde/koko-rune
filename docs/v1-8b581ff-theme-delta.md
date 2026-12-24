# v1 theme-studio delta `5c88952..8b581ff` (audit only)

Latest `efrizalde/koko` main re-verified 2026-12-24 ~16:25 WIB:
`8b581ff47460bc4f7a1307dbdbca21e2eaa9c5f4` (merge PR #1715
`feat/theme-studio`). It has not moved past the brief. This lane
audits only; it does not move the refs/kokod pin, capture refs, or
change code. koko-rune `origin/main` at audit time `0238e8f`, its
refs/kokod pin still `4f45f35`; the `5c88952` pin lane
(`feat/pin-5c88952-finish`) is separate and untouched here. Any
parity number quoted elsewhere against `4f45f35`/`5c88952` refs is
not a number against `8b581ff`.

Delta shape: 4 commits (`467975d` feat, `184f809` import-error
wording, `88e5219` Linux v2 content-restore fix, `8b581ff` merge),
45 files, +4804/-156, **every file under `apps/gpuix/src/`**
(desktop client). No daemon, protocol, store-schema, or
`koko-protocol` file is in the compare (verified from the file
list, not assumed): bundled kokod and the daemon RPC surface are
unaffected by this delta. When the coordinator moves the pin past
`5c88952` to `8b581ff`, the bundled-kokod rebuild is a pin-chase
formality, not a protocol change; no new RPC, no seed-shape change
is implied by these commits. All new persistence is client-local
files (below), in the same config dir the appearance prefs already
use, so a future port must keep koko-rune's own identity/data dir
separation: read/write `theme-studio.json`, `themes/*.json`, and
saved background images under koko-rune's config dir, never v1's.

## What the user sees now in v1

### Appearance settings restructure (moves existing surfaces)

- Settings › Appearance gains a page segmented control under the
  heading (`settings/appearancePages.ts`, `SettingsScreen.tsx`):
  All / Theme / Background / Interface / Workspace. Default page
  is Theme; settings search/deep links resolve a section to its
  page (`appearancePageFor`). The old single scroll is now split:
  Theme = light/dark/system cards + Window material + Color theme
  picker; Background = the new backdrop page; Interface = icon
  set, interface size, panel motion, privacy; Workspace = composer
  style, transcript density, reading, panels, editor, diffs.
- Theme cards shrink 112px -> 64px and now paint from the
  *resolved* per-variant theme seeds (surface/ink/accent), so a
  custom theme recolors the Light/Dark/System previews; the
  System card is a hard light/dark split at ~28%.
- The two stacked "Dark theme"/"Light theme" window-material
  sections collapse into one "Window material" section with a
  Dark/Light segmented toggle in the header, "In use now" or a
  "Use {variant} theme" button, and a new status line when a
  window-scope background is active ("Your active window
  background handles the backdrop while enabled."). Section ids
  `dark-theme`/`light-theme` are gone, replaced by
  `window-material`, `color-theme`, `background-canvas` in the
  settings search index (`sections.ts`), plus 14 new searchable
  background controls and a `translucent-composer` control entry.
- "Translucent composer" moves out of Transcript into Composer
  style as its own card row (same switch/testId). Reading section
  reorders message-column rows first; autosave Delay row dims when
  autosave is off. Default sidebar opacity for translucent
  material drops 90 -> 80 (`platform/translucency.ts`), and the
  v2-migration content-restore value is fixed on Linux
  (`88e5219`): a saved opacity of 100 restores 90, only a missing
  value takes the platform default.

### Color themes (`theme/catalog.ts`, `settings/ThemePicker.tsx`)

- New "Color theme" section: per-variant (Dark/Light toggle)
  preset grid with category filter All / Koko / Editor / Minimal
  / Custom, swatch previews, active mark, and hover actions
  Customize (built-in) / Edit (custom). Import theme and Create
  theme buttons in the section header.
- Catalog: 6 signature definitions (Koko Carbon dark / Koko Bone
  light as the default `koko` id, Koko Lime Light, Koko Pitch,
  Koko Mono, Koko Mono Light) plus the pre-existing
  `CODE_THEME_OPTIONS` seed catalog promoted to full chrome themes
  (Absolutely, Ayu, Catppuccin Mocha/Latte, Codex, Dracula,
  Everforest, GitHub, Gruvbox, Linear, Lobster, Material, Matrix,
  Monokai, Night Owl, Nord, Notion, One, Oscurange, Proof,
  Raycast, Rose Pine Moon/Dawn, Sentry, Solarized, Temple, Tokyo
  Night, Vercel, VS Code Plus; minimal category = Linear, Vercel,
  Raycast, Notion, Proof, Codex, Absolutely). Active theme id is
  stored per variant, so dark and light can run different themes.
- A non-default theme re-seeds the whole chrome: surface/ink/
  accent/contrast/fonts/semantic colors flow through
  `buildThemeCssVariables` (`theme.ts`), and derived ink/accent/
  on-accent/ghost/check/radio/send/switch colors are computed
  with WCAG contrast floors (`kit/controls.ts`, `catalog.ts`
  color math: luminance, contrast, mix, ensureContrast, HSL).
  The default Koko theme keeps the exact old hardcoded values
  (`isDefaultKokoTheme` fast path), so default-appearance frames
  should not shift except where noted above.
- Syntax and terminal follow the theme: curated 9-slot syntax
  palettes (fg/comment/keyword/string/constant/entity/fn/tag/
  invalid) for catppuccin, tokyo-night, dracula, rose-pine,
  gruvbox, nord, everforest, solarized, night-owl, ayu, monokai,
  matrix, one, github (`theme/syntax.ts`), derived slots for
  other/custom themes, fed into native diff syntax
  (`native/syntaxPalette.ts`, still contrast-floored 4.5:1 / 7:1)
  and a derived ANSI terminal palette (`terminal/palette.ts`
  override; OSC 4/10/11/12 report it).

### Custom themes: studio, import/export, extraction

- Theme studio sheet (`settings/ThemeStudioSheet.tsx`, hosted by
  SettingsScreen): name, base mode Dark/Light, color fields
  Background / Text / Accent / Added-Diff+ / Removed-Diff- /
  Highlight (`settings/ColorField.tsx`, hex entry + swatch),
  contrast slider with WCAG grade (AAA/Low), live preview
  (preview state in the store, cleared on close), save, delete,
  copy share code. Import sheet: paste text or choose a file,
  name override, errors worded via the shared problem sentence
  (`184f809`).
- Persistence (`theme/store.ts`): `theme-studio.json` (version 1:
  `activeThemeIds` per variant, `backgrounds` per variant) plus
  one JSON file per custom theme under `themes/`; atomic writes,
  tolerant parse (bad files skipped, name/id sanitized, syntax
  slots hex-validated). Separate from `appearance.ts` so its v3
  schema is unchanged.
- Import/export (`theme/importExport.ts`): share strings with
  `koko-theme-v1:` prefix (theme + optional background), and
  importers for koko, Codex, VS Code, Zed, Ghostty, and base16
  theme text.
- Palette extraction (`theme/extractPalette.ts`): derive
  surface/ink/accent/semantic seeds from image pixels (incl. a
  PNG decoder), from a gradient, or from a live preset — used to
  seed a custom theme from the chosen background.

### Window backdrops (`background/`, `settings/BackgroundSettings.tsx`)

- New Background page, per variant: Backdrop type None /
  Gradient / Image / Live; Show in Sidebar / Whole window /
  New chat (draft); gradient presets (4 per variant: Koko Lime
  Glow/Mist, Obsidian Mist/Bone Horizon, Forest Night/Morning
  Sage, Dusk Ember/Paper Apricot) with angle + start/end(/mid)
  custom colors; image import (copied into Koko storage, max
  25 MB each, 100 MB quota, png/jpg/jpeg/webp/bmp/svg), saved
  image list with delete, fit Cover/Contain/Stretch; live
  presets (Lime Aurora, Carbon Mesh, Liquid Ink, Deep Nebula,
  Warm Dusk, Agent Pulse) with motion speed, intensity, React to
  agents, Pause in background; backdrop blur and readability tint
  (scrim) sliders, with a low-tint contrast warning.
- Rendering: `WindowBackground`/`DraftBackground` layers in
  `App.tsx`/`Draft.tsx` gated by `effectiveWindowState`
  (background kind/scope vs window material vs accessibility:
  Reduce Transparency / Increase Contrast hide backgrounds, with
  an explanatory note in settings). Live backgrounds render a
  64x36 software frame (`background/liveEngine.ts`, tested) on a
  canvas, agent-reactive presets pulse with agent state;
  image backgrounds decode frames via `useImageFrames`.
  Sidebar-scope and draft-scope are separate from whole-window.
- Command palette (`nav/Palette.tsx`) gains a Themes group:
  one `Theme: {name}` item per theme for the current variant
  (swatch icon, Active meta), `Live background: Koko Lime
  Aurora`, and `Clear background` when a background is set.

## What koko-rune already has (at `0238e8f`)

- Light/Dark/System selection with 112px preview cards, both
  variants' window-material sections stacked in-use-first
  (`src/settings.rs` Appearance, `settings.theme` 0/1/2), Solid/
  Translucent + Advanced row, icons/interface/transcript/
  reading/editor/diff sections in one scroll. This is the
  pre-delta v1 layout: correct against `5c88952` refs, stale
  against `8b581ff`.
- Hardcoded two-variant token set (`Tokens::of(Mode)` in
  `src/main.rs`): frame/sidebar/content/composer/text/ink/accent
  (dark lime `#D8F795`, light blue `#0169CC`) etc. No theme
  definition type, no per-variant theme id, no seed->tokens
  derivation, no custom-theme or background persistence, no
  backdrop layer in the shell or draft, no Themes palette group
  (palette has the single Toggle theme item, `src/rest.rs`).
- Client config-dir resolution exists (`src/copy_file.rs`,
  `KOKO_CLIENT_CONFIG_DIR`), which is where the new client-local
  files belong when ported.

## Port slices owed, priority order

1. **Appearance restructure + default-frame parity.** Page
   segmented control (All/Theme/Background/Interface/Workspace),
   section regrouping, 64px seed-painted theme cards, single
   Window material section with variant toggle, translucent-
   composer move, reading reorder, autosave dim, sidebar-opacity
   default 80, settings search ids/keywords. This is what the
   `8b581ff` settings-appearance ref will show even with the
   default theme, so it gates the next refs recapture.
2. **Theme model + catalog + token derivation.** Port
   `catalog.ts` definitions/seeds and the seed->chrome derivation
   (or a measured equivalent) into Rust: `Tokens` built from a
   theme definition, default-Koko fast path byte-identical to
   today's tokens, per-variant active ids persisted in
   `theme-studio.json` under koko-rune's config dir. Include the
   color math (mix/contrast/on-accent) the controls derive from.
3. **Theme picker UI.** Color theme section: variant toggle,
   category filter, preset grid/swatches/active mark,
   Customize/Edit affordances (can land before the studio sheet
   if Customize initially opens a stub-free minimal editor —
   better: land with slice 4).
4. **Theme studio + custom persistence.** Sheet with name/base
   mode/six color fields/contrast+grade/live preview/save/
   delete/share-code copy; `themes/*.json` load/save with the
   same tolerant parsing; preview state that never persists.
5. **Import/export + extraction.** `koko-theme-v1:` share strings;
   Codex/VS Code/Zed/Ghostty/base16 importers; problem-sentence
   error wording; palette extraction from image/gradient/live
   preset (PNG decode included). Pure-logic, heavily testable —
   port with the v1 test cases (`catalog.test.ts`,
   `importExport.test.ts`, `store.test.ts`).
6. **Syntax + terminal palettes.** Curated syntax slots per
   theme, derived slots for custom, diff syntax with contrast
   floor, derived ANSI terminal palette + OSC reporting.
7. **Backgrounds: model + settings + static rendering.**
   `BackgroundConfig` per variant in `theme-studio.json`,
   Background page (type/scope/gradient presets+angle+colors/
   image import+quota+fit/blur/scrim), sidebar/window/draft
   layers, accessibility gating + notes, image asset storage
   under koko-rune's config dir.
8. **Live backgrounds.** `liveEngine` frame renderer (port the
   math, keep the 64x36 buffer + tests), six presets, speed/
   intensity/react-to-agents/pause-unfocused, canvas paint in
   shell and draft. Largest perf risk; measure idle cost before
   calling it done.
9. **Palette Themes group.** `Theme: {name}` items with swatches
   and Active meta, Live background: Koko Lime Aurora, Clear
   background.

Slices 1-2 are the refs-visible critical path; 3-6 are the
theme feature proper; 7-9 the backdrop feature. Nothing here
needs daemon work.

## Refs surfaces likely to change at `8b581ff`

- `settings-appearance` (both themes): page header segmented
  control, smaller theme cards, one Window material section,
  Color theme picker below — a different frame, not a tweak.
  Capture harness (`tools/refs/capture-r4.ts`) clicks
  `settings-tab-appearance` and shots the top; the top now shows
  the Theme page. New scenes worth adding when the coordinator
  recaptures: appearance Background page, color-theme grid
  scrolled, theme studio sheet, a non-default theme applied
  (e.g. Catppuccin) over sidebar/transcript, gradient and live
  backdrop in sidebar scope. Seeded profiles must pin the
  default Koko theme + background None (fresh config dir already
  implies both) or every surface shifts.
- Sidebar/transcript/composer/dock/settings-other-tabs with
  default theme and no background: expected unchanged except the
  translucent sidebar-opacity default 90 -> 80, which only shows
  in translucent-material captures (refs pin Solid/opaque, so
  seeded frames should hold). Theme-card seed painting only
  differs once a non-default theme is active.
- Command palette: Themes group items appear in palette search
  results for theme/background queries; the resting palette frame
  is unchanged unless the query matches.
- Draft/new-chat: unchanged with background None; draft-scope
  backdrop is a new scene if captured.
