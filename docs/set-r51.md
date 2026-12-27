# Settings r51 — composer-style cards + material opacity paint

Lane `feat/set-r51`, base `origin/main` `82dbaa8`
(r50 merge). Judge: koko `7d6028d` = pin, re-verified
latest at lane start, read as text via `gh api`
(`settings/ComposerStyle.tsx`,
`platform/translucency.ts` `materialVars`/`windowCoats`).
Audit source: `docs/behaviors-r49.md` §3 (window
material OS translucency, icon-set artwork,
composer-style paint) + `docs/theme-r49.md` owed tail
(Settings Composer-style preview cards), re-verified
against code at `82dbaa8`:

- Composer shape paints since r49 and persists
  (`composer.shape`), but Settings still offered a
  2-way Attached/Flat segmented: a saved Legacy
  painted as Flat (`composer_style.min(1)`) and
  Legacy was unreachable from Settings.
- Window material persisted/read real, and the
  composer frost read it, but sidebar/content coats
  never did: the Sidebar/Content opacity sliders
  changed no pixel outside the composer.
- Material save replaced `window.dark`/`window.light`
  wholesale, wiping unknown keys a newer v1 wrote
  inside a variant (top-level siblings already kept).

Picked that slice: smallest complete, seeded scenes
untouched (seeded material is solid; composer cards
sit on the Workspace appearance page).

## v1 record (7d6028d)

- `ComposerStyle.tsx`: three preview cards
  Attached (Default)/Flat/Legacy, `settings-composer-<shape>`,
  aria `<Name> composer[, default]`, selected ink
  0.55 border / 0.06 fill / 600 label / accent radio
  with check, radius 14, padding 14, preview height
  96; thumbnail editor bar 30 high radius 9 (attached
  square bottom-right, flat bordered, legacy one
  radius-12 card), footer 26, send disc in the editor
  row except legacy (add/send/lock in the footer).
  Translucent-composer switch row in its own card
  below, same copy.
- `translucency.ts` `materialVars`: sidebar scope
  paints the frame coat at sidebar opacity, sidebar
  transparent, content opaque; window scope stacks
  coats so sidebar/content read their own opacity;
  solid paints the opaque tokens.

## Ported

- `settings::composer_style_section`: the three v1
  cards replace the segmented row; pick writes
  `composer_style` + patches `composer.shape`
  attached/flat/legacy (device-prefs doc, siblings
  kept), selected state exact for Legacy. Preview
  thumbnails follow v1 geometry (joint glyphs
  approximated by the square corner + tab fill).
  Translucent row keeps its copy in its own card.
- `Tokens::with_material`: while translucent, the
  sidebar/content tokens paint at
  `sidebar_opacity`/`content_opacity` alpha over the
  frame coat, so both sliders take effect;
  sidebar-only (content 100) leaves content opaque,
  matching v1's sidebar scope. Solid/seeded
  untouched; an active backdrop's scrim alpha still
  replaces these. Stated in code: no OS translucency
  substrate (vibrancy/DWM/blur owed), so the coat
  stacks over the in-window frame, not the desktop —
  the frame itself stays opaque.
- `save_window_material` merges into the stored
  `window` object and each variant instead of
  replacing them: unknown keys at top level, beside
  the variants, and inside `window.dark`/`window.light`
  survive a material save.
- Tests: `window_material_opacity_paints_coats`
  (solid untouched, sidebar-only 0.8/1.0, whole-window
  content 0.9), `composer_style_cards_offer_all_three_shapes`
  (frame: three cards left to right on the Workspace
  page with Legacy saved),
  `window_material_migrates_and_persists_like_v1`
  extended (unknown keys at all three levels kept),
  `device_local_switches_round_trip` now patches
  Legacy and reads `composer.shape: "legacy"` back.

## Left (named, not hidden)

- OS translucency substrate (macOS vibrancy, Windows
  Mica/Acrylic, blur radius, clear backdrop) still
  owed; opacity paints in-window only. Contrast boost
  still records only.
- Icon-set artwork: cards paint, pick records only —
  v1 six artwork sets + downloadable packs unported.
- Popover selects beyond General's two still
  cycle-on-press; landed popover owed outside-press/
  type-ahead/focus return.
- Hardcoded reads (GitHub "Connected", Linear
  "Connect", skills "Synced", Marketplaces
  "2 sources", Driver "Ready", About update check),
  full ranked settings search, theme cross-fade,
  live macOS appearance poll: unchanged.
- Storage reset depth / factory reset: unchanged
  this lane (r50 landed reclaim progress + media
  poll).
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` clean; `ohmyrust audit --changed`:
  0 errors (pre-existing large-file/clone warnings).
- Local test build OOM-killed under 12-lane
  contention; local clippy `-j1` found the one real
  lint (test `panic!`, fixed to `expect`). CI is the
  full gate: fmt + clippy `-D warnings` + test +
  no-JS/Python + snaps; run id in the lane report.
