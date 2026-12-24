# Theme studio port (v1 `8b581ff`, PR #1715)

Audit: `docs/v1-8b581ff-theme-delta.md` (slices 1–9). This
lane lands the coherent core of slices 1–3; the rest is owed
below, in audit priority order. Nothing here needs daemon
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
  Custom filter shows v1's empty text (no custom themes can
  exist until slice 4).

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
2. Slice 4: theme studio sheet (name, base mode, six color
   fields, contrast slider + WCAG grade, live preview,
   save/delete/share-code) and `themes/*.json` custom-theme
   load/save; picker Customize/Edit/Import/Create buttons
   land with it (omitted now rather than dead).
3. Slice 5: `koko-theme-v1:` share strings, Codex / VS Code
   / Zed / Ghostty / base16 importers, problem-sentence
   error wording, palette extraction (image PNG decode,
   gradient, live preset).
4. Slice 6: curated/derived syntax palettes into diff
   syntax (contrast floors), derived ANSI terminal palette
   + OSC 4/10/11/12 reporting. Theme fonts (Linear/Raycast/
   Vercel/Matrix UI/code fonts) and contrast seed also wait
   here — seeds currently carry colors only.
5. Slice 7: backgrounds model + Background page (type,
   scope, gradient presets/angle/colors, image import with
   quota/fit, blur/scrim) and sidebar/window/draft layers
   with accessibility gating. The Background page currently
   states plainly that backdrops are not ported and the
   backdrop stays None.
6. Slice 8: live backgrounds (64×36 `liveEngine` port, six
   presets, speed/intensity/react-to-agents/pause), with
   idle-cost measurement.
7. Slice 9 remainder: palette Live background item (Koko
   Lime Aurora) once live backdrops (slice 8) exist.

Refs: `settings-appearance{,-dark}` frames change by
design (segmented header, 64px cards, Window material,
picker top) and need recapture against `8b581ff` refs by
the pin lane; default-theme sidebar/transcript/composer
frames are unchanged (fast path). New scene
`settings-theme-catppuccin-dark` seeds a non-default theme
for visual checks.
