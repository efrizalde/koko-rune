# Round 61 lane 12: theme import warnings/detected/reset + dock editor tokens

Lane `feat/r61-theme-dock`, base `feat/pin-fcd3d08`
(`032b233`). v1 judge: koko `fcd3d08` text only
(`theme/catalog.ts`, `theme/store.ts`,
`settings/ThemeStudioSheet.tsx`, `dock/Explorer.tsx`,
`dock/FileEditor.tsx`, `dock/Dock.tsx`, `kit/Button.tsx`).
Behaviors-r60 gap 10; dock editor-dark 94.48 worst frame
vs `reference-52d4680` (stale vs fcd3d08, no new % claim —
no refs in this lane).

## Theme import (gap 10)

- Contrast warnings: `ThemeDef::contrast_warnings`
  (v1 `themeContrastWarnings`): Text 4.5:1, Accent /
  Added lines / Removed lines / Skills 3:1 vs surface,
  ratio floored to 1dp. Import sheet paints the v1 block
  between preview and name row (`theme-import-contrast`,
  role status): "One color is hard to read on this
  background" / "N colors…", per-token
  "{token}: {ratio}:1, needs {minimum}:1". Import still
  commits, like v1. Edit sheet unchanged (v1 shows only
  the text-contrast grade there).
- Detected line: was "Detected KOKO dark theme"
  (uppercased id); now v1 `FORMAT_LABEL` via
  `ImportedTheme::detected_line` — Koko / Codex /
  VS Code / Zed / Ghostty / Base16 + variant +
  " with background". Sheet description and paste
  placeholder also corrected to v1 copy verbatim.
- Broken-theme escape (reset chord is lane 9):
  `ThemeState::reset_to_default(preview)` (v1
  `resetThemesToDefault`: both modes to default,
  persisted, customs/backgrounds kept, false no-op when
  already default with no preview) plus the launch half
  in `ThemeState::load`: `--reset-theme` argv or
  `KOKO_RESET_THEME=1` starts on default and persists.
  Lane 9 wires the chord + toast + sheet clear.

## Dock editor (non-AA, source tokens/geometry)

Seeded editor frame geometry/fills were already exact
(r60 audit: residual is glyph AA floor); the 1px
source-vs-Rune diffs (tab strip h47/pr7, header pr5)
are ref-tuned compensation and were not touched.
Live-only diffs fixed from v1 source:

- Editor notice bar + read-only note bottom border:
  `t.dim(0.08)` -> `t.border_light()` (v1
  `borderColor: t.borderLight` in Explorer.tsx; goto/
  find bars already painted it).
- Header order: encoding, Saving/Unsaved, then Preview
  toggle (v1 order; Rune had Preview first). Saving
  label ink `dim(0.45)` -> `dim(0.34)` (v1
  textTertiary, same as encoding).
- Preview toggle fill: Ghost -> Secondary (v1
  `<Button size="sm">` defaults to secondary).

No parity percentage claimed: these surfaces are
unseeded (seeded editor has no buffer/preview toggle),
and fcd3d08 refs are not landed in this lane.

## Tests

- `contrast_warnings_and_detected_lines_match_v1`:
  all-token warnings order/minimums/copy, headline
  singular/plural, ratio flooring, readable seed,
  detected line for all six formats + background.
- `reset_escape_matches_v1`: flag/env parsing exact
  (`KOKO_RESET_THEME=1` only), no-op, preview, reset.
- Gate: `cargo fmt` clean; ohmyrust audit 0 errors.
  First CI run (4b1df0d) failed linux clippy:
  `fn_params_excessive_bools` on
  `reset_to_default(preview: bool)` plus unfulfilled
  `expect(dead_code)` in the test target. Fixed with a
  `PreviewDraft::{Active,None}` enum and
  `cfg_attr(not(test), expect(dead_code))`; re-gated
  locally + CI on push.

## Gaps still

- Reset chord/toast (lane 9), import announcer spoken
  line, editor-bar button kinds vs v1 secondary/danger
  (conflict/close bars), v1 "Restored draft" header
  label (no `buffer.restored` in the Rune buffer model
  yet — pre-existing, needs draft-restore plumbing),
  dock text-AA floor, fcd3d08 refs re-measure. Not
  release-ready: unsigned, no device test.
