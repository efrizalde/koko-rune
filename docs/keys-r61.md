# Shortcuts r61: rebindable chords (behaviors-r60 gap 6)

Base `032b233` (feat/pin-fcd3d08), branch
`feat/r61-chords`. v1 judge `fcd3d08` read as text:
`nav/keybindings.ts`, `nav/keys.ts`, `spaces/keys.ts`,
`composer/sendAdvance.ts`, `shell/uiZoom.ts`,
`theme/store.ts`, `tabs/open.ts` + `tabs/model.ts`,
`dock/store.ts`.

## Became real

- 24 commands join `src/keybindings.rs` (41 total),
  defaults/contexts v1-verbatim: `close-tab` mod+w,
  `tab-1`..`tab-9` mod+1..9, `space-1`..`space-9`
  ctrl+1..9 macOS / alt+1..9 elsewhere, `zoom-in`
  mod+= / `zoom-out` mod+- / `actual-size` mod+0,
  `steer-or-send-and-advance` mod+enter,
  `reset-color-theme` mod+alt+shift+0. Settings ›
  Keyboard rows, recorder, conflict Replace /
  unassign / reset and `koko.keybindings`
  persistence in `device-prefs.json` come with the
  table; `BUILTINS` is empty as in v1, so no
  built-in shadow warning remains.
- Dispatch through the table in `rest::kb_dispatch`;
  the fixed space-digit and composer steer chords
  are deleted. A custom claim beats a shipped
  default on the same chord (`command_for`), a bare
  hand-edited chord never steals home-composer
  typing, a focused terminal keeps shipped
  ctrl/alt chords (space chords on every platform)
  while a recorded chord overrides; zoom's shipped
  chords and theme reset reach the app from a
  terminal, as v1.
- Close tab: active dock tab (dirty-editor confirm
  still consumes), then terminal pane, then split
  pane; a lone chat consumes nothing. Tab numbers:
  1 collapses the dock to the chat, 2-8 pick strip
  chips (File slot expands to file tabs), 9 the
  last chip; consumed on the home surface even out
  of range. Spaces: 2+ spaces only, digit past the
  list not consumed, 9 last.
- Zoom is real interface size: v1 steps
  0.8/0.9/1/1.1/1.25/1.5/1.75/2, `ui.zoom` device
  pref (snap-to-step on load), `Cx::zoom` in the
  root view, percent readout on the notice pill
  even at either end. The mod+shift+= plus alias
  stands only while Zoom in is uncustomized.
- Steer-or-send-and-advance fires from the table on
  the composer surface; delivery-menu Steer caps
  read the chord in force and hide when unassigned.
- Reset color theme: both variants back to default
  Koko, persisted, toast "Color theme reset to the
  default" only on a real reset, consumed either
  way, from anywhere. Launch escape `--reset-theme`
  / `KOKO_RESET_THEME=1` in setup.

## Still owed / named deltas

- Send-and-advance's advance half (next thread /
  fresh draft after settlement) remains the comp-r52
  delta; idle the chord sends in place.
- Zoom display-fit clamping (`stepFits`, minimum
  window growth, View menu, Settings Appearance
  Interface-size row, ZoomPill paint) — Rune
  exposes no display size here; the notice pill
  carries the readout.
- An open image has no fixed zoom keys in Rune to
  take the chord first (image-viewer zoom owed
  separately); macOS mod+w window-close request
  (CloseGuard) has no Rune seam, the key event path
  covers other platforms; notes-tab routing for
  close/numbers rides the notes-tabs lane (gap 4).
- The rest of v1's bindable table (selection,
  settings/sidebar/dock toggles, tab cycle, focus
  areas, turns, undo, rename, effort pair, recent
  switcher) stays listed fixed / owed as before.
- Seeded Settings › Keyboard paint gains 24 rows
  toward v1; no parity % claimed. Not
  release-ready: unsigned, no device test.
