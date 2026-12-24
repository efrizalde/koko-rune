# Theme studio port (v1 `8b581ff`, PR #1715)

Audit: `docs/v1-8b581ff-theme-delta.md` (slices 1–9).
Slices 1–3 core landed first; slice 4 (studio sheet +
custom persistence) landed on `feat/theme-studio-sheet`.
The rest is owed below, in audit priority order. Nothing here needs daemon
work; all persistence is client-local under this app's own
root, never v1's config dir.

## Landed

- **Appearance restructure (slice 1, partial).** Page
  segmented control All / Theme / Background / Interface /
  Workspace under the heading, Theme opens first; sections
  regrouped (Theme = theme cards + Window material + Color
  theme; Interface = Icons + Privacy; Workspace = Composer
  style + Reading + Editor). Theme cards shrink 112 → 64px
  and paint from the resolved per-variant theme seeds, the
  System card a hard light/dark split at ~28%. The two
  stacked Dark/Light window-material sections collapse into
  one "Window material" section with a Dark theme / Light
  theme toggle, "In use now", and "Use {variant} theme".
- **Theme model + catalog + token derivation (slice 2).**
  `src/theme.rs`: the 6 signature definitions plus the full
  editor/minimal seed catalog (29 dark / 18 light) with v1
  names, categories, and seed colors verbatim; color math
  (mix, WCAG luminance/contrast, ensure-contrast,
  on-accent). `Tokens::of_theme` keeps the default Koko
  theme byte-identical to the pre-delta tokens and derives
  frame/sidebar/content/composer/card/popover/selection/
  accent/semantic colors from any other seed with v1's
  steps. Per-variant active ids persist in
  `theme-studio.json` (version 1, atomic write, tolerant
  parse; an existing `backgrounds` half is preserved
  verbatim until the backdrop slice owns it). Loaded live
  only, so seeded scenes keep the default theme.
- **Theme picker UI (slice 3, core).** "Color theme"
  section: category filter All / Koko / Editor / Minimal /
  Custom with counts, Dark/Light target toggle, active bar
  (seed dots, name, description), preset grid with swatch
  previews and active mark. Selecting applies immediately
  and persists; a save failure is named in the pane. The
  Custom filter shows v1's empty text when no custom theme
  exists for the variant.

- **Theme studio sheet + custom persistence (slice 4).**
  Picker header Import/Create icon buttons and active-bar
  Customize/Edit, Copy code, Delete (custom only) wired.
  Sheet (480, right-docked): mini preview, name, base mode
  Dark/Light, `Text contrast: N.N:1 (AAA/AA/Low)`, six
  color fields (Background/Text/Accent/Added-Diff+/
  Removed-Diff-/Highlight) with hex entry, quick swatches
  and HSL sliders, contrast slider (seed contrast now
  strengthens raised-surface/border token steps; 0 is
  unchanged), Copy code, Delete (edit only), Cancel/Save.
  The draft previews live on the whole window (same
  variant only) and never persists until save. Custom
  themes are real files: `themes/{variant}-{id}.json`
  under this app's root, atomic write, tolerant load (bad
  files skipped, name/id sanitized via v1 slug, invalid
  seed colors fall back to variant defaults, syntax slots
  hex-validated; fonts/syntax/other seed keys preserved
  verbatim on save). Save activates; delete removes the
  file and resets an active variant to default Koko.
  `koko-theme-v1:` share codes export and import (paste or
  native file picker, name override, detected preview);
  plain `themes/*.json` bodies import too. Deviations,
  named: import copy says "Supports Koko codes and Koko
  theme JSON" until slice 5's other importers land;
  flipping base mode on edit drops the stale old-variant
  row immediately (v1 leaves it until reload); no Match
  background button until palette extraction lands
  (slice 5 remainder; backdrops themselves are on main).
  Scene `settings-theme-studio-dark` seeds the sheet.

- **Search ids + deep links (slice 1 remainder, part).**
  The theme-studio entries of v1 `sections.ts` are indexed
  verbatim (`window-material`, `color-theme`,
  `background-canvas`, the 14 background controls,
  `translucent-composer`): matching queries surface the
  Appearance tab, picking it lands on the sub-page holding
  the best entry, and `open_section` deep-links by id.
  `appearance_page_for` is v1 `appearancePageFor`.
  Translucent composer is a switch row in Composer style
  (v1 copy, default on). Sidebar-opacity default is 80
  (`theme::DEFAULT_SIDEBAR_OPACITY`, was 90), shown in the
  Window material Advanced summary; the material model
  itself is still owed, so the window stays solid.
- **Palette Themes group (slice 9, part).** Toggle theme,
  then `Theme: {name}` for every catalog theme of the
  current variant (Active meta, accent swatch, v1
  keywords), applying+persisting like the picker; Clear
  background appears only while a stored backdrop kind is
  set and clears it. Live background waits for slice 8 —
  omitted rather than dead.

## Owed

1. Slice 1 remainder: full ranked settings search result
   list (section/control rows for every tab, not just the
   theme entries surfacing Appearance), reading reorder,
   autosave-delay dim, Interface size / Panel motion
   sections (pre-existing gap in this pane), window
   material model (opacity/blur sliders painting the 80
   default).
2. Slice 5 remainder: Codex / VS Code / Zed / Ghostty /
   base16 importers, problem-sentence error wording,
   palette extraction (image PNG decode, gradient, live
   preset) + Match background in the sheet (backdrops
   themselves landed on main; extraction has not). Share
   strings carrying a background wait for that too.
3. Slice 6 remainder: theme fonts (Linear/Raycast/Vercel/
   Matrix UI/code fonts) — custom seeds preserve
   fonts/syntax verbatim but nothing renders fonts yet;
   built-in catalog contrast values were not re-audited
   (all 0 here). Syntax/terminal palettes + OSC reporting
   landed on main (`src/syntax_palette.rs`).
4. Slice 7/8 remainder: backgrounds model, Background
   page, gradient/live rendering landed on main
   (`src/background.rs`); image backdrops paint their
   extracted dominant tint until Rune has an image layer,
   and live idle cost is unmeasured.
5. Slice 9 remainder: palette Live background item (Koko
   Lime Aurora) — live backdrops exist now, the palette
   row does not.

Refs: `settings-appearance{,-dark}` frames change by
design (segmented header, 64px cards, Window material,
picker top) and need recapture against `8b581ff` refs by
the pin lane; default-theme sidebar/transcript/composer
frames are unchanged (fast path). New scene
`settings-theme-catppuccin-dark` seeds a non-default theme
for visual checks.
