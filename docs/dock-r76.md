# Round 76 dock: Wrap lines menu row, pref honored

Lane `feat/r76-dock`, base `a44d9e3`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r75.md`
owed list, v1 source at `4dcaca7` read as text via gh
api (`apps/gpuix/src/dock/Explorer.tsx` FileViewer
menu + FileCode, `apps/gpuix/src/dock/filePrefs.ts`,
`apps/gpuix/src/nav/overlay.tsx` `MenuCheckboxItem`).
No parity number vs `4dcaca7` claimed; the menu paints
only while open and seeded scenes keep it closed and
keep their truncating code rows, so seeded frames are
unchanged by construction.

## Gap

The settings switch for `koko.files.wrap` already
persisted the pref, but nothing consumed it: the
file-actions menu had no Wrap lines row (v1's second
row, after Save), the editable field wrapped or not
by Rune's default rather than the pref, and read-only
files always truncated long lines where v1 soft-wraps
by default (wrap is on unless turned off) and scrolls
sideways when off.

## Landed

- `src/dock.rs`: Wrap lines checkbox row
  (`file-action-wrap`) after Save, before the
  separator, in v1's position. Trailing 12px check
  slot reserved while unchecked (v1
  `MenuCheckboxItem`), `menuitemcheckbox` with the
  checked state, disabled only on a landed binary
  read (`wrap_menu_enabled`, v1 `disabled={!!file?.binary}`).
  Selecting toggles `settings.wrap_lines`, persists
  through the existing `patch("wrap_lines", …)`
  device-pref write (`koko.files.wrap`), and keeps
  the menu open like v1.
- `Dock::wrap_lines` (default on) mirrors the setting
  in the main poll (`src/main.rs`, same seam as
  autosave), so the settings switch and the menu row
  stay in agreement.
- Editable buffer: field soft-wraps at the pane width
  while on; off, lines break only at newlines
  (`nowrap`) and the pane scrolls both axes.
- Read-only files: rows soft-wrap with the gutter
  number on the line's first row while on; off,
  full-width rows in a both-axes scroll. Seeded rows
  keep truncating (`code_line` `None` arm).
- Test: Wrap enablement truth table + default-on,
  beside the r75 menu enablement test.

## Owed still (named, not started)

- Reopen as encoding submenu (the rest of v1's top
  menu group; no reopen-as read in the port yet); PDF
  Reload row (no PDF preview in the port); Open-in
  editor list; Reveal folder icon with a menu-icon
  pass; Send-to row; v1's auto-open of other
  binary/video files; remote-file download before
  open/reveal/copy with the remote menus.
- Editor gutter numbers do not yet track wrapped rows
  in the editable field (fixed 20px rows; v1's native
  gutter keeps each number on its line).
- Archive entry visual hover tooltip (`Tip` +
  `breakablePath`), tab menu Duplicate/Mute and Open
  in main, dock resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line, group label in the files header (r72-r75
  lists, otherwise unchanged).
- The header Save button the port paints while dirty
  has no v1 counterpart (v1 saves from this menu /
  chord only); left in place, removing it is a
  visible-behavior call for a later slice.

Gate: `rustfmt` on the touched files; targeted check
result in the lane report. CI on push is the full
compile/clippy/test gate; no CI-green claim here.
Not release-ready: unsigned, no device test.
